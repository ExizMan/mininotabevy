
pub use winit::keyboard::KeyCode;

pub struct Input {
    current:  Vec<KeyCode>,
    previous: Vec<KeyCode>,
    just_p:   Vec<KeyCode>,
    just_r:   Vec<KeyCode>,
}

impl Input {
    pub fn new() -> Self {
        Self {
            current:  Vec::new(),
            previous: Vec::new(),
            just_p:   Vec::new(),
            just_r:   Vec::new(),
        }
    }

    pub fn handle_key(&mut self, key: KeyCode, pressed: bool) {
        if pressed {
            if !self.current.contains(&key) {
                self.current.push(key);
                self.just_p.push(key);
            }
        } else {
            self.current.retain(|&k| k != key);
            self.just_r.push(key);
        }
    }

    pub fn end_frame(&mut self) {
        self.previous = self.current.clone();
        self.just_p.clear();
        self.just_r.clear();
    }

    pub fn pressed(&self, key: KeyCode) -> bool {
        self.current.contains(&key)
    }

    pub fn just_pressed(&self, key: KeyCode) -> bool {
        self.just_p.contains(&key)
    }

    pub fn just_released(&self, key: KeyCode) -> bool {
        self.just_r.contains(&key)
    }

    pub fn axis(&self, neg: KeyCode, pos: KeyCode) -> f32 {
        let n = if self.pressed(neg) { -1.0 } else { 0.0 };
        let p = if self.pressed(pos) {  1.0 } else { 0.0 };
        n + p
    }
}
