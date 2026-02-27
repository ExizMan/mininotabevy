use std::any::{Any, TypeId};
use std::collections::HashMap;

pub type Entity = u32;

/// Хранилище компонентов одного типа
type CompStorage = HashMap<Entity, Box<dyn Any>>;

/// Мир — хранит все сущности и их компоненты
pub struct World {
    next_id:    Entity,
    components: HashMap<TypeId, CompStorage>,
    to_remove:  Vec<Entity>,
}

impl World {
    pub fn new() -> Self {
        Self {
            next_id:    0,
            components: HashMap::new(),
            to_remove:  Vec::new(),
        }
    }

    /// Создать новую сущность
    pub fn spawn(&mut self) -> Entity {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// Добавить компонент к сущности
    pub fn add<C: Any>(&mut self, entity: Entity, component: C) {
        self.components
            .entry(TypeId::of::<C>())
            .or_default()
            .insert(entity, Box::new(component));
    }

    /// Получить иммутабельную ссылку на компонент
    pub fn get<C: Any>(&self, entity: Entity) -> Option<&C> {
        self.components
            .get(&TypeId::of::<C>())?
            .get(&entity)?
            .downcast_ref::<C>()
    }

    /// Получить мутабельную ссылку на компонент
    pub fn get_mut<C: Any>(&mut self, entity: Entity) -> Option<&mut C> {
        self.components
            .get_mut(&TypeId::of::<C>())?
            .get_mut(&entity)?
            .downcast_mut::<C>()
    }

    /// Удалить компонент у сущности
    pub fn remove<C: Any>(&mut self, entity: Entity) {
        if let Some(storage) = self.components.get_mut(&TypeId::of::<C>()) {
            storage.remove(&entity);
        }
    }

    /// Пометить сущность на удаление (применится после кадра)
    pub fn despawn(&mut self, entity: Entity) {
        self.to_remove.push(entity);
    }

    /// Применить отложенные удаления
    pub fn flush_despawn(&mut self) {
        for entity in self.to_remove.drain(..) {
            for storage in self.components.values_mut() {
                storage.remove(&entity);
            }
        }
    }

    /// Итерировать все сущности у которых есть компонент C
    pub fn query<C: Any>(&self) -> impl Iterator<Item = (Entity, &C)> {
        self.components
            .get(&TypeId::of::<C>())
            .into_iter()
            .flat_map(|storage| {
                storage.iter().filter_map(|(&id, boxed)| {
                    boxed.downcast_ref::<C>().map(|c| (id, c))
                })
            })
    }

    /// Получить все entity с компонентом C
    pub fn entities_with<C: Any>(&self) -> Vec<Entity> {
        self.components
            .get(&TypeId::of::<C>())
            .map(|s| s.keys().copied().collect())
            .unwrap_or_default()
    }

    /// Проверить, есть ли у сущности компонент C
    pub fn has<C: Any>(&self, entity: Entity) -> bool {
        self.components
            .get(&TypeId::of::<C>())
            .map(|s| s.contains_key(&entity))
            .unwrap_or(false)
    }
}
