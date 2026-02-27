use std::any::{Any, TypeId};
use std::collections::HashMap;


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

    pub fn send<E: Any>(&mut self, event: E) {
        self.pending
            .entry(TypeId::of::<E>())
            .or_default()
            .push(Box::new(event));
    }

    pub fn read<E: Any>(&self) -> impl Iterator<Item = &E> {
        self.current
            .get(&TypeId::of::<E>())
            .into_iter()
            .flat_map(|v| v.iter().filter_map(|b| b.downcast_ref::<E>()))
    }

    pub fn has<E: Any>(&self) -> bool {
        self.current
            .get(&TypeId::of::<E>())
            .map(|v| !v.is_empty())
            .unwrap_or(false)
    }

    pub fn flush(&mut self) {
        self.current.clear();
        std::mem::swap(&mut self.current, &mut self.pending);
    }
}


#[derive(Debug, Clone, Copy)]
pub struct CoinCollected {
    pub col: usize,
    pub row: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct PlayerDied;

#[derive(Debug, Clone, Copy)]
pub struct LevelComplete;

#[derive(Debug, Clone, Copy)]
pub struct RestartRequested;
