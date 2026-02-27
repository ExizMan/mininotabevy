//! micro_engine v0.3 — минимальный 2D движок с OpenGL рендером

// ─── Объявляем папки как модули ───────────────────────────────────────────

pub mod kernel;   // app, world, events, scene
pub mod math;     // math (Vec2), color (Color)
pub mod input;    // input (Input, KeyCode)
pub mod modules;  // physics, tilemap, camera, collision, components, ai
pub mod render;   // renderer, batch, shader, texture

// ─── Prelude — один импорт для всего ─────────────────────────────────────

pub mod prelude {
    // Движок
    pub use crate::kernel::app::{App, Context};

    // Математика
    pub use crate::math::math::Vec2;
    pub use crate::math::color::Color;

    // Ввод
    pub use crate::input::input::{Input, KeyCode};

    // ECS
    pub use crate::kernel::world::{World, Entity};

    // Компоненты
    pub use crate::modules::components::{Transform, Velocity, Sprite, Player, AiPaddle, Ball};

    // Коллизия
    pub use crate::modules::collision::{aabb as check_collision, CollisionSide, CollisionResult};

    // AI
    pub use crate::modules::ai::{move_toward, track_target, predict_ball_y};

    // Физика
    pub use crate::modules::physics::{RigidBody, PhysicsConfig, PhysicsContact, physics_step};

    // Тайлмап
    pub use crate::modules::tilemap::{Tilemap, Tile, TileKind, TilemapContact};

    // Камера
    pub use crate::modules::camera::Camera;

    // События
    pub use crate::kernel::events::{
        EventBus, CoinCollected, PlayerDied, LevelComplete, RestartRequested,
    };

    // Сцена
    pub use crate::kernel::scene::{Scene, GameState};

    // Рендер (нужен для tilemap.draw)
    pub use crate::render::renderer::Renderer;
    pub use crate::render::batch::SpriteInstance;
}