// use winit::keyboard::KeyCode as WinitKey;

// Re-export winit KeyCode как наш KeyCode
pub use winit::keyboard::KeyCode;

/// Состояние клавиатуры — текущие и предыдущие нажатия
pub struct Input {
    current:  Vec<KeyCode>,
    previous: Vec<KeyCode>,
    just_p:   Vec<KeyCode>,   // нажаты в этом кадре
    just_r:   Vec<KeyCode>,   // отпущены в этом кадре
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

    /// Вызывается движком при событии клавиатуры (winit event)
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

    /// Вызывается движком в конце кадра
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

    /// Ось из двух клавиш: neg=-1, pos=+1, оба/никто=0
    pub fn axis(&self, neg: KeyCode, pos: KeyCode) -> f32 {
        let n = if self.pressed(neg) { -1.0 } else { 0.0 };
        let p = if self.pressed(pos) {  1.0 } else { 0.0 };
        n + p
    }
}
