use crate::math::math::Vec2;
use crate::kernel::world::{World, Entity};
use crate::modules::components::Transform;

// ─── Компоненты физики ────────────────────────────────────────────────────

/// Физическое тело — добавь к сущности чтобы она участвовала в физике
#[derive(Clone, Copy, Debug)]
pub struct RigidBody {
    pub velocity:     Vec2,
    pub acceleration: Vec2,
    pub mass:         f32,   // кг (влияет на импульсы)
    pub restitution:  f32,   // упругость отскока: 0.0 = нет отскока, 1.0 = идеальный
    pub friction:     f32,   // трение: 0.0 = лёд, 1.0 = полная остановка
    pub gravity_scale: f32,  // множитель гравитации (0 = левитирует, 1 = норма, -1 = вверх)
    pub is_static:    bool,  // статическое тело (платформа) — не двигается
    pub on_ground:    bool,  // стоит ли на земле (обновляется физикой)
}

impl RigidBody {
    pub fn new(mass: f32) -> Self {
        Self {
            velocity:      Vec2::ZERO,
            acceleration:  Vec2::ZERO,
            mass,
            restitution:   0.3,
            friction:      0.85,
            gravity_scale: 1.0,
            is_static:     false,
            on_ground:     false,
        }
    }

    pub fn static_body() -> Self {
        Self { is_static: true, mass: f32::INFINITY, gravity_scale: 0.0, ..Self::new(0.0) }
    }

    pub fn with_restitution(mut self, r: f32) -> Self { self.restitution = r; self }
    pub fn with_friction(mut self, f: f32) -> Self { self.friction = f; self }
    pub fn with_gravity_scale(mut self, s: f32) -> Self { self.gravity_scale = s; self }
    pub fn with_velocity(mut self, vx: f32, vy: f32) -> Self {
        self.velocity = Vec2::new(vx, vy); self
    }

    /// Применить мгновенный импульс (например прыжок)
    pub fn apply_impulse(&mut self, impulse: Vec2) {
        if !self.is_static {
            self.velocity += impulse * (1.0 / self.mass);
        }
    }

    /// Применить силу (накапливается в acceleration, сбрасывается после шага)
    pub fn apply_force(&mut self, force: Vec2) {
        if !self.is_static {
            self.acceleration += force * (1.0 / self.mass);
        }
    }
}

// ─── Конфигурация физического мира ────────────────────────────────────────

#[derive(Clone, Copy, Debug)]
pub struct PhysicsConfig {
    pub gravity:          f32,   // ускорение гравитации (px/s²), обычно ~800–1200
    pub terminal_velocity: f32,  // максимальная скорость падения (px/s)
    pub substeps:         u32,   // подшаги интеграции за кадр (точность)
}

impl Default for PhysicsConfig {
    fn default() -> Self {
        Self {
            gravity:           900.0,
            terminal_velocity: 1200.0,
            substeps:          3,
        }
    }
}

// ─── Результат разрешения коллизии ────────────────────────────────────────

#[derive(Clone, Copy, Debug)]
pub struct PhysicsContact {
    pub entity_a:  Entity,
    pub entity_b:  Entity,
    pub normal:    Vec2,   // направление выталкивания A из B
    pub penetration: f32, // глубина проникновения
}

// ─── Шаг физики ───────────────────────────────────────────────────────────

/// Основная функция — вызывай каждый кадр
/// Возвращает список контактов для кастомной обработки в игре
pub fn physics_step(
    world: &mut World,
    config: &PhysicsConfig,
    dt: f32,
) -> Vec<PhysicsContact> {
    let sub_dt = dt / config.substeps as f32;

    let mut contacts = Vec::new();

    for _ in 0..config.substeps {
        // 1. Интеграция сил → скорость → позиция
        integrate(world, config, sub_dt);

        // 2. Обнаружение и разрешение коллизий
        let frame_contacts = resolve_collisions(world);
        contacts.extend(frame_contacts);
    }

    contacts
}

// ─── Интеграция (Symplectic Euler) ────────────────────────────────────────

fn integrate(world: &mut World, config: &PhysicsConfig, dt: f32) {
    // Сначала сбрасываем on_ground у всех
    let bodies = world.entities_with::<RigidBody>();
    for id in &bodies {
        if let Some(rb) = world.get_mut::<RigidBody>(*id) {
            if !rb.is_static { rb.on_ground = false; }
        }
    }

    for id in bodies {
        let (is_static, gravity_scale) = {
            let rb = world.get::<RigidBody>(id).unwrap();
            (rb.is_static, rb.gravity_scale)
        };
        if is_static { continue; }

        // Гравитация
        let gravity_force = Vec2::new(0.0, config.gravity * gravity_scale);

        if let Some(rb) = world.get_mut::<RigidBody>(id) {
            // Добавляем гравитацию к ускорению
            rb.acceleration += gravity_force;

            // Symplectic Euler: сначала скорость, потом позиция
            rb.velocity += rb.acceleration * dt;

            // Ограничение на скорость падения
            if rb.velocity.y > config.terminal_velocity {
                rb.velocity.y = config.terminal_velocity;
            }

            // Сбрасываем накопленное ускорение (силы — мгновенные)
            rb.acceleration = Vec2::ZERO;
        }

        // Обновляем позицию
        let vel = world.get::<RigidBody>(id).map(|rb| rb.velocity).unwrap();
        if let Some(t) = world.get_mut::<Transform>(id) {
            t.pos += vel * dt;
        }
    }
}

// ─── Обнаружение и разрешение коллизий AABB ───────────────────────────────

fn resolve_collisions(world: &mut World) -> Vec<PhysicsContact> {
    let mut contacts = Vec::new();

    let entities = world.entities_with::<RigidBody>();

    // Собираем снимок всех позиций/размеров за один проход
    let snapshots: Vec<(Entity, [f32; 4], bool)> = entities.iter().filter_map(|&id| {
        let t  = world.get::<Transform>(id)?;
        let rb = world.get::<RigidBody>(id)?;
        Some((id, [t.pos.x, t.pos.y, t.size.x, t.size.y], rb.is_static))
    }).collect();

    // Проверяем все пары
    for i in 0..snapshots.len() {
        for j in (i+1)..snapshots.len() {
            let (id_a, snap_a, static_a) = snapshots[i];
            let (id_b, snap_b, static_b) = snapshots[j];

            // Два статических — не проверяем
            if static_a && static_b { continue; }

            let [ax, ay, aw, ah] = snap_a;
            let [bx, by, bw, bh] = snap_b;

            // AABB overlap
            let dx = bx - ax;
            let dy = by - ay;
            let overlap_x = (aw + bw) / 2.0 - dx.abs();
            let overlap_y = (ah + bh) / 2.0 - dy.abs();

            if overlap_x <= 0.0 || overlap_y <= 0.0 { continue; }

            // Нормаль — по наименьшему перекрытию
            let (normal, penetration) = if overlap_x < overlap_y {
                (Vec2::new(if dx > 0.0 { -1.0 } else { 1.0 }, 0.0), overlap_x)
            } else {
                (Vec2::new(0.0, if dy > 0.0 { -1.0 } else { 1.0 }), overlap_y)
            };

            contacts.push(PhysicsContact { entity_a: id_a, entity_b: id_b, normal, penetration });

            // Разрешение: выталкиваем и корректируем скорости
            resolve_pair(world, id_a, id_b, normal, penetration);
        }
    }

    contacts
}

fn resolve_pair(
    world: &mut World,
    id_a: Entity, id_b: Entity,
    normal: Vec2, penetration: f32,
) {
    let (static_a, vel_a, rest_a, mass_a) = {
        let rb = world.get::<RigidBody>(id_a).unwrap();
        (rb.is_static, rb.velocity, rb.restitution, rb.mass)
    };
    let (static_b, vel_b, rest_b, mass_b) = {
        let rb = world.get::<RigidBody>(id_b).unwrap();
        (rb.is_static, rb.velocity, rb.restitution, rb.mass)
    };

    // Выталкивание — пропорционально массам
    let total_inv_mass = if static_a { 0.0 } else { 1.0 / mass_a }
                       + if static_b { 0.0 } else { 1.0 / mass_b };

    if total_inv_mass == 0.0 { return; }

    let correction = penetration / total_inv_mass * 0.8; // 0.8 = slop correction

    if !static_a {
        let push = normal * (correction * (1.0 / mass_a));
        if let Some(t) = world.get_mut::<Transform>(id_a) { t.pos += push; }
    }
    if !static_b {
        let push = normal * (-correction * (1.0 / mass_b));
        if let Some(t) = world.get_mut::<Transform>(id_b) { t.pos += push; }
    }

    // Относительная скорость вдоль нормали
    let rel_vel = vel_b - vel_a;
    let vel_along_normal = rel_vel.dot(normal);

    // Если разлетаются — не применяем импульс
    if vel_along_normal > 0.0 { return; }

    let restitution = rest_a.min(rest_b);
    let impulse_scalar = -(1.0 + restitution) * vel_along_normal / total_inv_mass;
    let impulse = normal * impulse_scalar;

    // on_ground: если нормаль направлена вверх (y < -0.5) — объект стоит на земле
    let is_floor_contact = normal.y < -0.5;

    if !static_a {
        if let Some(rb) = world.get_mut::<RigidBody>(id_a) {
            rb.velocity -= impulse * (1.0 / mass_a);
            // Трение по горизонтали при контакте с полом
            if is_floor_contact {
                rb.velocity.x *= rb.friction;
                rb.on_ground = true;
            }
        }
    }
    if !static_b {
        if let Some(rb) = world.get_mut::<RigidBody>(id_b) {
            rb.velocity += impulse * (1.0 / mass_b);
            if normal.y > 0.5 {  // нормаль вниз => b стоит на a
                rb.velocity.x *= rb.friction;
                rb.on_ground = true;
            }
        }
    }
}
