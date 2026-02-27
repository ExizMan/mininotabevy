use crate::math::math::Vec2;
use crate::math::color::Color;
use crate::render::renderer::Renderer;

// ─── Типы тайлов ──────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileKind {
    Empty,        // воздух, нет коллизии
    Solid,        // твёрдая стена
    Platform,     // платформа — можно прыгнуть снизу, стоять сверху
    Spike,        // шипы — убивают
    Coin,         // монета — собирается
    Ladder,       // лестница — можно карабкаться
}

#[derive(Clone, Copy, Debug)]
pub struct Tile {
    pub kind:  TileKind,
    pub color: Color,
}

impl Tile {
    pub fn empty()    -> Self { Self { kind: TileKind::Empty,    color: Color::BLACK } }
    pub fn solid(c: Color) -> Self { Self { kind: TileKind::Solid, color: c } }
    pub fn platform() -> Self { Self { kind: TileKind::Platform, color: Color::rgb(120, 80, 40) } }
    pub fn spike()    -> Self { Self { kind: TileKind::Spike,    color: Color::RED } }
    pub fn coin()     -> Self { Self { kind: TileKind::Coin,     color: Color::YELLOW } }

    pub fn is_solid(&self) -> bool {
        matches!(self.kind, TileKind::Solid | TileKind::Platform)
    }

    pub fn has_collision(&self) -> bool {
        matches!(self.kind, TileKind::Solid | TileKind::Platform | TileKind::Spike)
    }
}

// ─── Тайлмап ──────────────────────────────────────────────────────────────

pub struct Tilemap {
    pub cols:      usize,
    pub rows:      usize,
    pub tile_size: f32,
    tiles:         Vec<Tile>,
}

impl Tilemap {
    pub fn new(cols: usize, rows: usize, tile_size: f32) -> Self {
        Self {
            cols, rows, tile_size,
            tiles: vec![Tile::empty(); cols * rows],
        }
    }

    /// Создать тайлмап из строковой карты
    /// Символы: ' ' = пусто, '#' = земля, '=' = платформа,
    ///          '^' = шипы, 'o' = монета
    pub fn from_str(data: &[&str], tile_size: f32) -> Self {
        let rows = data.len();
        let cols = data.iter().map(|r| r.len()).max().unwrap_or(0);
        let mut map = Self::new(cols, rows, tile_size);

        for (row, line) in data.iter().enumerate() {
            for (col, ch) in line.chars().enumerate() {
                let tile = match ch {
                    '#' => Tile::solid(Color::rgb(80, 80, 100)),
                    'G' => Tile::solid(Color::rgb(60, 140, 60)),  // трава (верхний слой)
                    '=' => Tile::platform(),
                    '^' => Tile::spike(),
                    'o' => Tile::coin(),
                    _   => Tile::empty(),
                };
                map.set(col, row, tile);
            }
        }
        map
    }

    pub fn set(&mut self, col: usize, row: usize, tile: Tile) {
        if col < self.cols && row < self.rows {
            self.tiles[row * self.cols + col] = tile;
        }
    }

    pub fn get(&self, col: usize, row: usize) -> Option<&Tile> {
        if col < self.cols && row < self.rows {
            Some(&self.tiles[row * self.cols + col])
        } else {
            None
        }
    }

    /// Получить тайл по мировым координатам
    pub fn tile_at_world(&self, x: f32, y: f32) -> Option<(usize, usize, &Tile)> {
        let col = (x / self.tile_size) as i32;
        let row = (y / self.tile_size) as i32;
        if col < 0 || row < 0 { return None; }
        let (col, row) = (col as usize, row as usize);
        self.get(col, row).map(|t| (col, row, t))
    }

    /// AABB тайла в мировых координатах
    pub fn tile_world_rect(&self, col: usize, row: usize) -> (Vec2, Vec2) {
        let x = col as f32 * self.tile_size;
        let y = row as f32 * self.tile_size;
        (Vec2::new(x, y), Vec2::new(x + self.tile_size, y + self.tile_size))
    }

    /// Найти все тайлы пересекающиеся с AABB (pos = центр, size = размер)
    pub fn overlapping_tiles(&self, pos: Vec2, size: Vec2) -> Vec<(usize, usize, Tile)> {
        let half = size * 0.5;
        let min_col = ((pos.x - half.x) / self.tile_size).floor().max(0.0) as usize;
        let max_col = ((pos.x + half.x) / self.tile_size).ceil() as usize;
        let min_row = ((pos.y - half.y) / self.tile_size).floor().max(0.0) as usize;
        let max_row = ((pos.y + half.y) / self.tile_size).ceil() as usize;

        let mut result = Vec::new();
        for row in min_row..=max_row.min(self.rows.saturating_sub(1)) {
            for col in min_col..=max_col.min(self.cols.saturating_sub(1)) {
                if let Some(tile) = self.get(col, row) {
                    result.push((col, row, *tile));
                }
            }
        }
        result
    }

    /// Коллизия объекта с тайлмапом — возвращает поправку позиции и флаги
    pub fn resolve_body(
        &self,
        pos: &mut Vec2,
        vel: &mut Vec2,
        size: Vec2,
        restitution: f32,
    ) -> TilemapContact {
        let mut contact = TilemapContact::default();

        let tiles = self.overlapping_tiles(*pos, size);
        let half = size * 0.5;

        for (col, row, tile) in &tiles {
            if !tile.has_collision() { continue; }
            if tile.kind == TileKind::Platform && vel.y < 0.0 { continue; } // прыжок сквозь

            let (tmin, tmax) = self.tile_world_rect(*col, *row);
            let tc = (tmin + tmax) * 0.5; // центр тайла
            let ts = Vec2::new(self.tile_size, self.tile_size);

            let dx = pos.x - tc.x;
            let dy = pos.y - tc.y;
            let overlap_x = (half.x + ts.x * 0.5) - dx.abs();
            let overlap_y = (half.y + ts.y * 0.5) - dy.abs();

            if overlap_x <= 0.0 || overlap_y <= 0.0 { continue; }

            if overlap_x < overlap_y {
                // горизонтальная коллизия
                let sign = if dx > 0.0 { 1.0 } else { -1.0 };
                pos.x += overlap_x * sign;
                vel.x = -vel.x * restitution;
                if sign > 0.0 { contact.left = true; } else { contact.right = true; }
            } else {
                // вертикальная коллизия
                let sign = if dy > 0.0 { 1.0 } else { -1.0 };
                pos.y += overlap_y * sign;
                if dy > 0.0 {
                    // удар снизу (голова в потолок)
                    vel.y = vel.y.abs() * restitution;
                    contact.ceiling = true;
                } else {
                    // приземление
                    vel.y = -vel.y.abs() * restitution;
                    if vel.y.abs() < 20.0 { vel.y = 0.0; }
                    contact.ground = true;
                }
            }

            if tile.kind == TileKind::Spike {
                contact.spike = true;
            }
        }

        // Монеты — отдельно
        for (col, row, tile) in &tiles {
            if tile.kind == TileKind::Coin {
                contact.coins.push((*col, *row));
            }
        }

        contact
    }

    /// Нарисовать весь тайлмап с учётом камеры
    pub fn draw(&self, renderer: &mut Renderer, camera_offset: Vec2) {
        let ts = self.tile_size;
        let sw = renderer.width  as f32;
        let sh = renderer.height as f32;

        // Видимый диапазон тайлов
        let min_col = ((camera_offset.x) / ts).floor().max(0.0) as usize;
        let max_col = ((camera_offset.x + sw) / ts).ceil() as usize;
        let min_row = ((camera_offset.y) / ts).floor().max(0.0) as usize;
        let max_row = ((camera_offset.y + sh) / ts).ceil() as usize;

        for row in min_row..=max_row.min(self.rows.saturating_sub(1)) {
            for col in min_col..=max_col.min(self.cols.saturating_sub(1)) {
                let tile = &self.tiles[row * self.cols + col];
                if tile.kind == TileKind::Empty { continue; }

                let wx = col as f32 * ts - camera_offset.x;
                let wy = row as f32 * ts - camera_offset.y;
                let center = Vec2::new(wx + ts / 2.0, wy + ts / 2.0);
                let size   = Vec2::splat(ts - 1.0); // 1px зазор между тайлами

                match tile.kind {
                    TileKind::Coin => {
                        renderer.draw_circle_filled(center, ts * 0.3, tile.color);
                    }
                    TileKind::Spike => {
                        // Нарисуем треугольник-шип
                        let base_y = wy + ts;
                        let tip_y  = wy + ts * 0.1;
                        let mid_x  = wx + ts / 2.0;
                        renderer.draw_triangle(
                            Vec2::new(wx + 2.0, base_y),
                            Vec2::new(wx + ts - 2.0, base_y),
                            Vec2::new(mid_x, tip_y),
                            tile.color,
                        );
                    }
                    TileKind::Platform => {
                        // Платформа — тонкая полоса сверху
                        let top = Vec2::new(center.x, wy + 4.0);
                        renderer.draw_rect(top, Vec2::new(ts - 1.0, 8.0), tile.color);
                    }
                    _ => {
                        renderer.draw_rect(center, size, tile.color);
                        // Небольшой светлый край у Solid тайлов
                        if tile.kind == TileKind::Solid {
                            renderer.draw_rect_outline(center, size, Color::rgb(120, 120, 140));
                        }
                    }
                }
            }
        }
    }
}

// ─── Результат коллизии с тайлмапом ──────────────────────────────────────

#[derive(Default, Debug)]
pub struct TilemapContact {
    pub ground:  bool,
    pub ceiling: bool,
    pub left:    bool,
    pub right:   bool,
    pub spike:   bool,
    pub coins:   Vec<(usize, usize)>,
}


