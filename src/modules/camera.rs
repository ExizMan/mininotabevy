use crate::math::math::Vec2;

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub offset: Vec2,

    pub screen_w: f32,
    pub screen_h: f32,

    pub smoothing: f32,

    pub bounds_min: Vec2,
    pub bounds_max: Vec2,
}

impl Camera {
    pub fn new(screen_w: f32, screen_h: f32) -> Self {
        Self {
            offset: Vec2::ZERO,
            screen_w,
            screen_h,
            smoothing: 0.08,
            bounds_min: Vec2::ZERO,
            bounds_max: Vec2::new(f32::MAX, f32::MAX),
        }
    }

    pub fn with_bounds(mut self, world_w: f32, world_h: f32) -> Self {
        self.bounds_max = Vec2::new(
            (world_w - self.screen_w).max(0.0),
            (world_h - self.screen_h).max(0.0),
        );
        self
    }

    pub fn with_smoothing(mut self, s: f32) -> Self { self.smoothing = s; self }

    pub fn center_on(&mut self, target: Vec2) {
        self.offset = Vec2::new(
            target.x - self.screen_w / 2.0,
            target.y - self.screen_h / 2.0,
        );
        self.clamp();
    }

    pub fn follow(&mut self, target: Vec2, dt: f32) {
        let desired = Vec2::new(
            target.x - self.screen_w / 2.0,
            target.y - self.screen_h / 2.0,
        );
        // Lerp: offset += (desired - offset) * lerp_factor
        let factor = 1.0 - (1.0 - self.smoothing).powf(dt * 60.0); // frame-rate independent
        self.offset.x += (desired.x - self.offset.x) * factor;
        self.offset.y += (desired.y - self.offset.y) * factor;
        self.clamp();
    }

    fn clamp(&mut self) {
        self.offset.x = self.offset.x.clamp(self.bounds_min.x, self.bounds_max.x);
        self.offset.y = self.offset.y.clamp(self.bounds_min.y, self.bounds_max.y);
    }

    pub fn world_to_screen(&self, world_pos: Vec2) -> Vec2 {
        Vec2::new(world_pos.x - self.offset.x, world_pos.y - self.offset.y)
    }

    pub fn screen_to_world(&self, screen_pos: Vec2) -> Vec2 {
        Vec2::new(screen_pos.x + self.offset.x, screen_pos.y + self.offset.y)
    }

    pub fn is_visible(&self, world_pos: Vec2, margin: f32) -> bool {
        let sp = self.world_to_screen(world_pos);
        sp.x > -margin && sp.x < self.screen_w + margin
            && sp.y > -margin && sp.y < self.screen_h + margin
    }
}
