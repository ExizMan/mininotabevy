/// Платформер на micro_engine v0.3 (OpenGL)
///
/// Управление:
///   A / D       — движение влево/вправо
///   Space / W   — прыжок (зажми дольше = выше)
///   R           — рестарт
///   ESC         — выход
///
/// Цель: собери все монеты, не попади на шипы. 3 жизни.

use micro_engine::prelude::*;

// ─── Константы ────────────────────────────────────────────────────────────

const WIN_W:       f32 = 800.0;
const WIN_H:       f32 = 600.0;
const TILE_SIZE:   f32 = 32.0;
const GRAVITY:     f32 = 1100.0;
const MOVE_SPD:    f32 = 220.0;
const JUMP_FORCE:  f32 = 480.0;
const JUMP_HOLD:   f32 = 280.0;
const JUMP_HOLD_T: f32 = 0.18;
const COYOTE_T:    f32 = 0.10;
const WORLD_W:     f32 = TILE_SIZE * MAP_W as f32;
const WORLD_H:     f32 = TILE_SIZE * MAP_H as f32;
const MAP_W:       usize = 50;
const MAP_H:       usize = 20;

// ─── Entity id'ы ─────────────────────────────────────────────────────────

const RES_ENTITY:    Entity = 0;
const PLAYER_ENTITY: Entity = 1;

// ─── Маркеры и компоненты ─────────────────────────────────────────────────

#[derive(Clone, Copy)] struct Enemy;
#[derive(Clone, Copy)] struct Patrol { left: f32, right: f32, dir: f32 }
#[derive(Clone, Copy)] struct Particle { lifetime: f32, max_lifetime: f32 }

#[derive(Clone, Copy)]
struct PlayerState {
    jump_held_time: f32,
    is_jumping:     bool,
    coyote_time:    f32,
    jump_buffer:    f32,
    facing:         f32,
    respawn_pos:    Vec2,
    invincible:     f32,
}

impl PlayerState {
    fn new(spawn: Vec2) -> Self {
        Self {
            jump_held_time: 0.0,
            is_jumping:     false,
            coyote_time:    0.0,
            jump_buffer:    0.0,
            facing:         1.0,
            respawn_pos:    spawn,
            invincible:     0.0,
        }
    }
}

struct MapResource {
    tilemap:    Tilemap,
    coin_count: u32,
}

// ─── Карта уровня ─────────────────────────────────────────────────────────

const LEVEL: &[&str] = &[
    "##################################################",
    "#                                                #",
    "#    o       o    o         o      o    o        #",
    "#                    ===                         #",
    "#  ===       ===               ===    ===        #",
    "#                o        o                      #",
    "#       o              ===         o     ===     #",
    "#  ===      ===                  ===             #",
    "#                o  o    o                       #",
    "#       ===           ===    ===        ===      #",
    "#  o                                        o    #",
    "#          ===   ===       ===     ===           #",
    "#    o                o                   o      #",
    "# ===     ===    ===        ===      ===         #",
    "#                                                #",
    "# ^^^  ===   o    o   ^^^     ===   o    ^^^     #",
    "#                                                #",
    "##############   #########   ##########   #######",
    "#                                                #",
    "##################################################",
];

// ─── main ──────────────────────────────────────────────────────────────────

fn main() {
    App::new()
        // ⚠️ window() теперь принимает u32
        .window(WIN_W as u32, WIN_H as u32, "Platformer — micro_engine")
        .target_fps(60)
        .add_startup_system(setup)
        .add_system(update_timers)
        .add_system(player_movement)
        .add_system(enemy_patrol)
        .add_system(update_particles)
        .add_system(check_enemy_collision)
        .add_system(handle_events)
        .add_system(update_camera)
        .add_render_system(render)
        .run();
}

// ─── Startup ───────────────────────────────────────────────────────────────

fn setup(ctx: &mut Context) {
    let tilemap = Tilemap::from_str(LEVEL, TILE_SIZE);

    let mut coin_count = 0u32;
    for row in 0..MAP_H {
        for col in 0..MAP_W {
            if let Some(t) = tilemap.get(col, row) {
                if t.kind == TileKind::Coin { coin_count += 1; }
            }
        }
    }

    // Враги
    for (x, y, left, right) in [
        (10.0 * TILE_SIZE, 7.0  * TILE_SIZE,  7.0 * TILE_SIZE, 14.0 * TILE_SIZE),
        (22.0 * TILE_SIZE, 10.0 * TILE_SIZE, 20.0 * TILE_SIZE, 26.0 * TILE_SIZE),
        (35.0 * TILE_SIZE, 13.0 * TILE_SIZE, 33.0 * TILE_SIZE, 40.0 * TILE_SIZE),
    ] {
        let e = ctx.world.spawn();
        ctx.world.add(e, Transform::new(x, y, TILE_SIZE * 0.9, TILE_SIZE * 0.9));
        ctx.world.add(e, Sprite::new(Color::rgb(200, 80, 30)));
        ctx.world.add(e, Enemy);
        ctx.world.add(e, RigidBody::new(1.0)
            .with_gravity_scale(1.0)
            .with_friction(0.9)
            .with_velocity(60.0, 0.0));
        ctx.world.add(e, Patrol { left, right, dir: 1.0 });
    }

    // Камера
    let camera = Camera::new(WIN_W, WIN_H)
        .with_bounds(WORLD_W, WORLD_H)
        .with_smoothing(0.08);

    // GameState
    let mut gs = GameState::new();
    gs.start_level(coin_count);

    // Ресурс (entity 0)
    let res = ctx.world.spawn(); // = RES_ENTITY
    ctx.world.add(res, gs);
    ctx.world.add(res, camera);
    ctx.world.add(res, MapResource { tilemap, coin_count });
    ctx.world.add(res, PhysicsConfig {
        gravity:           GRAVITY,
        terminal_velocity: 1400.0,
        substeps:          2,
    });

    // Игрок (entity 1)
    let spawn = Vec2::new(3.0 * TILE_SIZE, 16.0 * TILE_SIZE);
    let player = ctx.world.spawn(); // = PLAYER_ENTITY
    ctx.world.add(player, Transform::new(spawn.x, spawn.y, 26.0, 26.0));
    ctx.world.add(player, Sprite::new(Color::rgb(80, 160, 255)));
    ctx.world.add(player, Player);
    ctx.world.add(player, RigidBody::new(1.0)
        .with_restitution(0.0)
        .with_friction(0.8));
    ctx.world.add(player, PlayerState::new(spawn));
}

// ─── Системы: логика ───────────────────────────────────────────────────────

fn update_timers(ctx: &mut Context) {
    if let Some(ps) = ctx.world.get_mut::<PlayerState>(PLAYER_ENTITY) {
        ps.invincible  = (ps.invincible  - ctx.dt).max(0.0);
        ps.coyote_time = (ps.coyote_time - ctx.dt).max(0.0);
        ps.jump_buffer = (ps.jump_buffer - ctx.dt).max(0.0);
    }
    if let Some(gs) = ctx.world.get_mut::<GameState>(RES_ENTITY) {
        if gs.scene.is_playing() { gs.time += ctx.dt; }
    }
}

fn player_movement(ctx: &mut Context) {
    let playing = ctx.world.get::<GameState>(RES_ENTITY)
        .map(|g| g.scene.is_playing()).unwrap_or(false);
    if !playing { return; }

    // ⚠️ winit KeyCode: KeyR, KeyA, KeyD, KeyW вместо R, A, D, W
    if ctx.input.just_pressed(KeyCode::KeyR) {
        ctx.events.send(RestartRequested);
        return;
    }

    let ax          = ctx.input.axis(KeyCode::KeyA, KeyCode::KeyD);
    let jump_pressed = ctx.input.just_pressed(KeyCode::Space)
        || ctx.input.just_pressed(KeyCode::KeyW);
    let jump_held    = ctx.input.pressed(KeyCode::Space)
        || ctx.input.pressed(KeyCode::KeyW);

    if jump_pressed {
        if let Some(ps) = ctx.world.get_mut::<PlayerState>(PLAYER_ENTITY) {
            ps.jump_buffer = 0.12;
        }
    }

    let (on_ground, pos, size) = {
        let rb = ctx.world.get::<RigidBody>(PLAYER_ENTITY).unwrap();
        let t  = ctx.world.get::<Transform>(PLAYER_ENTITY).unwrap();
        (rb.on_ground, t.pos, t.size)
    };

    {
        let ps = ctx.world.get_mut::<PlayerState>(PLAYER_ENTITY).unwrap();
        if on_ground { ps.coyote_time = COYOTE_T; }
        if ax != 0.0 { ps.facing = ax.signum(); }
    }

    if let Some(rb) = ctx.world.get_mut::<RigidBody>(PLAYER_ENTITY) {
        rb.velocity.x = ax * MOVE_SPD;
    }

    // Прыжок
    let can_jump = {
        let ps = ctx.world.get::<PlayerState>(PLAYER_ENTITY).unwrap();
        (on_ground || ps.coyote_time > 0.0) && ps.jump_buffer > 0.0
    };

    if can_jump {
        if let Some(rb) = ctx.world.get_mut::<RigidBody>(PLAYER_ENTITY) {
            rb.velocity.y = -JUMP_FORCE;
            rb.on_ground  = false;
        }
        if let Some(ps) = ctx.world.get_mut::<PlayerState>(PLAYER_ENTITY) {
            ps.is_jumping     = true;
            ps.jump_held_time = 0.0;
            ps.jump_buffer    = 0.0;
            ps.coyote_time    = 0.0;
        }
        spawn_particles(ctx, pos, size, 4, Color::rgb(180, 220, 255));
    }

    // Удерживание прыжка
    {
        let (is_jumping, held_time) = {
            let ps = ctx.world.get::<PlayerState>(PLAYER_ENTITY).unwrap();
            (ps.is_jumping, ps.jump_held_time)
        };
        if is_jumping && jump_held && held_time < JUMP_HOLD_T {
            if let Some(rb) = ctx.world.get_mut::<RigidBody>(PLAYER_ENTITY) {
                rb.apply_force(Vec2::new(0.0, -JUMP_HOLD / ctx.dt));
            }
            if let Some(ps) = ctx.world.get_mut::<PlayerState>(PLAYER_ENTITY) {
                ps.jump_held_time += ctx.dt;
            }
        }
        if !jump_held {
            if let Some(ps) = ctx.world.get_mut::<PlayerState>(PLAYER_ENTITY) {
                ps.is_jumping = false;
            }
        }
    }

    // Физика + тайлмап коллизия
    let config = *ctx.world.get::<PhysicsConfig>(RES_ENTITY).unwrap();
    let sub_dt = ctx.dt / config.substeps as f32;

    for _ in 0..config.substeps {
        if let Some(rb) = ctx.world.get_mut::<RigidBody>(PLAYER_ENTITY) {
            if !rb.on_ground {
                rb.velocity.y += config.gravity * sub_dt;
                rb.velocity.y  = rb.velocity.y.min(config.terminal_velocity);
            }
        }
        let vel = ctx.world.get::<RigidBody>(PLAYER_ENTITY).map(|rb| rb.velocity).unwrap();
        if let Some(t) = ctx.world.get_mut::<Transform>(PLAYER_ENTITY) {
            t.pos.x += vel.x * sub_dt;
            t.pos.y += vel.y * sub_dt;
        }

        let (mut pos, size, mut vel, rest) = {
            let t  = ctx.world.get::<Transform>(PLAYER_ENTITY).unwrap();
            let rb = ctx.world.get::<RigidBody>(PLAYER_ENTITY).unwrap();
            (t.pos, t.size, rb.velocity, rb.restitution)
        };
        let contact = {
            let map = &ctx.world.get::<MapResource>(RES_ENTITY).unwrap().tilemap;
            map.resolve_body(&mut pos, &mut vel, size, rest)
        };
        if let Some(t) = ctx.world.get_mut::<Transform>(PLAYER_ENTITY) { t.pos = pos; }
        if let Some(rb) = ctx.world.get_mut::<RigidBody>(PLAYER_ENTITY) {
            rb.velocity = vel;
            if contact.ground { rb.on_ground = true; rb.velocity.x *= rb.friction; }
        }

        if contact.spike {
            let inv = ctx.world.get::<PlayerState>(PLAYER_ENTITY)
                .map(|ps| ps.invincible > 0.0).unwrap_or(false);
            if !inv { ctx.events.send(PlayerDied); }
        }
        for (col, row) in &contact.coins {
            ctx.events.send(CoinCollected { col: *col, row: *row });
        }
    }

    let py = ctx.world.get::<Transform>(PLAYER_ENTITY).map(|t| t.pos.y).unwrap_or(0.0);
    if py > WORLD_H + 100.0 { ctx.events.send(PlayerDied); }
}

fn enemy_patrol(ctx: &mut Context) {
    let playing = ctx.world.get::<GameState>(RES_ENTITY)
        .map(|g| g.scene.is_playing()).unwrap_or(false);
    if !playing { return; }

    let config = *ctx.world.get::<PhysicsConfig>(RES_ENTITY).unwrap();

    for id in ctx.world.entities_with::<Enemy>() {
        let sub_dt = ctx.dt / config.substeps as f32;
        for _ in 0..config.substeps {
            if let Some(rb) = ctx.world.get_mut::<RigidBody>(id) {
                if !rb.on_ground {
                    rb.velocity.y += config.gravity * sub_dt;
                    rb.velocity.y  = rb.velocity.y.min(config.terminal_velocity);
                }
            }
            let vel = ctx.world.get::<RigidBody>(id).map(|rb| rb.velocity).unwrap_or_default();
            if let Some(t) = ctx.world.get_mut::<Transform>(id) {
                t.pos.x += vel.x * sub_dt;
                t.pos.y += vel.y * sub_dt;
            }
            let (mut pos, size, mut vel, rest) = {
                let t  = ctx.world.get::<Transform>(id).unwrap();
                let rb = ctx.world.get::<RigidBody>(id).unwrap();
                (t.pos, t.size, rb.velocity, rb.restitution)
            };
            let contact = {
                let map = &ctx.world.get::<MapResource>(RES_ENTITY).unwrap().tilemap;
                map.resolve_body(&mut pos, &mut vel, size, rest)
            };
            if let Some(t)  = ctx.world.get_mut::<Transform>(id) { t.pos = pos; }
            if let Some(rb) = ctx.world.get_mut::<RigidBody>(id)  {
                rb.velocity = vel;
                if contact.ground { rb.on_ground = true; }
            }
        }

        // Патрулирование
        let (px, dir) = {
            let t = ctx.world.get::<Transform>(id).unwrap();
            let p = ctx.world.get::<Patrol>(id).unwrap();
            (t.pos.x, p.dir)
        };
        let (left, right) = {
            let p = ctx.world.get::<Patrol>(id).unwrap();
            (p.left, p.right)
        };
        let new_dir = if px <= left { 1.0 } else if px >= right { -1.0 } else { dir };
        if let Some(p)  = ctx.world.get_mut::<Patrol>(id)   { p.dir = new_dir; }
        if let Some(rb) = ctx.world.get_mut::<RigidBody>(id) { rb.velocity.x = new_dir * 80.0; }
    }
}

fn check_enemy_collision(ctx: &mut Context) {
    let inv = ctx.world.get::<PlayerState>(PLAYER_ENTITY)
        .map(|ps| ps.invincible > 0.0).unwrap_or(true);
    if inv { return; }

    let player_t = match ctx.world.get::<Transform>(PLAYER_ENTITY) {
        Some(t) => *t, None => return,
    };

    for id in ctx.world.entities_with::<Enemy>() {
        if let Some(et) = ctx.world.get::<Transform>(id) {
            let result = check_collision(&player_t, et);
            if result.hit {
                if matches!(result.side, Some(CollisionSide::Bottom)) {
                    ctx.world.despawn(id);
                    if let Some(rb) = ctx.world.get_mut::<RigidBody>(PLAYER_ENTITY) {
                        rb.velocity.y = -JUMP_FORCE * 0.7;
                    }
                    if let Some(gs) = ctx.world.get_mut::<GameState>(RES_ENTITY) {
                        gs.score += 100;
                    }
                    spawn_particles(ctx, player_t.pos, player_t.size, 8, Color::rgb(255, 150, 50));
                } else {
                    ctx.events.send(PlayerDied);
                }
                break;
            }
        }
    }
}

fn handle_events(ctx: &mut Context) {
    // Монеты
    let coins: Vec<CoinCollected> = ctx.events.read::<CoinCollected>().copied().collect();
    for ev in &coins {
        if let Some(mr) = ctx.world.get_mut::<MapResource>(RES_ENTITY) {
            mr.tilemap.set(ev.col, ev.row, Tile::empty());
        }
        if let Some(gs) = ctx.world.get_mut::<GameState>(RES_ENTITY) {
            gs.collect_coin();
        }
        let pos = Vec2::new(
            ev.col as f32 * TILE_SIZE + TILE_SIZE / 2.0,
            ev.row as f32 * TILE_SIZE + TILE_SIZE / 2.0,
        );
        spawn_particles(ctx, pos, Vec2::splat(TILE_SIZE), 5, Color::YELLOW);
    }

    // Смерть
    if ctx.events.has::<PlayerDied>() {
        if let Some(ps) = ctx.world.get_mut::<PlayerState>(PLAYER_ENTITY) {
            ps.invincible = 1.5;
        }
        if let Some(gs) = ctx.world.get_mut::<GameState>(RES_ENTITY) {
            gs.die();
        }
        let respawn = ctx.world.get::<PlayerState>(PLAYER_ENTITY)
            .map(|ps| ps.respawn_pos).unwrap_or(Vec2::ZERO);
        if let Some(t)  = ctx.world.get_mut::<Transform>(PLAYER_ENTITY) { t.pos = respawn; }
        if let Some(rb) = ctx.world.get_mut::<RigidBody>(PLAYER_ENTITY) { rb.velocity = Vec2::ZERO; }
        spawn_particles(ctx, respawn, Vec2::splat(26.0), 12, Color::rgb(255, 80, 80));
    }

    // Рестарт
    if ctx.events.has::<RestartRequested>() {
        let coin_count = ctx.world.get::<MapResource>(RES_ENTITY)
            .map(|mr| mr.coin_count).unwrap_or(0);
        if let Some(mr) = ctx.world.get_mut::<MapResource>(RES_ENTITY) {
            mr.tilemap = Tilemap::from_str(LEVEL, TILE_SIZE);
        }
        if let Some(gs) = ctx.world.get_mut::<GameState>(RES_ENTITY) {
            gs.restart(coin_count);
        }
        let respawn = ctx.world.get::<PlayerState>(PLAYER_ENTITY)
            .map(|ps| ps.respawn_pos).unwrap_or(Vec2::ZERO);
        if let Some(t)  = ctx.world.get_mut::<Transform>(PLAYER_ENTITY) { t.pos = respawn; }
        if let Some(rb) = ctx.world.get_mut::<RigidBody>(PLAYER_ENTITY) { rb.velocity = Vec2::ZERO; }
        if let Some(ps) = ctx.world.get_mut::<PlayerState>(PLAYER_ENTITY) { ps.invincible = 0.0; }
        for id in ctx.world.entities_with::<Enemy>() { ctx.world.despawn(id); }
    }
}

fn update_particles(ctx: &mut Context) {
    for id in ctx.world.entities_with::<Particle>() {
        let done = if let Some(p) = ctx.world.get_mut::<Particle>(id) {
            p.lifetime -= ctx.dt;
            p.lifetime <= 0.0
        } else { true };

        if done { ctx.world.despawn(id); continue; }

        let vel = ctx.world.get::<RigidBody>(id).map(|rb| rb.velocity).unwrap_or_default();
        if let Some(rb) = ctx.world.get_mut::<RigidBody>(id) {
            rb.velocity.y += 400.0 * ctx.dt;
            rb.velocity.x *= 0.95;
        }
        if let Some(t) = ctx.world.get_mut::<Transform>(id) {
            t.pos.x += vel.x * ctx.dt;
            t.pos.y += vel.y * ctx.dt;
        }
    }
}

fn update_camera(ctx: &mut Context) {
    let player_pos = ctx.world.get::<Transform>(PLAYER_ENTITY)
        .map(|t| t.pos).unwrap_or(Vec2::ZERO);
    if let Some(cam) = ctx.world.get_mut::<Camera>(RES_ENTITY) {
        cam.follow(player_pos, ctx.dt);
    }
}

// ─── Рендер ───────────────────────────────────────────────────────────────

fn render(ctx: &mut Context) {
    let cam_offset = ctx.world.get::<Camera>(RES_ENTITY)
        .map(|c| c.offset).unwrap_or(Vec2::ZERO);
    let gs = *ctx.world.get::<GameState>(RES_ENTITY).unwrap();
    let invincible = ctx.world.get::<PlayerState>(PLAYER_ENTITY)
        .map(|ps| ps.invincible > 0.0).unwrap_or(false);

    // ⚠️ OpenGL: set_clear_color + clear() вместо clear(Color)
    ctx.renderer.set_clear_color(Color::rgb(12, 18, 40));
    ctx.renderer.clear();

    // Камера
    ctx.renderer.set_camera(cam_offset);

    // Тайлмап (рисует в мировых координатах)
    {
        let map = &ctx.world.get::<MapResource>(RES_ENTITY).unwrap().tilemap;
        map.draw(ctx.renderer, cam_offset);
    }

    // Частицы (в мировых координатах — камера применяется автоматически)
    for id in ctx.world.entities_with::<Particle>() {
        let color = ctx.world.get::<Sprite>(id).map(|s| s.color).unwrap_or(Color::WHITE);
        if let Some(t) = ctx.world.get::<Transform>(id) {
            let p     = ctx.world.get::<Particle>(id).unwrap();
            let alpha = p.lifetime / p.max_lifetime;
            let c = Color::rgb(
                (color.r as f32 * alpha) as u8,
                (color.g as f32 * alpha) as u8,
                (color.b as f32 * alpha) as u8,
            );
            ctx.renderer.draw_circle_filled(t.pos, t.size.x, c);
        }
    }

    // Враги
    for id in ctx.world.entities_with::<Enemy>() {
        if let Some(t) = ctx.world.get::<Transform>(id) {
            ctx.renderer.draw_rect(t.pos, t.size, Color::rgb(200, 80, 30));
            let dir   = ctx.world.get::<Patrol>(id).map(|p| p.dir).unwrap_or(1.0);
            let eye   = Vec2::new(t.pos.x + dir * 5.0, t.pos.y - 5.0);
            ctx.renderer.draw_rect(eye, Vec2::new(5.0, 5.0), Color::WHITE);
        }
    }

    // Игрок
    if let Some(t) = ctx.world.get::<Transform>(PLAYER_ENTITY) {
        let show = !invincible || (ctx.time * 8.0) as i32 % 2 == 0;
        if show {
            ctx.renderer.draw_rect(t.pos, t.size, Color::rgb(80, 160, 255));
            let facing = ctx.world.get::<PlayerState>(PLAYER_ENTITY)
                .map(|ps| ps.facing).unwrap_or(1.0);
            ctx.renderer.draw_circle_filled(
                Vec2::new(t.pos.x + facing * 5.0, t.pos.y - 4.0),
                3.0,
                Color::WHITE,
            );
        }
    }

    // HUD — рисуем поверх в экранных координатах (сбрасываем камеру)
    ctx.renderer.set_camera(Vec2::ZERO);
    draw_hud(ctx, &gs);

    // Оверлеи
    match gs.scene {
        Scene::Menu    => draw_overlay(ctx, "PRESS R TO START",    Color::WHITE),
        Scene::GameOver => draw_overlay(ctx, "GAME OVER - R:RETRY", Color::RED),
        Scene::Victory  => draw_overlay(ctx, "YOU WIN! - R:RETRY",  Color::YELLOW),
        _ => {}
    }
}

fn draw_hud(ctx: &mut Context, gs: &GameState) {
    // Жизни — красные квадратики
    for i in 0..gs.lives {
        ctx.renderer.draw_rect(
            Vec2::new(20.0 + i as f32 * 20.0, 20.0),
            Vec2::new(14.0, 14.0),
            Color::RED,
        );
    }

    // ⚠️ draw_text/draw_number: scale теперь f32, не usize
    ctx.renderer.draw_text("SCORE", Vec2::new(WIN_W - 180.0, 10.0), 2.0, Color::WHITE);
    ctx.renderer.draw_number(gs.score, Vec2::new(WIN_W - 80.0, 10.0), 2.0, Color::YELLOW);

    ctx.renderer.draw_text("COINS", Vec2::new(WIN_W / 2.0 - 60.0, 10.0), 2.0, Color::WHITE);
    ctx.renderer.draw_number(
        gs.coins_total - gs.coins_left,
        Vec2::new(WIN_W / 2.0 + 15.0, 10.0), 2.0, Color::YELLOW,
    );
    ctx.renderer.draw_text("/", Vec2::new(WIN_W / 2.0 + 45.0, 10.0), 2.0, Color::WHITE);
    ctx.renderer.draw_number(gs.coins_total, Vec2::new(WIN_W / 2.0 + 60.0, 10.0), 2.0, Color::WHITE);
}

fn draw_overlay(ctx: &mut Context, text: &str, color: Color) {
    // ⚠️ Нет draw_pixel — рисуем затемнение через полупрозрачный прямоугольник
    // (полупрозрачность через draw_rect с тёмным цветом)
    ctx.renderer.draw_rect(
        Vec2::new(WIN_W / 2.0, WIN_H / 2.0),
        Vec2::new(WIN_W, 80.0),
        Color::rgb(0, 0, 0),
    );

    // ⚠️ scale — f32
    let text_w = text.len() as f32 * 18.0;
    ctx.renderer.draw_text(
        text,
        Vec2::new(WIN_W / 2.0 - text_w / 2.0, WIN_H / 2.0 - 14.0),
        3.0,
        color,
    );
}

// ─── Утилиты ──────────────────────────────────────────────────────────────

fn spawn_particles(ctx: &mut Context, pos: Vec2, _size: Vec2, count: u32, color: Color) {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();

    for i in 0..count {
        (pos.x as u32, pos.y as u32, i).hash(&mut h);
        let hash  = h.finish();
        let angle = (hash % 628) as f32 / 100.0;
        let speed = 80.0 + (hash >> 8) as f32 % 160.0;

        let e        = ctx.world.spawn();
        let lifetime = 0.3 + i as f32 * 0.05;
        ctx.world.add(e, Transform::new(pos.x, pos.y, 4.0, 4.0));
        ctx.world.add(e, Sprite::new(color));
        ctx.world.add(e, RigidBody::new(0.1)
            .with_velocity(angle.cos() * speed, angle.sin() * speed - 60.0));
        ctx.world.add(e, Particle { lifetime, max_lifetime: lifetime });
    }
}