# micro_engine — Архитектура v0.3

> Минимальный 2D игровой движок на Rust.  
> Вдохновлён Bevy, не зависит от него.  
> Рендер: OpenGL 3.3 через winit + glutin.

---

## Оглавление

1. [Обзор и принципы](#1-обзор-и-принципы)
2. [Стек зависимостей](#2-стек-зависимостей)
3. [Структура файлов](#3-структура-файлов)
4. [Слои архитектуры](#4-слои-архитектуры)
5. [Ядро: ECS (world.rs)](#5-ядро-ecs-worldrs)
6. [Игровой цикл (app.rs)](#6-игровой-цикл-apprs)
7. [Математика (math.rs, color.rs)](#7-математика-mathrs-colorrs)
8. [OpenGL рендер](#8-opengl-рендер)
9. [Физика (physics.rs)](#9-физика-physicsrs)
10. [Тайлмап (tilemap.rs)](#10-тайлмап-tilemaprs)
11. [Камера (camera.rs)](#11-камера-camerars)
12. [Ввод (input.rs)](#12-ввод-inputrs)
13. [События (events.rs)](#13-события-eventsrs)
14. [Сцена и состояние (scene.rs)](#14-сцена-и-состояние-sceners)
15. [AI (ai.rs)](#15-ai-airs)
16. [Коллизии (collision.rs)](#16-коллизии-collisionrs)
17. [Поток данных за один кадр](#17-поток-данных-за-один-кадр)
18. [Как добавить новую игру](#18-как-добавить-новую-игру)
19. [Известные ограничения и пути развития](#19-известные-ограничения-и-пути-развития)

---

## 1. Обзор и принципы

### Философия

- **Минимум зависимостей** — только то что реально нужно
- **Нет магии** — весь код читается без знания сторонних фреймворков
- **ECS как в Bevy** — данные отдельно от логики, системы получают контекст
- **Расширяемость** — каждый модуль независим, заменяем по частям

### Чего нет намеренно

- Асинхронности
- Многопоточности (пока)
- Скриптового языка
- Встроенного редактора
- Сцен через файлы (только код)

---

## 2. Стек зависимостей

```
┌─────────────────────────────────────────────────────────┐
│                      Игра (examples/)                    │
├─────────────────────────────────────────────────────────┤
│                    micro_engine API                      │
│          prelude::* — всё нужное одним импортом          │
├──────────┬──────────┬──────────┬──────────┬─────────────┤
│  world   │ physics  │ tilemap  │  events  │   scene     │
│  (ECS)   │          │          │ (bus)    │   (FSM)     │
├──────────┴──────────┴──────────┴──────────┴─────────────┤
│                     renderer                             │
│          batch.rs → shader.rs → texture.rs              │
├─────────────────────────────────────────────────────────┤
│                      app.rs                              │
│              winit event loop + OpenGL ctx               │
├──────────────────────┬──────────────────────────────────┤
│   winit 0.29         │  glutin 0.31 + glutin-winit 0.4  │
│   (окно, события)    │  (OpenGL контекст)               │
├──────────────────────┴──────────────────────────────────┤
│                    gl 0.14 (raw OpenGL bindings)         │
│                    image 0.24 (PNG/JPEG загрузка)        │
└─────────────────────────────────────────────────────────┘
```

### Почему именно этот стек

| Крейт | Зачем | Альтернатива |
|-------|-------|-------------|
| `winit` | Кроссплатформенное окно, события | `sdl2` (С-зависимость) |
| `glutin` | OpenGL контекст для winit | `sdl2` + gl |
| `gl` | Raw OpenGL биндинги | `glow` (абстракция) |
| `image` | PNG/JPEG декодирование | `stb_image` (unsafe C) |

---

## 3. Структура файлов

```
micro_engine/
│
├── Cargo.toml
│
├── src/
│   │
│   ├── lib.rs              — публичный API, pub mod, prelude
│   │
│   ├── ── Ядро движка ──────────────────────────────────────
│   ├── app.rs              — App builder, игровой цикл, Context
│   ├── world.rs            — ECS: Entity, World, хранилища компонентов
│   ├── events.rs           — EventBus: типизированная шина событий
│   ├── scene.rs            — GameState, машина состояний Scene
│   │
│   ├── ── Математика ───────────────────────────────────────
│   ├── math.rs             — Vec2 (своя реализация, без внешних крейтов)
│   ├── color.rs            — Color RGB + to_f32() для OpenGL
│   │
│   ├── ── Рендер (OpenGL) ──────────────────────────────────
│   ├── renderer.rs         — Renderer: высокоуровневое API рисования
│   ├── batch.rs            — SpriteBatch: группировка draw calls
│   ├── shader.rs           — ShaderProgram: компиляция GLSL
│   ├── texture.rs          — TextureCache: загрузка и кэш PNG текстур
│   ├── shaders/
│   │   ├── sprite.vert     — вершинный шейдер спрайтов
│   │   ├── sprite.frag     — фрагментный шейдер спрайтов
│   │   ├── particle.vert   — вершинный шейдер частиц (instancing)
│   │   └── particle.frag   — фрагментный шейдер частиц
│   │
│   ├── ── Ввод ─────────────────────────────────────────────
│   ├── input.rs            — Input: текущие/предыдущие нажатия, axis()
│   │
│   ├── ── Игровые системы ──────────────────────────────────
│   ├── physics.rs          — RigidBody, PhysicsConfig, physics_step()
│   ├── tilemap.rs          — Tilemap, Tile, TileKind, resolve_body()
│   ├── camera.rs           — Camera: follow(), world_to_screen()
│   ├── collision.rs        — AABB: aabb(), CollisionSide
│   ├── ai.rs               — move_toward(), track_target(), predict_ball_y()
│   └── components.rs       — Transform, Velocity, Sprite, маркеры
│
└── examples/
    ├── pong.rs             — пинг-понг (2 ракетки, мяч, AI)
    └── platformer.rs       — платформер (физика, тайлы, монеты, враги)
```

---

## 4. Слои архитектуры

```
┌────────────────────────────────────────┐
│           ИГРОВОЙ КОД                  │  examples/pong.rs
│   fn setup(), fn update(), fn render() │  examples/platformer.rs
└──────────────┬─────────────────────────┘
               │ использует
┌──────────────▼─────────────────────────┐
│           КОНТЕКСТ (Context)            │  app.rs
│   .world  .input  .renderer  .events   │
│   .dt     .time                        │
└──────┬──────┬──────┬──────┬────────────┘
       │      │      │      │
  ┌────▼──┐ ┌─▼──┐ ┌─▼────┐ ┌─▼──────┐
  │ World │ │Input│ │Render│ │Events  │
  │  ECS  │ │     │ │  GL  │ │  Bus   │
  └───┬───┘ └─────┘ └──┬───┘ └────────┘
      │                 │
  ┌───▼───────────┐  ┌──▼──────────────┐
  │  Компоненты   │  │  SpriteBatch    │
  │  Transform    │  │  ShaderProgram  │
  │  RigidBody    │  │  TextureCache   │
  │  Tilemap      │  └─────────────────┘
  │  Camera       │
  │  GameState    │
  └───────────────┘
```

---

## 5. Ядро: ECS (world.rs)

### Что такое ECS

ECS (Entity-Component-System) — паттерн где:
- **Entity** — просто число (`u32`), идентификатор объекта
- **Component** — данные без логики (Transform, Velocity, RigidBody...)
- **System** — функция, работающая с компонентами

Нет классов типа `class Player { ... }`. Вместо этого:

```rust
let player = world.spawn();               // Entity = 1
world.add(player, Transform::new(100., 200., 26., 26.));
world.add(player, RigidBody::new(1.0));
world.add(player, Player);               // маркер
```

### Хранилище

```rust
pub struct World {
    next_id:    Entity,
    components: HashMap<TypeId, HashMap<Entity, Box<dyn Any>>>,
    to_remove:  Vec<Entity>,
}
```

Двухуровневый `HashMap`: внешний ключ — тип компонента (`TypeId::of::<Transform>()`), внутренний — Entity. Компонент хранится как `Box<dyn Any>` и восстанавливается через `downcast_ref`.

### API

```rust
// Создание/удаление
let e = world.spawn() -> Entity
world.despawn(e)           // отложенное удаление
world.flush_despawn()      // применяется движком в конце кадра

// Компоненты
world.add(e, component)
world.get::<C>(e) -> Option<&C>
world.get_mut::<C>(e) -> Option<&mut C>
world.remove::<C>(e)
world.has::<C>(e) -> bool

// Запросы
world.entities_with::<C>() -> Vec<Entity>
world.query::<C>() -> impl Iterator<(Entity, &C)>
```

### Почему не generics-запросы как в Bevy

Bevy позволяет `Query<(&Transform, &mut Velocity)>`. Это требует сложных lifetimes и trait magic. Для нашего движка выбран более простой подход — двойной lookup: сначала список entity, потом `get` по каждой. Проще читать, проще дебажить.

---

## 6. Игровой цикл (app.rs)

### Builder pattern

```rust
App::new()
    .window(800, 600, "Game")
    .add_startup_system(setup)    // вызов 1 раз
    .add_system(update)           // каждый кадр
    .add_render_system(draw)      // после update
    .run();                       // блокирует поток
```

### Winit event loop

`App::run()` создаёт winit `EventLoop` и передаёт управление ему. Движок обрабатывает события:

```
WindowEvent::CloseRequested     → elwt.exit()
WindowEvent::KeyboardInput      → input.handle_key()
WindowEvent::Resized            → renderer.resize()
Event::AboutToWait              → кадр игры
```

`AboutToWait` — это «нет событий, можно рисовать». Здесь происходит:

```
1. input.end_frame()          — сбрасываем just_pressed/just_released
2. update_systems()           — логика игры
3. world.flush_despawn()      — удаляем помеченные сущности
4. events.flush()             — pending → current события
5. render_systems()           — игровой рендер (заполняет batch)
6. renderer.present()         — отправка batch на GPU
7. gl_surface.swap_buffers()  — показываем кадр
```

### Context

Каждая система получает `&mut Context` — временную структуру со ссылками на всё:

```rust
pub struct Context<'a> {
    pub world:    &'a mut World,
    pub input:    &'a Input,
    pub renderer: &'a mut Renderer,
    pub events:   &'a mut EventBus,
    pub dt:       f32,    // delta time в секундах
    pub time:     f32,    // время с запуска
}
```

`Context` создаётся заново каждый кадр — никаких Arc/Mutex не нужно.

---

## 7. Математика (math.rs, color.rs)

### Vec2

Собственная реализация без зависимостей:

```rust
pub struct Vec2 { pub x: f32, pub y: f32 }
```

Методы: `new`, `splat`, `ZERO`, `ONE`, `length`, `normalize`, `dot`, `scale`.  
Трейты: `Add`, `Sub`, `Mul<f32>`, `AddAssign`, `SubAssign`, `Neg`.

**Система координат**: 0,0 = левый верхний угол, Y растёт вниз (стандарт для 2D игр и OpenGL с нашей проекцией).

### Color

```rust
pub struct Color { pub r: u8, pub g: u8, pub b: u8 }
```

Константы: `WHITE`, `BLACK`, `RED`, `GREEN`, `BLUE`, `YELLOW`, `GRAY`.

Методы:
- `to_u32()` → `0x00RRGGBB` (legacy, для совместимости)
- `to_f32()` → `[f32; 4]` RGBA для OpenGL uniform/vertex data
- `to_f32_alpha(a)` → с прозрачностью

---

## 8. OpenGL рендер

Рендер построен по схеме **Sprite Batching** — все объекты за кадр собираются в один буфер и отправляются на GPU минимальным количеством draw calls.

### Схема

```
Игра вызывает renderer.draw_rect() / draw_sprite() / draw_text()
           │
           ▼
     SpriteBatch.push(SpriteInstance)
           │
           │  (renderer.present() вызывается движком после render-систем)
           ▼
     Сортировка по z_order, затем по texture_id
           │
           ▼
     Генерация вершин: каждый спрайт → 4 вершины + 6 индексов
           │
           ▼
     gl::BufferSubData() → VBO + EBO
           │
           ▼
     По одному gl::DrawElements() на каждую группу текстур
```

### shader.rs — компиляция шейдеров

```rust
let program = ShaderProgram::from_source(SPRITE_VERT, SPRITE_FRAG)?;
program.bind();
program.set_mat4("u_projection", &matrix);
program.set_float("u_use_texture", 1.0);
```

Шейдеры вшиты в бинарник через `include_str!()` — не нужны файлы рядом с exe.

**sprite.vert**: принимает `a_pos` (vec2), `a_uv` (vec2), `a_color` (vec4). Умножает на `u_projection`.

**sprite.frag**: смешивает текстуру с tint-цветом. `u_use_texture=0` → чистый цвет, `=1` → текстура.

### texture.rs — кэш текстур

```rust
let tex_id = ctx.renderer.load_texture("assets/player.png")?;
ctx.renderer.draw_sprite(pos, size, tex_id, Color::WHITE);
```

`TextureCache` хранит `HashMap<String, TextureInfo>` — каждый файл загружается один раз. Параметры: `NEAREST` фильтрация (пиксель-арт стиль), `CLAMP_TO_EDGE` wrap.

### batch.rs — SpriteBatch

`SpriteInstance` — один спрайт/прямоугольник:

```rust
SpriteInstance {
    pos:      Vec2,      // центр в мировых координатах
    size:     Vec2,      // ширина × высота
    rotation: f32,       // радианы
    color:    [f32; 4],  // RGBA tint
    uv_min:   Vec2,      // UV для спрайт-атласа
    uv_max:   Vec2,
    texture:  GLuint,    // 0 = белая текстура (цветной прямоугольник)
    z_order:  i32,       // слой рендеринга
}
```

Builder-методы: `.with_rotation(a)`, `.with_color(c)`, `.with_z(z)`, `.with_alpha(a)`, `.with_uv(min, max)`.

VBO хранит вершины `[pos(2) + uv(2) + color(4)] × 4` на спрайт — 8 float × 4 = 32 байта на вершину. Максимум 65536 спрайтов за кадр (∼2MB буфер).

### renderer.rs — высокоуровневое API

```rust
// Примитивы
renderer.draw_rect(pos, size, color)
renderer.draw_rect_rotated(pos, size, rotation, color)
renderer.draw_rect_outline(pos, size, color, thickness)
renderer.draw_line(from, to, thickness, color)
renderer.draw_circle_filled(center, radius, color)

// Текстуры
renderer.draw_sprite(pos, size, texture_id, tint)
renderer.draw_sprite_ex(pos, size, tex, tint, rotation, alpha, z)
renderer.draw_atlas_sprite(pos, size, tex, atlas_w, atlas_h, src_x, src_y, src_w, src_h)

// Текст (пиксельный шрифт 5×7, A-Z, 0-9)
renderer.draw_text("SCORE", pos, scale, color)
renderer.draw_number(42, pos, scale, color)

// Управление кадром
renderer.set_camera(offset)      // смещение камеры
renderer.set_clear_color(color)
renderer.clear()                 // в начале render-системы
// renderer.present() вызывается ДВИЖКОМ автоматически

// Загрузка ресурсов
renderer.load_texture("path.png") -> Result<GLuint, String>
```

### Ортографическая проекция

Матрица строится с учётом смещения камеры:

```
ortho(camera.x, camera.x + width, camera.y + height, camera.y)
```

Это значит: мировые координаты напрямую == экранные пиксели, с учётом того где камера. Y растёт вниз (как в экранных координатах).

---

## 9. Физика (physics.rs)

### RigidBody

```rust
pub struct RigidBody {
    pub velocity:      Vec2,
    pub acceleration:  Vec2,
    pub mass:          f32,
    pub restitution:   f32,   // 0.0 = нет отскока, 1.0 = идеальный
    pub friction:      f32,   // множитель скорости при контакте с полом
    pub gravity_scale: f32,   // 0=нет гравитации, 1=норма
    pub is_static:     bool,  // не двигается (платформы)
    pub on_ground:     bool,  // обновляется физикой каждый кадр
}
```

Builder-методы: `.with_restitution(r)`, `.with_friction(f)`, `.with_gravity_scale(s)`, `.with_velocity(x, y)`.  
Методы: `.apply_impulse(v)` (мгновенный), `.apply_force(v)` (накапливается до следующего шага).

### Интегратор — Symplectic Euler

Обычный Euler: `pos += vel * dt` — нестабилен при больших dt.  
Symplectic Euler: сначала обновляем скорость, потом позицию по новой скорости:

```
acceleration += gravity
velocity     += acceleration * dt    ← сначала скорость
position     += velocity * dt        ← потом позиция с новой скоростью
acceleration  = ZERO                 ← сброс (силы мгновенные)
```

### Substeps

Каждый кадр делится на N подшагов (обычно 2–3):

```rust
let sub_dt = dt / config.substeps as f32;
for _ in 0..config.substeps {
    integrate(world, config, sub_dt);
    resolve_collisions(world);
}
```

Это уменьшает туннелирование быстрых объектов и делает физику стабильнее.

### Разрешение коллизий Entity-Entity

Алгоритм: snapshot всех тел → проверка всех пар O(n²) → для каждого пересечения:

1. **Position correction** — выталкиваем объекты пропорционально обратным массам
2. **Impulse resolution** — применяем импульс по формуле:

```
j = -(1 + restitution) * (vel_b - vel_a) · normal
    ────────────────────────────────────────────────
              1/mass_a + 1/mass_b

velocity_a -= j * normal / mass_a
velocity_b += j * normal / mass_b
```

3. **on_ground** — если нормаль коллизии направлена вверх (y < -0.5), объект считается стоящим на земле.

### Физика с тайлмапом

Для тайлмапа используется отдельный метод `tilemap.resolve_body()` вместо общего physics_step — это быстрее (нет O(n²)) и позволяет обрабатывать специальные тайлы (шипы, монеты, платформы).

---

## 10. Тайлмап (tilemap.rs)

### Типы тайлов

```rust
pub enum TileKind {
    Empty,      // воздух
    Solid,      // стена
    Platform,   // сквозь снизу, стоять сверху
    Spike,      // убивает
    Coin,       // собирается
    Ladder,     // (для будущего)
}
```

### Загрузка из ASCII

```rust
const LEVEL: &[&str] = &[
    "####################",
    "#    o    o    o   #",
    "#  ===        ===  #",
    "#        ^^^       #",
    "####################",
];

let map = Tilemap::from_str(LEVEL, 32.0);
//  '#' = Solid, '=' = Platform, 'o' = Coin, '^' = Spike
```

### Коллизия объекта с картой

```rust
let contact = tilemap.resolve_body(
    &mut pos,         // позиция (модифицируется)
    &mut vel,         // скорость (модифицируется)
    size,             // AABB размер объекта
    restitution,      // упругость
);

// contact.ground   — приземлился
// contact.ceiling  — удар головой
// contact.left/right — боковое столкновение
// contact.spike    — попал на шипы
// contact.coins    — список (col, row) монет для сбора
```

### Рендер тайлмапа

```rust
tilemap.draw(&mut renderer, camera_offset);
// Рисует только видимые тайлы (culling по viewport)
// Coin → окружность, Spike → треугольник, Platform → полоса
```

---

## 11. Камера (camera.rs)

```rust
let mut camera = Camera::new(WIN_W, WIN_H)
    .with_bounds(WORLD_W, WORLD_H)  // не выходить за края мира
    .with_smoothing(0.08);          // коэффициент плавности

// Каждый кадр
camera.follow(player_pos, dt);      // плавное следование

// Передать рендеру
ctx.renderer.set_camera(camera.offset);
```

### Плавное следование (frame-rate independent lerp)

Обычный lerp `offset += (target - offset) * k` зависит от FPS.  
Frame-rate independent вариант:

```
factor = 1 - (1 - smoothing)^(dt * 60)
offset += (target - offset) * factor
```

При 60 FPS это эквивалентно `smoothing` за кадр, при 30 FPS — компенсирует вдвое больший dt.

### Конвертация координат

```rust
camera.world_to_screen(world_pos) -> Vec2   // для рендера объектов
camera.screen_to_world(screen_pos) -> Vec2  // для клика мышью
camera.is_visible(world_pos, margin) -> bool // culling
```

---

## 12. Ввод (input.rs)

Использует `winit::keyboard::KeyCode` — enum со всеми клавишами.

```rust
// В системах:
ctx.input.pressed(KeyCode::ArrowRight)         // удерживается
ctx.input.just_pressed(KeyCode::Space)         // только этот кадр
ctx.input.just_released(KeyCode::ShiftLeft)    // только этот кадр

// Ось: -1.0 / 0.0 / +1.0
let ax = ctx.input.axis(KeyCode::KeyA, KeyCode::KeyD);
```

### Внутренняя работа

Winit присылает `KeyboardInput` события с `ElementState::Pressed/Released`.  
`Input::handle_key()` вызывается из event loop в реальном времени.  
`Input::end_frame()` вызывается в начале каждого кадра — очищает `just_pressed/just_released`.

---

## 13. События (events.rs)

Шина событий позволяет системам общаться без прямых вызовов:

```rust
// Система A отправляет:
ctx.events.send(PlayerDied);
ctx.events.send(CoinCollected { col: 5, row: 3 });

// Система B читает в том же или следующем кадре:
if ctx.events.has::<PlayerDied>() { ... }
for ev in ctx.events.read::<CoinCollected>() {
    tilemap.set(ev.col, ev.row, Tile::empty());
}
```

### Механизм double-buffer

```rust
struct EventBus {
    current: HashMap<TypeId, Vec<Box<dyn Any>>>,  // читаем
    pending: HashMap<TypeId, Vec<Box<dyn Any>>>,  // пишем
}
```

`send()` → кладёт в `pending`.  
`flush()` (конец кадра) → swap: pending становится current, старый current очищается.  
Это гарантирует что события отправленные в кадре N читаются в кадре N (не N+1).

### Встроенные события

| Событие | Поля | Смысл |
|---------|------|-------|
| `PlayerDied` | — | Игрок умер |
| `CoinCollected` | `col, row` | Подобрана монета на карте |
| `LevelComplete` | — | Уровень пройден |
| `RestartRequested` | — | Игрок нажал restart |

Создавай свои события — любой тип реализующий `Any` (= все `'static` типы):

```rust
#[derive(Clone, Copy)]
struct EnemyKilled { pub enemy_id: Entity }

ctx.events.send(EnemyKilled { enemy_id: id });
```

---

## 14. Сцена и состояние (scene.rs)

```rust
pub enum Scene { Menu, Playing, Paused, GameOver, Victory }

pub struct GameState {
    pub scene:        Scene,
    pub score:        u32,
    pub lives:        u32,
    pub level:        u32,
    pub coins_total:  u32,
    pub coins_left:   u32,
    pub time:         f32,
}
```

Методы: `start_level(coin_count)`, `collect_coin()`, `die()`, `restart(coin_count)`.

`GameState` хранится как обычный компонент в World на "ресурс-сущности" с известным id:

```rust
const RES_ENTITY: Entity = 0;
// setup:
ctx.world.add(res, GameState::new());
// в системах:
ctx.world.get_mut::<GameState>(RES_ENTITY).unwrap()
```

---

## 15. AI (ai.rs)

```rust
// Плавное движение к цели
let new_y = move_toward(current_y, target_y, speed, dt);

// Скорость ракетки ИИ по Y
let vy = track_target(my_y, target_y, speed, dead_zone);

// Предсказание позиции мяча на линии x = target_x
let pred_y = predict_ball_y(ball_pos, ball_vel, target_x);
```

`predict_ball_y` — линейная экстраполяция без учёта отражений. Для пинг-понга достаточно, для более сложного ИИ нужно добавить отражения от стен.

---

## 16. Коллизии (collision.rs)

Простые AABB коллизии между двумя `Transform`:

```rust
let result = check_collision(&transform_a, &transform_b);
// result.hit  — bool
// result.side — Option<CollisionSide> (Left/Right/Top/Bottom)
```

Определение стороны: по наименьшему overlap (по X или Y).

**Когда использовать вместо physics.rs**: для простых игр без физики (пинг-понг, top-down шутер) где не нужна гравитация и импульсы — `check_collision` проще. Для платформеров и физических игр — `RigidBody` + `tilemap.resolve_body()`.

---

## 17. Поток данных за один кадр

```
winit: Event::AboutToWait
    │
    ├── input.end_frame()
    │       Очищает just_pressed/just_released
    │
    ├── for system in update_systems:
    │       system(&mut Context { world, input, renderer, events, dt, time })
    │       │
    │       ├── Читает: input.pressed(), world.get(), events.read()
    │       └── Пишет:  world.get_mut(), events.send(), world.despawn()
    │
    ├── world.flush_despawn()
    │       Удаляет сущности из всех хранилищ
    │
    ├── events.flush()
    │       pending → current, old current → clear
    │
    ├── for system in render_systems:
    │       system(&mut Context)
    │       │
    │       ├── renderer.clear()           — gl::Clear
    │       ├── renderer.draw_rect(...)    → batch.push(SpriteInstance)
    │       ├── renderer.draw_sprite(...)  → batch.push(SpriteInstance)
    │       └── renderer.draw_text(...)    → N × batch.push()
    │
    ├── renderer.present()
    │       ShaderProgram.bind()
    │       set_mat4("u_projection", ortho(camera...))
    │       batch.flush(white_texture)
    │           sort by z_order, texture
    │           BufferSubData(vertices, indices)
    │           for each texture group: DrawElements()
    │
    └── gl_surface.swap_buffers()
            Показываем кадр пользователю
```

---

## 18. Как добавить новую игру

### Минимальный шаблон

```rust
use micro_engine::prelude::*;

fn main() {
    App::new()
        .window(800, 600, "My Game")
        .add_startup_system(setup)
        .add_system(update)
        .add_render_system(render)
        .run();
}

fn setup(ctx: &mut Context) {
    let e = ctx.world.spawn();
    ctx.world.add(e, Transform::new(400.0, 300.0, 32.0, 32.0));
    ctx.world.add(e, Sprite::new(Color::GREEN));
}

fn update(ctx: &mut Context) {
    let ax = ctx.input.axis(KeyCode::ArrowLeft, KeyCode::ArrowRight);
    for id in ctx.world.entities_with::<Sprite>() {
        if let Some(t) = ctx.world.get_mut::<Transform>(id) {
            t.pos.x += ax * 200.0 * ctx.dt;
        }
    }
}

fn render(ctx: &mut Context) {
    ctx.renderer.set_clear_color(Color::rgb(20, 20, 30));
    ctx.renderer.clear();
    for id in ctx.world.entities_with::<Sprite>() {
        let color = ctx.world.get::<Sprite>(id).unwrap().color;
        let t = ctx.world.get::<Transform>(id).unwrap();
        ctx.renderer.draw_rect(t.pos, t.size, color);
    }
    // presenter вызывается движком сам
}
```

### Добавить текстуры

```rust
fn setup(ctx: &mut Context) {
    let tex = ctx.renderer.load_texture("assets/player.png")
        .expect("texture not found");
    let e = ctx.world.spawn();
    ctx.world.add(e, Transform::new(400.0, 300.0, 64.0, 64.0));
    ctx.world.add(e, TextureComponent { id: tex });
}

fn render(ctx: &mut Context) {
    ctx.renderer.clear();
    for id in ctx.world.entities_with::<TextureComponent>() {
        let tex = ctx.world.get::<TextureComponent>(id).unwrap().id;
        let t   = ctx.world.get::<Transform>(id).unwrap();
        ctx.renderer.draw_sprite(t.pos, t.size, tex, Color::WHITE);
    }
}
```

### Добавить физику

```rust
fn setup(ctx: &mut Context) {
    // Конфиг физики
    let res = ctx.world.spawn();
    ctx.world.add(res, PhysicsConfig { gravity: 900.0, ..Default::default() });

    // Тайлмап
    let map = Tilemap::from_str(LEVEL, 32.0);
    ctx.world.add(res, map);

    // Игрок с физическим телом
    let player = ctx.world.spawn();
    ctx.world.add(player, Transform::new(100.0, 100.0, 24.0, 24.0));
    ctx.world.add(player, RigidBody::new(1.0).with_friction(0.8));
}

fn update_physics(ctx: &mut Context) {
    let config = *ctx.world.get::<PhysicsConfig>(RES_ENTITY).unwrap();
    // ...интеграция + tilemap.resolve_body()
}
```

---

## 19. Известные ограничения и пути развития

### Текущие ограничения

| Что | Ограничение | Решение |
|-----|-------------|---------|
| ECS queries | Нет multi-component queries | Добавить `query2::<(A, B)>()` |
| Физика | O(n²) проверка пар | Broadphase (spatial hash) |
| Текст | Только 5×7 пиксельный шрифт | Интеграция `fontdue` |
| Звук | Нет | `kira` или `rodio` |
| Анимации | Нет | AnimationPlayer компонент |
| Тени | Нет | Shadow map шейдер |
| Тайлмап | Только прямоугольные тайлы | Наклонные тайлы |
| Сохранения | Нет | `serde` + JSON |

### Приоритетные улучшения

1. **Broadphase коллизии** — spatial hash для O(n log n) вместо O(n²)
2. **Звук** — добавить `kira` с API `ctx.audio.play("sound.ogg")`
3. **Sprite animation** — компонент `AnimationClip { frames, fps }`
4. **Tilemap from file** — загрузка из Tiled JSON формата
5. **Debug overlay** — рисование hitbox'ов, FPS счётчик
6. **Многопоточность** — системы без `&mut World` можно запускать параллельно

---

*Документация актуальна для micro_engine v0.3*
