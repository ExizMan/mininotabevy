use crate::math::math::Vec2;
use crate::math::color::Color;
use crate::render::renderer::Renderer;


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileKind {
    Empty,
    Solid,
    Platform,
    Spike,
    Coin,
    Ladder,
}

#[derive(Clone, Copy, Debug)]
pub struct Tile {
    pub kind:  TileKind,
    pub color: Color,
}

impl Tile {
    pub fn empty()         -> Self { Self { kind: TileKind::Empty,    color: Color::BLACK } }
    pub fn solid(c: Color) -> Self { Self { kind: TileKind::Solid,    color: c } }
    pub fn platform()      -> Self { Self { kind: TileKind::Platform, color: Color::rgb(120, 80, 40) } }
    pub fn spike()         -> Self { Self { kind: TileKind::Spike,    color: Color::RED } }
    pub fn coin()          -> Self { Self { kind: TileKind::Coin,     color: Color::YELLOW } }

    pub fn is_solid(&self) -> bool {
        matches!(self.kind, TileKind::Solid | TileKind::Platform)
    }

    pub fn has_collision(&self) -> bool {
        matches!(self.kind, TileKind::Solid | TileKind::Platform | TileKind::Spike)
    }
}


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

    pub fn from_str(data: &[&str], tile_size: f32) -> Self {
        let rows = data.len();
        let cols = data.iter().map(|r| r.len()).max().unwrap_or(0);
        let mut map = Self::new(cols, rows, tile_size);
        for (row, line) in data.iter().enumerate() {
            for (col, ch) in line.chars().enumerate() {
                let tile = match ch {
                    '#' => Tile::solid(Color::rgb(80, 80, 100)),
                    'G' => Tile::solid(Color::rgb(60, 140, 60)),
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

    pub fn tile_at_world(&self, x: f32, y: f32) -> Option<(usize, usize, &Tile)> {
        let col = (x / self.tile_size) as i32;
        let row = (y / self.tile_size) as i32;
        if col < 0 || row < 0 { return None; }
        let (col, row) = (col as usize, row as usize);
        self.get(col, row).map(|t| (col, row, t))
    }

    pub fn tile_world_rect(&self, col: usize, row: usize) -> (Vec2, Vec2) {
        let x = col as f32 * self.tile_size;
        let y = row as f32 * self.tile_size;
        (Vec2::new(x, y), Vec2::new(x + self.tile_size, y + self.tile_size))
    }

    pub fn overlapping_tiles(&self, pos: Vec2, size: Vec2) -> Vec<(usize, usize, Tile)> {
        let half = size * 0.5;
        let ts   = self.tile_size;

        let min_col = (((pos.x - half.x) / ts).floor() as i32).max(0) as usize;
        let min_row = (((pos.y - half.y) / ts).floor() as i32).max(0) as usize;
        let max_col = (((pos.x + half.x) / ts).ceil()  as i32).max(0) as usize;
        let max_row = (((pos.y + half.y) / ts).ceil()  as i32).max(0) as usize;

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

    pub fn resolve_body(
        &self,
        pos: &mut Vec2,
        vel: &mut Vec2,
        size: Vec2,
        restitution: f32,
    ) -> TilemapContact {
        let mut contact = TilemapContact::default();
        let half = size * 0.5;

        
        let world_w = self.cols as f32 * self.tile_size;
        let world_h = self.rows as f32 * self.tile_size;

        if pos.x - half.x < 0.0 {
            pos.x = half.x;
            vel.x = vel.x.abs() * restitution;
            contact.left = true;
        }
        if pos.x + half.x > world_w {
            pos.x = world_w - half.x;
            vel.x = -vel.x.abs() * restitution;
            contact.right = true;
        }
        if pos.y - half.y < 0.0 {
            pos.y = half.y;
            vel.y = vel.y.abs() * restitution;
            contact.ceiling = true;
        }
        if pos.y + half.y > world_h {
            pos.y = world_h - half.y;
            vel.y = 0.0;
            contact.ground = true;
        }

        let tiles = self.overlapping_tiles(*pos, size);

        let mut sorted = tiles.clone();
        sorted.sort_by_key(|(_, _, t)| if t.kind == TileKind::Platform { 1 } else { 0 });

        for (col, row, tile) in &sorted {
            if !tile.has_collision() { continue; }


            if tile.kind == TileKind::Platform {
                if vel.y < 0.0 { continue; } 
                let tile_top = *row as f32 * self.tile_size;
                if pos.y + half.y > tile_top + self.tile_size * 0.6 { continue; }
            }

            let tile_cx = *col as f32 * self.tile_size + self.tile_size * 0.5;
            let tile_cy = *row as f32 * self.tile_size + self.tile_size * 0.5;

            let dx = pos.x - tile_cx;
            let dy = pos.y - tile_cy;
            let overlap_x = (half.x + self.tile_size * 0.5) - dx.abs();
            let overlap_y = (half.y + self.tile_size * 0.5) - dy.abs();

            if overlap_x <= 0.0 || overlap_y <= 0.0 { continue; }
            
            let vertical_bias = if vel.y.abs() > vel.x.abs() { 1.5 } else { 1.0 };
            let prefer_vertical = overlap_y * vertical_bias < overlap_x;

            if !prefer_vertical && tile.kind != TileKind::Platform {
                let sign = if dx > 0.0 { 1.0 } else { -1.0 };
                pos.x += overlap_x * sign;
                vel.x = -vel.x * restitution;
                if sign > 0.0 { contact.left = true; } else { contact.right = true; }
            } else {
                let sign = if dy > 0.0 { 1.0 } else { -1.0 };
                pos.y += overlap_y * sign;

                if dy > 0.0 {
                    if tile.kind != TileKind::Platform {
                        vel.y = vel.y.abs() * restitution;
                        contact.ceiling = true;
                    }
                } else {
                    // Приземление
                    vel.y = -vel.y.abs() * restitution;
                    if vel.y.abs() < 20.0 { vel.y = 0.0; }
                    contact.ground = true;
                }
            }

            if tile.kind == TileKind::Spike {
                contact.spike = true;
            }
        }

        for (col, row, tile) in &tiles {
            if tile.kind == TileKind::Coin {
                contact.coins.push((*col, *row));
            }
        }

        contact
    }

    pub fn draw(&self, renderer: &mut Renderer, camera_offset: Vec2) {
        let ts = self.tile_size;
        let sw = renderer.width  as f32;
        let sh = renderer.height as f32;

        let min_col = ((camera_offset.x) / ts).floor().max(0.0) as usize;
        let max_col = ((camera_offset.x + sw) / ts).ceil() as usize;
        let min_row = ((camera_offset.y) / ts).floor().max(0.0) as usize;
        let max_row = ((camera_offset.y + sh) / ts).ceil() as usize;

        for row in min_row..=max_row.min(self.rows.saturating_sub(1)) {
            for col in min_col..=max_col.min(self.cols.saturating_sub(1)) {
                let tile = &self.tiles[row * self.cols + col];
                if tile.kind == TileKind::Empty { continue; }

                let wx = col as f32 * ts;
                let wy = row as f32 * ts;
                let center = Vec2::new(wx + ts / 2.0, wy + ts / 2.0);
                let size   = Vec2::splat(ts - 1.0);

                match tile.kind {
                    TileKind::Coin => {
                        renderer.draw_circle_filled(center, ts * 0.3, tile.color);
                    }
                    TileKind::Spike => {
                        let base_y = wy + ts;
                        let tip_y  = wy + ts * 0.1;
                        let mid_x  = wx + ts / 2.0;
                        renderer.draw_line(Vec2::new(wx + 2.0, base_y),      Vec2::new(wx + ts - 2.0, base_y), 2.0, tile.color);
                        renderer.draw_line(Vec2::new(wx + ts - 2.0, base_y), Vec2::new(mid_x, tip_y),          2.0, tile.color);
                        renderer.draw_line(Vec2::new(mid_x, tip_y),          Vec2::new(wx + 2.0, base_y),      2.0, tile.color);
                    }
                    TileKind::Platform => {
                        renderer.draw_rect(
                            Vec2::new(center.x, wy + 4.0),
                            Vec2::new(ts - 1.0, 8.0),
                            tile.color,
                        );
                    }
                    _ => {
                        renderer.draw_rect(center, size, tile.color);
                        if tile.kind == TileKind::Solid {
                            renderer.draw_rect_outline(center, size, Color::rgb(120, 120, 140), 1.0);
                        }
                    }
                }
            }
        }
    }
}


#[derive(Default, Debug)]
pub struct TilemapContact {
    pub ground:  bool,
    pub ceiling: bool,
    pub left:    bool,
    pub right:   bool,
    pub spike:   bool,
    pub coins:   Vec<(usize, usize)>,
}