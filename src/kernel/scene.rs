/// Машина состояний игры
/// Позволяет переключаться между Menu / Playing / Paused / GameOver
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Menu,
    Playing,
    Paused,
    GameOver,
    Victory,
}

impl Scene {
    pub fn is_playing(&self) -> bool { *self == Scene::Playing }
    pub fn is_game_over(&self) -> bool { *self == Scene::GameOver || *self == Scene::Victory }
}

/// Глобальное состояние игры — удобно хранить здесь всё что живёт дольше одного уровня
pub struct GameState {
    pub scene:       Scene,
    pub score:       u32,
    pub lives:       u32,
    pub level:       u32,
    pub coins_total: u32,
    pub coins_left:  u32,
    pub time:        f32,   // время уровня
}

impl GameState {
    pub fn new() -> Self {
        Self {
            scene:       Scene::Menu,
            score:       0,
            lives:       3,
            level:       1,
            coins_total: 0,
            coins_left:  0,
            time:        0.0,
        }
    }

    pub fn start_level(&mut self, coin_count: u32) {
        self.scene      = Scene::Playing;
        self.coins_total = coin_count;
        self.coins_left  = coin_count;
        self.time        = 0.0;
    }

    pub fn collect_coin(&mut self) {
        self.score += 100;
        if self.coins_left > 0 { self.coins_left -= 1; }
        if self.coins_left == 0 { self.scene = Scene::Victory; }
    }

    pub fn die(&mut self) {
        if self.lives > 0 { self.lives -= 1; }
        if self.lives == 0 { self.scene = Scene::GameOver; }
        else               { self.scene = Scene::Playing; }
    }

    pub fn restart(&mut self, coin_count: u32) {
        self.lives  = 3;
        self.score  = 0;
        self.start_level(coin_count);
    }
}
