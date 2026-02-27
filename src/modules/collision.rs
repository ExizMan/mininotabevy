use crate::modules::components::Transform;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollisionSide {
    Left, Right, Top, Bottom,
}

#[derive(Debug, Clone, Copy)]
pub struct CollisionResult {
    pub hit:  bool,
    pub side: Option<CollisionSide>,
}

impl CollisionResult {
    pub fn none() -> Self { Self { hit: false, side: None } }
}

/// AABB-пересечение двух трансформов
pub fn aabb(a: &Transform, b: &Transform) -> CollisionResult {
    if a.right()  <= b.left()
    || a.left()   >= b.right()
    || a.bottom() <= b.top()
    || a.top()    >= b.bottom()
    {
        return CollisionResult::none();
    }

    // Вычисляем перекрытия по обеим осям
    let overlap_x = f32::min(a.right(), b.right()) - f32::max(a.left(), b.left());
    let overlap_y = f32::min(a.bottom(), b.bottom()) - f32::max(a.top(), b.top());

    let side = if overlap_x < overlap_y {
        if a.pos.x < b.pos.x { CollisionSide::Right } else { CollisionSide::Left }
    } else {
        if a.pos.y < b.pos.y { CollisionSide::Bottom } else { CollisionSide::Top }
    };

    CollisionResult { hit: true, side: Some(side) }
}
