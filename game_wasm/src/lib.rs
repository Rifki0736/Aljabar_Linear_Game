mod linalg;
mod sprite;
mod animation;

use linalg::{trainer_can_see, Vec2};
use sprite::SpriteSheet;
use animation::Animation;

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;

// Idle
const PLAYER_IDLE_FRAME_WIDTH: usize = 64;
const PLAYER_IDLE_FRAME_HEIGHT: usize = 80;
const PLAYER_IDLE_CENTER_X: f32 = 38.5;
const PLAYER_IDLE_FEET_Y: f32 = 70.0;

// Run
const PLAYER_RUN_FRAME_WIDTH: usize = 80;
const PLAYER_RUN_FRAME_HEIGHT: usize = 80;
const PLAYER_RUN_CENTER_X: f32 = 44.5;
const PLAYER_RUN_FEET_Y: f32 = 67.0;


const PLAYER_SCALE: f32 = 0.3;

const PLAYER_IDLE_FRAMES: usize = 4;
const PLAYER_IDLE_DURATION: f32 = 0.1;
const PLAYER_RUN_FRAMES: usize = 8;
const PLAYER_RUN_DURATION: f32 = 0.08;

const PLAYER_IDLE_PNG: &[u8] =
    include_bytes!("../../assets/characters/players/idle.png");

const PLAYER_RUN_PNG: &[u8] =
    include_bytes!("../../assets/characters/players/run.png");

// 0 = Rumput, 1 = Dinding, 2 = Lantai Es
const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 1, 1, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

#[allow(dead_code)]

#[derive(Clone, Copy, PartialEq)]
enum PlayerState {
    Idle,
    Run,
}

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

     // Properti sprite dan animasi
    player_idle_sprite: SpriteSheet,
    player_run_sprite: SpriteSheet,
    player_animation: Animation,
    player_state: PlayerState,
    facing_left: bool,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32) -> Self {
        
        let player_idle_sprite = SpriteSheet::from_png(PLAYER_IDLE_PNG)
            .expect("Gagal memuat player idle sprite");

        let player_run_sprite = SpriteSheet::from_png(PLAYER_RUN_PNG)
            .expect("Gagal memuat player run sprite");

        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            trainer_pos: Vec2::new(176.0, 96.0),
            trainer_dir: Vec2::new(-1.0, 0.0),
            spotted: false,
            input_mask: 0,
            player_idle_sprite,
            player_run_sprite,
            player_animation: Animation::new(
                PLAYER_IDLE_FRAMES,
                PLAYER_IDLE_DURATION,
            ),
            player_state: PlayerState::Idle,
            facing_left: false, // PNG asli menghadap kanan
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

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn update(&mut self, dt: f32) {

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

        if input.x < 0.0 {
            self.facing_left = true;
        } else if input.x > 0.0 {
            self.facing_left = false;
        }

        // State animasi
        let new_state = if input.norm() > 0.0 {
            PlayerState::Run
        } else {
            PlayerState::Idle
        };

        if new_state != self.player_state {
            self.player_state = new_state;
        }

        match self.player_state {
            PlayerState::Idle => self
                .player_animation
                .set(PLAYER_IDLE_FRAMES, PLAYER_IDLE_DURATION),
            PlayerState::Run => self
                .player_animation
                .set(PLAYER_RUN_FRAMES, PLAYER_RUN_DURATION),
        }

        self.player_animation.update(dt);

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
            self.player_vel = input.normalize().scale(1.5);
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

        self.spotted = trainer_can_see(
            self.trainer_pos,
            self.trainer_dir,
            self.player_pos,
            72.0,
            60.0,
        );

        self.render();
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx = (px.floor() as i32).div_euclid(16).clamp(0, 14) as usize;
        let ty = (py.floor() as i32).div_euclid(16).clamp(0, 9) as usize;
        MAP[ty][tx]
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        self.tile_at(px, py) == 1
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

    fn render(&mut self) {
        for ty in 0..10 {
            for tx in 0..15 {
                let c = match MAP[ty][tx] {
                    1 => [45, 90, 55, 255],
                    2 => [165, 225, 250, 255],
                    _ => [130, 200, 100, 255],
                };
                self.draw_rect(tx as i32 * 16, ty as i32 * 16, 16, 16, c);
            }
        }
        let (tx, ty) = (self.trainer_pos.x as i32, self.trainer_pos.y as i32);
        self.draw_rect(tx + 2, ty + 2, 12, 12, [40, 80, 220, 255]);
        // Indikator arah hadap Trainer
        let face_x = tx + 7 + (self.trainer_dir.x * 4.0) as i32;
        let face_y = ty + 7 + (self.trainer_dir.y * 4.0) as i32;
        self.draw_rect(face_x, face_y, 2, 2, [255, 235, 120, 255]);

        if self.spotted {
            self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
            self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
        }
        self.draw_player_sprite();
    }

    fn draw_player_sprite(&mut self) {
        // Hitbox tetap 16x16.
        const HITBOX_WIDTH: f32 = 16.0;
        const HITBOX_HEIGHT: f32 = 16.0;

        // Ambil konfigurasi sesuai state.
        let (sprite, frame_w, frame_h, center_x, feet_y) = match self.player_state {
            PlayerState::Idle => (
                &self.player_idle_sprite,
                PLAYER_IDLE_FRAME_WIDTH,
                PLAYER_IDLE_FRAME_HEIGHT,
                PLAYER_IDLE_CENTER_X,
                PLAYER_IDLE_FEET_Y,
            ),
            PlayerState::Run => (
                &self.player_run_sprite,
                PLAYER_RUN_FRAME_WIDTH,
                PLAYER_RUN_FRAME_HEIGHT,
                PLAYER_RUN_CENTER_X,
                PLAYER_RUN_FEET_Y,
            ),
        };

        let center_x = if self.facing_left {
            frame_w as f32 - center_x
        } else {
            center_x
        };

        // Pusat horizontal hitbox.
        let hitbox_center_x =
            self.player_pos.x + HITBOX_WIDTH / 2.0;

        // Bagian bawah hitbox.
        let hitbox_bottom =
            self.player_pos.y + HITBOX_HEIGHT;

        // Sesuaikan gambar dengan titik tengah dan kaki.
        let draw_x = (
            hitbox_center_x - center_x * PLAYER_SCALE
        ).round() as i32;

        let draw_y = (
            hitbox_bottom - feet_y * PLAYER_SCALE
        ).round() as i32;

        let sprite = match self.player_state {
            PlayerState::Idle => &self.player_idle_sprite,
            PlayerState::Run => &self.player_run_sprite,
        };
        
        sprite.draw_frame(
            &mut self.buffer,
            WIDTH,
            HEIGHT,
            self.player_animation.current_frame,
            frame_w,
            frame_h,
            draw_x,
            draw_y,
            PLAYER_SCALE,
            self.facing_left,
        );
    }
}
