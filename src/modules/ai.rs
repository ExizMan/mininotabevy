use crate::math::math::Vec2;

/// Плавно двигаться к target со скоростью speed (px/s)
pub fn move_toward(current: f32, target: f32, speed: f32, dt: f32) -> f32 {
    let diff = target - current;
    let step = speed * dt;
    if diff.abs() <= step { target } else { current + diff.signum() * step }
}

/// Скорость AI-ракетки по Y для слежения за мячом
pub fn track_target(my_y: f32, target_y: f32, speed: f32, dead_zone: f32) -> f32 {
    let diff = target_y - my_y;
    if diff.abs() < dead_zone { 0.0 } else { diff.signum() * speed }
}

/// Линейный прогноз — куда придёт мяч на линии x = target_x
pub fn predict_ball_y(ball_pos: Vec2, ball_vel: Vec2, target_x: f32) -> Option<f32> {
    if ball_vel.x.abs() < 0.1 { return None; }
    let t = (target_x - ball_pos.x) / ball_vel.x;
    if t < 0.0 { return None; }
    Some(ball_pos.y + ball_vel.y * t)
}
