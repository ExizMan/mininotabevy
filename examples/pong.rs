/// Пинг-понг на micro_engine v0.3 (OpenGL)
/// Запуск: cargo run --example pong
///
/// W / S  — ракетка игрока (левая)
/// ИИ управляет правой ракеткой автоматически
/// ESC    — выход

use micro_engine::prelude::*;

// ─── Константы ────────────────────────────────────────────────────────────

const WIN_W:      f32 = 800.0;
const WIN_H:      f32 = 600.0;
const PADDLE_W:   f32 = 14.0;
const PADDLE_H:   f32 = 90.0;
const PADDLE_SPD: f32 = 320.0;
const BALL_SIZE:  f32 = 12.0;
const BALL_SPD:   f32 = 380.0;
const AI_SPD:     f32 = 270.0;
const AI_DEAD:    f32 = 10.0;
const PADDLE_X:   f32 = 50.0;

// ─── Resource-сущность ────────────────────────────────────────────────────

const RES_ENTITY: Entity = 0;

#[derive(Clone, Copy)]
struct PongState {
    score_player: u32,
    score_ai:     u32,
}

// ─── main ──────────────────────────────────────────────────────────────────

fn main() {
    App::new()
        // ⚠️ window() теперь принимает u32, не usize
        .window(WIN_W as u32, WIN_H as u32, "Pong — micro_engine")
        .target_fps(60)
        .add_startup_system(setup)
        .add_system(player_input)
        .add_system(ai_movement)
        .add_system(ball_movement)
        .add_system(ball_wall_bounce)
        .add_system(ball_paddle_collision)
        .add_system(ball_out_of_bounds)
        .add_render_system(render)
        .run();
}

// ─── Startup ───────────────────────────────────────────────────────────────

fn setup(ctx: &mut Context) {
    let res = ctx.world.spawn(); // id == RES_ENTITY (0)
    ctx.world.add(res, PongState { score_player: 0, score_ai: 0 });

    // Ракетка игрока (левая)
    let player = ctx.world.spawn();
    ctx.world.add(player, Transform::new(PADDLE_X, WIN_H / 2.0, PADDLE_W, PADDLE_H));
    ctx.world.add(player, Sprite::new(Color::BLUE));
    ctx.world.add(player, Player);
    ctx.world.add(player, Velocity::new(0.0, 0.0));

    // Ракетка ИИ (правая)
    let ai = ctx.world.spawn();
    ctx.world.add(ai, Transform::new(WIN_W - PADDLE_X, WIN_H / 2.0, PADDLE_W, PADDLE_H));
    ctx.world.add(ai, Sprite::new(Color::RED));
    ctx.world.add(ai, AiPaddle);
    ctx.world.add(ai, Velocity::new(0.0, 0.0));

    spawn_ball(ctx.world);
}

fn spawn_ball(world: &mut World) {
    let ball = world.spawn();
    world.add(ball, Transform::new(WIN_W / 2.0, WIN_H / 2.0, BALL_SIZE, BALL_SIZE));
    world.add(ball, Sprite::new(Color::WHITE));
    world.add(ball, Ball);
    world.add(ball, Velocity::new(BALL_SPD * 0.707, BALL_SPD * 0.707));
}

// ─── Системы: логика ───────────────────────────────────────────────────────

fn player_input(ctx: &mut Context) {
    // ⚠️ winit KeyCode: KeyW / KeyS вместо W / S
    let axis = ctx.input.axis(KeyCode::KeyS, KeyCode::KeyW);

    for e in ctx.world.entities_with::<Player>() {
        if let Some(t) = ctx.world.get_mut::<Transform>(e) {
            t.pos.y -= axis * PADDLE_SPD * ctx.dt;
            let half = PADDLE_H / 2.0;
            t.pos.y = t.pos.y.clamp(half, WIN_H - half);
        }
    }
}

fn ai_movement(ctx: &mut Context) {
    let ball_ids = ctx.world.entities_with::<Ball>();
    if ball_ids.is_empty() { return; }
    let ball_id = ball_ids[0];

    let (ball_pos, ball_vel) = {
        let t = ctx.world.get::<Transform>(ball_id).unwrap();
        let v = ctx.world.get::<Velocity>(ball_id).unwrap();
        (t.pos, v.as_vec2())
    };

    let target_y = predict_ball_y(ball_pos, ball_vel, WIN_W - PADDLE_X)
        .unwrap_or(ball_pos.y);

    for e in ctx.world.entities_with::<AiPaddle>() {
        let vy = {
            let t = ctx.world.get::<Transform>(e).unwrap();
            track_target(t.pos.y, target_y, AI_SPD, AI_DEAD)
        };
        if let Some(t) = ctx.world.get_mut::<Transform>(e) {
            t.pos.y += vy * ctx.dt;
            let half = PADDLE_H / 2.0;
            t.pos.y = t.pos.y.clamp(half, WIN_H - half);
        }
    }
}

fn ball_movement(ctx: &mut Context) {
    for id in ctx.world.entities_with::<Ball>() {
        let vel = ctx.world.get::<Velocity>(id).map(|v| (v.x, v.y));
        if let Some((vx, vy)) = vel {
            if let Some(t) = ctx.world.get_mut::<Transform>(id) {
                t.pos.x += vx * ctx.dt;
                t.pos.y += vy * ctx.dt;
            }
        }
    }
}

fn ball_wall_bounce(ctx: &mut Context) {
    for id in ctx.world.entities_with::<Ball>() {
        let (y, half_h) = {
            let t = ctx.world.get::<Transform>(id).unwrap();
            (t.pos.y, t.size.y / 2.0)
        };
        if y - half_h <= 0.0 || y + half_h >= WIN_H {
            if let Some(v) = ctx.world.get_mut::<Velocity>(id) {
                v.y = -v.y;
            }
        }
    }
}

fn ball_paddle_collision(ctx: &mut Context) {
    let mut paddles: Vec<(Entity, Transform)> = Vec::new();
    for e in ctx.world.entities_with::<Player>()
        .into_iter()
        .chain(ctx.world.entities_with::<AiPaddle>())
    {
        if let Some(t) = ctx.world.get::<Transform>(e) {
            paddles.push((e, *t));
        }
    }

    for ball_id in ctx.world.entities_with::<Ball>() {
        let ball_t = *ctx.world.get::<Transform>(ball_id).unwrap();

        for (_, paddle_t) in &paddles {
            let result = check_collision(&ball_t, paddle_t);
            if result.hit {
                if let Some(v) = ctx.world.get_mut::<Velocity>(ball_id) {
                    v.x = -v.x;
                    let rel = (ball_t.pos.y - paddle_t.pos.y) / (paddle_t.size.y / 2.0);
                    v.y = rel * BALL_SPD * 0.75;
                    v.set_speed(BALL_SPD);
                }
                break;
            }
        }
    }
}

fn ball_out_of_bounds(ctx: &mut Context) {
    let mut to_despawn    = Vec::new();
    let mut scored_player = false;
    let mut scored_ai     = false;

    for id in ctx.world.entities_with::<Ball>() {
        if let Some(t) = ctx.world.get::<Transform>(id) {
            if t.pos.x < 0.0 {
                scored_ai = true;
                to_despawn.push(id);
            } else if t.pos.x > WIN_W {
                scored_player = true;
                to_despawn.push(id);
            }
        }
    }

    if scored_player {
        if let Some(s) = ctx.world.get_mut::<PongState>(RES_ENTITY) {
            s.score_player += 1;
        }
    }
    if scored_ai {
        if let Some(s) = ctx.world.get_mut::<PongState>(RES_ENTITY) {
            s.score_ai += 1;
        }
    }

    for id in to_despawn { ctx.world.despawn(id); }

    if ctx.world.entities_with::<Ball>().is_empty() {
        spawn_ball(ctx.world);
    }
}

// ─── Рендер ───────────────────────────────────────────────────────────────

fn render(ctx: &mut Context) {
    // ⚠️ OpenGL: set_clear_color + clear() вместо clear(Color)
    ctx.renderer.set_clear_color(Color::rgb(15, 15, 25));
    ctx.renderer.clear();

    // Центральная пунктирная линия — рисуем через прямоугольники
    // (draw_dashed_line_v убрана — была CPU-only)
    let dash_h   = 14.0;
    let gap_h    = 8.0;
    let step     = dash_h + gap_h;
    let mut y    = 0.0;
    while y < WIN_H {
        ctx.renderer.draw_rect(
            Vec2::new(WIN_W / 2.0, y + dash_h / 2.0),
            Vec2::new(2.0, dash_h),
            Color::rgb(60, 60, 80),
        );
        y += step;
    }

    // Все спрайты
    for e in ctx.world.entities_with::<Sprite>() {
        let color = ctx.world.get::<Sprite>(e).map(|s| s.color).unwrap_or(Color::WHITE);
        if let Some(t) = ctx.world.get::<Transform>(e) {
            ctx.renderer.draw_rect(t.pos, t.size, color);
        }
    }

    // Счёт
    // ⚠️ draw_text/draw_number теперь принимают f32 scale, не usize
    if let Some(s) = ctx.world.get::<PongState>(RES_ENTITY) {
        // Игрок — слева от центра
        ctx.renderer.draw_number(
            s.score_player,
            Vec2::new(WIN_W / 2.0 - 80.0, 20.0),
            5.0,
            Color::BLUE,
        );
        // ИИ — справа от центра
        ctx.renderer.draw_number(
            s.score_ai,
            Vec2::new(WIN_W / 2.0 + 45.0, 20.0),
            5.0,
            Color::RED,
        );
    }
}