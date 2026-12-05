mod linalg;
mod sprite;
mod animation;
mod character;

use character::{Character, CharacterConfig};
use linalg::{trainer_can_see, Vec2};
use sprite::SpriteSheet;

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;

const TILE_SIZE: usize = 16;

const TILE_STONE_PNG: &[u8] =
    include_bytes!("../../assets/map/stone.png");
const TILE_WALL_PNG: &[u8] =
    include_bytes!("../../assets/map/wall.png");
const TILE_ICE_PNG: &[u8] =
    include_bytes!("../../assets/map/ice.png");
const TILE_CHEST_PNG: &[u8] =
    include_bytes!("../../assets/map/chest.png");

const PLAYER_IDLE_PNG: &[u8] =
    include_bytes!("../../assets/characters/player/idle.png");
const PLAYER_RUN_PNG: &[u8] =
    include_bytes!("../../assets/characters/player/run.png");

const TRAINER_IDLE_PNG: &[u8] =
    include_bytes!("../../assets/characters/trainer/idle.png");
const TRAINER_RUN_PNG: &[u8] =
    include_bytes!("../../assets/characters/trainer/run.png");


// Kecepatan patroli trainer (satuan per update, sama seperti kecepatan player).
const TRAINER_SPEED: f32 = 0.1;

const TRAINER_VIEW_RANGE: f32 = 72.0;
const TRAINER_VIEW_FOV: f32 = 60.0; // derajat

// Warna area pandang (RGBA). Alpha kecil = lebih transparan.
const VISION_COLOR: [u8; 4] = [255, 230, 80, 50];
const VISION_COLOR_SPOTTED: [u8; 4] = [255, 60, 60, 80];

// 0 = Rumput, 1 = Dinding, 2 = Lantai Es, 3 = Pintu
const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 1, 1, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 1, 0, 1],
    [1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1],
    [1, 0, 0, 1, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

#[allow(dead_code)]

#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,
    trainer_pos: Vec2,
    trainer_dir: Vec2,
    spotted: bool,
    input_mask: u8,

    player: Character,
    trainer: Character,

    tile_sprites: Vec<SpriteSheet>,

    trainer_p1: Vec2,
    trainer_p2: Vec2,
    trainer_heading_p2: bool, // true = sedang menuju p2, false = menuju p1

    won: bool,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32) -> Self {
        
        let player = Character::new(
            PLAYER_IDLE_PNG,
            PLAYER_RUN_PNG,
            CharacterConfig::BOAR,
        )
        .expect("Gagal memuat sprite player");

        let trainer = Character::new(
            TRAINER_IDLE_PNG,
            TRAINER_RUN_PNG,
            CharacterConfig::HUMAN,
        )
        .expect("Gagal memuat sprite trainer");

        // Urutan harus sama dengan ID tile di MAP: 0, 1, 2, 3.
        let tile_sprites = vec![
            SpriteSheet::from_png(TILE_STONE_PNG)
                .expect("Gagal memuat tile stone"),
            SpriteSheet::from_png(TILE_WALL_PNG)
                .expect("Gagal memuat tile wall"),
            SpriteSheet::from_png(TILE_ICE_PNG)
                .expect("Gagal memuat tile ice"),
            SpriteSheet::from_png(TILE_CHEST_PNG)
                .expect("Gagal memuat tile chest"),
        ];

        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            trainer_pos: Vec2::new(176.0, 96.0),
            trainer_dir: Vec2::new(-1.0, 0.0),
            trainer_p1: Vec2::new(176.0, 96.0),
            trainer_p2: Vec2::new(80.0, 96.0),
            trainer_heading_p2: true,
            spotted: false,
            won: false,
            input_mask: 0,
            tile_sprites,
            player,
            trainer,
        };
        engine.render();
        engine
    }

    pub fn set_input(&mut self, mask: u8) {
        self.input_mask = mask;
    }

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    pub fn is_spotted(&self) -> bool {
        self.spotted
    }

    pub fn is_won(&self) -> bool {
        self.won
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn update(&mut self, dt: f32) {

        if self.won {
            self.player.update(dt, false, 0.0);
            self.trainer.update(dt, false, self.trainer_dir.x);
            self.render();
            return;
        }

        let mut input = Vec2::new(0.0, 0.0);

        if self.input_mask & BTN_UP != 0 {
            input.y -= 1.0;
        }

        if self.input_mask & BTN_DOWN != 0 {
            input.y += 1.0;
        }

        if self.input_mask & BTN_LEFT != 0 {
            input.x -= 1.0;
        }

        if self.input_mask & BTN_RIGHT != 0 {
            input.x += 1.0;
        }

        self.player.update(dt, input.norm() > 0.0, input.x);
        
        let trainer_moving = self.update_trainer();
        self.trainer.update(dt, trainer_moving, self.trainer_dir.x);

        let tile = self.tile_at(
            self.player_pos.x + 8.0,
            self.player_pos.y + 8.0
        );

        if tile == 2 {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);

                self.player_vel = self.player_vel.add(
                    target.sub(self.player_vel).scale(0.1)
                );
            }
        } else {
            self.player_vel = input.normalize().scale(0.8);
        }

        let mut next = self.player_pos.add(self.player_vel);

        if self.hits_wall(next.x, self.player_pos.y) {
            self.player_vel = self.player_vel.slide_along_wall(
                Vec2::new(1.0, 0.0)
            );

            next.x = self.player_pos.x;
        }

        if self.hits_wall(next.x, next.y) {
            self.player_vel = self.player_vel.slide_along_wall(
                Vec2::new(0.0, 1.0)
            );

            next.y = self.player_pos.y;
        }

        self.player_pos = next;

        if self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0) == 3 {
            self.won = true;
            self.player_vel = Vec2::new(0.0, 0.0);
        }

        let trainer_center = self.trainer_pos.add(Vec2::new(8.0, 8.0));
        let player_center = self.player_pos.add(Vec2::new(8.0, 8.0));

        self.spotted = trainer_can_see(
            self.trainer_pos,
            self.trainer_dir,
            self.player_pos,
            TRAINER_VIEW_RANGE,
            TRAINER_VIEW_FOV,
        ) && self.has_line_of_sight(trainer_center, player_center);

        if self.won {
            self.spotted = false;
        }

        self.render();
    }

    /// Menggerakkan trainer bolak-balik antara p1 dan p2.
    /// Mengembalikan true jika trainer sedang bergerak.
    fn update_trainer(&mut self) -> bool {
        let target = if self.trainer_heading_p2 {
            self.trainer_p2
        } else {
            self.trainer_p1
        };

        let to_target = target.sub(self.trainer_pos);
        let distance = to_target.norm();

        // p1 dan p2 sama: tidak ada yang digerakkan.
        if distance < 1e-6 && self.trainer_p1 == self.trainer_p2 {
            return false;
        }

        if distance <= TRAINER_SPEED {
            // Sampai di titik tujuan: pas-kan posisi, lalu balik arah.
            self.trainer_pos = target;
            self.trainer_heading_p2 = !self.trainer_heading_p2;

            let next_target = if self.trainer_heading_p2 {
                self.trainer_p2
            } else {
                self.trainer_p1
            };

            // Arah pandang langsung mengarah ke tujuan berikutnya.
            let next_dir = next_target.sub(self.trainer_pos).normalize();
            if next_dir.norm() > 0.0 {
                self.trainer_dir = next_dir;
            }
        } else {
            // Vektor satuan arah gerak = arah pandang.
            let direction = to_target.normalize();
            self.trainer_dir = direction;
            self.trainer_pos = self.trainer_pos.add(direction.scale(TRAINER_SPEED));
        }

        true
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx = (px.floor() as i32).div_euclid(16).clamp(0, 14) as usize;
        let ty = (py.floor() as i32).div_euclid(16).clamp(0, 9) as usize;
        MAP[ty][tx]
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        self.tile_at(px, py) == 1
    }

    fn has_line_of_sight(&self, from: Vec2, to: Vec2) -> bool {
        let t = TILE_SIZE as f32;

        let dx = to.x - from.x;
        let dy = to.y - from.y;

        let mut tx = (from.x / t).floor() as i32;
        let mut ty = (from.y / t).floor() as i32;
        let end_tx = (to.x / t).floor() as i32;
        let end_ty = (to.y / t).floor() as i32;

        let step_x = if dx > 0.0 { 1 } else { -1 };
        let step_y = if dy > 0.0 { 1 } else { -1 };

        // Jarak (dalam parameter garis 0..1) untuk melewati satu tile,
        // dan sampai batas tile berikutnya.
        let (mut t_max_x, t_delta_x) = if dx.abs() < 1e-6 {
            (f32::INFINITY, f32::INFINITY)
        } else {
            let next_edge = if dx > 0.0 { (tx + 1) as f32 * t } else { tx as f32 * t };
            ((next_edge - from.x) / dx, t / dx.abs())
        };

        let (mut t_max_y, t_delta_y) = if dy.abs() < 1e-6 {
            (f32::INFINITY, f32::INFINITY)
        } else {
            let next_edge = if dy > 0.0 { (ty + 1) as f32 * t } else { ty as f32 * t };
            ((next_edge - from.y) / dy, t / dy.abs())
        };

        // Batas iterasi sebagai pengaman.
        for _ in 0..64 {
            if tx == end_tx && ty == end_ty {
                break;
            }

            if t_max_x < t_max_y {
                tx += step_x;
                t_max_x += t_delta_x;
            } else {
                ty += step_y;
                t_max_y += t_delta_y;
            }

            if self.tile_id(tx, ty) == 1 {
                return false;
            }
        }

        true
    }

    /// ID tile berdasarkan koordinat tile. Di luar peta dianggap dinding.
    fn tile_id(&self, tx: i32, ty: i32) -> u8 {
        if tx < 0 || ty < 0 || tx >= 15 || ty >= 10 {
            return 1;
        }
        MAP[ty as usize][tx as usize]
    }

    fn hits_wall(&self, x: f32, y: f32) -> bool {
        let min_x = x + 2.0;
        let max_x = x + 13.9;
        let min_y = y + 2.0;
        let max_y = y + 13.9;
        self.is_solid(min_x, min_y)
            || self.is_solid(max_x, min_y)
            || self.is_solid(min_x, max_y)
            || self.is_solid(max_x, max_y)
    }

    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                let (px, py) = (x + dx, y + dy);
                if px >= 0 && px < WIDTH as i32 && py >= 0 && py < HEIGHT as i32 {
                    let idx = ((py as usize) * WIDTH + (px as usize)) * 4;
                    self.buffer[idx..idx + 4].copy_from_slice(&rgba);
                }
            }
        }
    }

    fn draw_vision_cone(&mut self) {
        let color = if self.spotted {
            VISION_COLOR_SPOTTED
        } else {
            VISION_COLOR
        };

        let alpha = color[3] as u32;
        let inverse_alpha = 255 - alpha;

        // Pusat trainer (pos adalah pojok kiri-atas hitbox 16x16).
        let center_x = self.trainer_pos.x + 8.0;
        let center_y = self.trainer_pos.y + 8.0;

        // Hanya periksa kotak di sekitar jangkauan, dan batasi ke canvas.
        let min_x = ((center_x - TRAINER_VIEW_RANGE).floor() as i32).max(0);
        let max_x = ((center_x + TRAINER_VIEW_RANGE).ceil() as i32)
            .min(WIDTH as i32 - 1);
        let min_y = ((center_y - TRAINER_VIEW_RANGE).floor() as i32).max(0);
        let max_y = ((center_y + TRAINER_VIEW_RANGE).ceil() as i32)
            .min(HEIGHT as i32 - 1);

        for py in min_y..=max_y {
            for px in min_x..=max_x {
                // Piksel dianggap sebagai pusat player. Dikurangi 8 agar
                // setara dengan player_pos (pojok kiri-atas) pada logika game.
                let test_pos = Vec2::new(px as f32 - 8.0, py as f32 - 8.0);

                if !trainer_can_see(
                    self.trainer_pos,
                    self.trainer_dir,
                    test_pos,
                    TRAINER_VIEW_RANGE,
                    TRAINER_VIEW_FOV,
                ) {
                    continue;
                }

                // Terhalang dinding: jangan diwarnai.
                let center = self.trainer_pos.add(Vec2::new(8.0, 8.0));
                if !self.has_line_of_sight(center, Vec2::new(px as f32, py as f32)) {
                    continue;
                }

                let idx = (py as usize * WIDTH + px as usize) * 4;

                for channel in 0..3 {
                    let src = color[channel] as u32;
                    let dst = self.buffer[idx + channel] as u32;
                    self.buffer[idx + channel] =
                        ((src * alpha + dst * inverse_alpha) / 255) as u8;
                }
            }
        }
    }

    fn render(&mut self) {
        for ty in 0..10 {
            for tx in 0..15 {
                let id = MAP[ty][tx] as usize;

                // Kalau ID tidak punya gambar, pakai rumput (0).
                let tile = self
                    .tile_sprites
                    .get(id)
                    .unwrap_or(&self.tile_sprites[0]);

                tile.draw_frame(
                    &mut self.buffer,
                    WIDTH,
                    HEIGHT,
                    0,           // frame_index: tile hanya 1 frame
                    TILE_SIZE,   // frame_width
                    TILE_SIZE,   // frame_height
                    (tx * TILE_SIZE) as i32,
                    (ty * TILE_SIZE) as i32,
                    1.0,         // scale
                    false,       // flip_x
                );
            }
        }

        // Trainer
        self.draw_vision_cone();
        self.trainer.draw(
            &mut self.buffer,
            WIDTH,
            HEIGHT,
            self.trainer_pos,
        );

        // Tanda seru saat player terlihat
        if self.spotted {
            let (tx, ty) = (self.trainer_pos.x as i32, self.trainer_pos.y as i32);
            self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
            self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
        }

        // Player digambar terakhir
        self.player.draw(
            &mut self.buffer,
            WIDTH,
            HEIGHT,
            self.player_pos,
        );
    }

}
