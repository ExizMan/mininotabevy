use std::any::{Any, TypeId};
use std::collections::HashMap;

/// Шина событий — системы шлют и читают события без прямой связи
///
/// # Пример
/// ```rust
/// // Одна система отправляет:
/// ctx.events.send(PlayerDied { cause: "spike" });
///
/// // Другая система читает:
/// for ev in ctx.events.read::<PlayerDied>() {
///     println!("умер от: {}", ev.cause);
/// }
/// ```
pub struct EventBus {
    current:  HashMap<TypeId, Vec<Box<dyn Any>>>,
    pending:  HashMap<TypeId, Vec<Box<dyn Any>>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            current: HashMap::new(),
            pending: HashMap::new(),
        }
    }

    /// Отправить событие (будет доступно в этом же кадре)
    pub fn send<E: Any>(&mut self, event: E) {
        self.pending
            .entry(TypeId::of::<E>())
            .or_default()
            .push(Box::new(event));
    }

    /// Прочитать все события данного типа за кадр
    pub fn read<E: Any>(&self) -> impl Iterator<Item = &E> {
        self.current
            .get(&TypeId::of::<E>())
            .into_iter()
            .flat_map(|v| v.iter().filter_map(|b| b.downcast_ref::<E>()))
    }

    /// Есть ли хоть одно событие данного типа
    pub fn has<E: Any>(&self) -> bool {
        self.current
            .get(&TypeId::of::<E>())
            .map(|v| !v.is_empty())
            .unwrap_or(false)
    }

    /// Вызывается движком в конце кадра — pending → current, очищаем старые
    pub fn flush(&mut self) {
        self.current.clear();
        std::mem::swap(&mut self.current, &mut self.pending);
    }
}

// ─── Стандартные игровые события ─────────────────────────────────────────

/// Игрок подобрал монету
#[derive(Debug, Clone, Copy)]
pub struct CoinCollected {
    pub col: usize,
    pub row: usize,
}

/// Игрок умер
#[derive(Debug, Clone, Copy)]
pub struct PlayerDied;

/// Уровень пройден
#[derive(Debug, Clone, Copy)]
pub struct LevelComplete;

/// Запрос на перезапуск
#[derive(Debug, Clone, Copy)]
pub struct RestartRequested;
