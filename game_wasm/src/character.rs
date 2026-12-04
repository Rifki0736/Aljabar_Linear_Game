use crate::animation::Animation;
use crate::linalg::Vec2;
use crate::sprite::SpriteSheet;

const HITBOX_WIDTH: f32 = 16.0;
const HITBOX_HEIGHT: f32 = 16.0;

/// Konfigurasi satu animasi (idle atau run).
#[derive(Clone, Copy)]
pub struct AnimConfig {
    pub frame_width: usize,
    pub frame_height: usize,
    /// Titik tengah horizontal karakter pada frame yang menghadap kanan.
    pub center_x: f32,
    /// Posisi kaki (tepi bawah karakter) pada frame.
    pub feet_y: f32,
    pub frames: usize,
    pub duration: f32,
}

/// Konfigurasi lengkap satu karakter.
#[derive(Clone, Copy)]
pub struct CharacterConfig {
    pub idle: AnimConfig,
    pub run: AnimConfig,
    pub scale: f32,
    pub sprite_faces_right: bool,
}

impl CharacterConfig {
    /// Sprite lama (manusia): idle 64x80 (4 frame), run 80x80 (8 frame).
    pub const HUMAN: Self = Self {
        idle: AnimConfig {
            frame_width: 64,
            frame_height: 80,
            center_x: 38.5,
            feet_y: 70.0,
            frames: 4,
            duration: 0.1,
        },
        run: AnimConfig {
            frame_width: 80,
            frame_height: 80,
            center_x: 44.5,
            feet_y: 67.0,
            frames: 8,
            duration: 0.08,
        },
        scale: 0.3,
        sprite_faces_right: true,
    };

    /// Sprite baru (babi hutan): idle 48x32 (4 frame), run 48x32 (6 frame).
    pub const BOAR: Self = Self {
        idle: AnimConfig {
            frame_width: 48,
            frame_height: 32,
            center_x: 21.5,
            feet_y: 32.0,
            frames: 4,
            duration: 0.15,
        },
        run: AnimConfig {
            frame_width: 48,
            frame_height: 32,
            center_x: 23.5,
            feet_y: 32.0,
            frames: 6,
            duration: 0.1,
        },
        scale: 0.5,
        sprite_faces_right: false,
    };
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Idle,
    Run,
}

pub struct Character {
    idle_sprite: SpriteSheet,
    run_sprite: SpriteSheet,
    config: CharacterConfig,
    animation: Animation,
    state: State,
    facing_left: bool,
}

impl Character {
    pub fn new(
        idle_png: &[u8],
        run_png: &[u8],
        config: CharacterConfig,
    ) -> Result<Self, String> {
        Ok(Self {
            idle_sprite: SpriteSheet::from_png(idle_png)?,
            run_sprite: SpriteSheet::from_png(run_png)?,
            animation: Animation::new(
                config.idle.frames,
                config.idle.duration,
            ),
            config,
            state: State::Idle,
            facing_left: false, // PNG asli menghadap kanan
        })
    }

    /// `moving`: sedang bergerak (animasi run).
    /// `face_x`: <0 menghadap kiri, >0 kanan, 0 = tidak berubah.
    pub fn update(&mut self, dt: f32, moving: bool, face_x: f32) {
        if face_x < 0.0 {
            self.facing_left = true;
        } else if face_x > 0.0 {
            self.facing_left = false;
        }

        self.state = if moving { State::Run } else { State::Idle };

        let anim = match self.state {
            State::Idle => self.config.idle,
            State::Run => self.config.run,
        };

        self.animation.set(anim.frames, anim.duration);
        self.animation.update(dt);
    }

    /// `pos` = pojok kiri-atas hitbox 16x16 karakter.
    pub fn draw(
        &self,
        framebuffer: &mut [u8],
        canvas_width: usize,
        canvas_height: usize,
        pos: Vec2,
    ) {
        let (sprite, anim) = match self.state {
            State::Idle => (&self.idle_sprite, self.config.idle),
            State::Run => (&self.run_sprite, self.config.run),
        };

        // Mirror hanya jika arah yang diinginkan berbeda dari arah asli PNG.
        let flip_x = self.facing_left == self.config.sprite_faces_right;

        // Saat di-mirror, titik tengah pindah ke sisi lain frame.
        let center_x = if flip_x {
            anim.frame_width as f32 - anim.center_x
        } else {
            anim.center_x
        };

        let scale = self.config.scale;
        let hitbox_center_x = pos.x + HITBOX_WIDTH / 2.0;
        let hitbox_bottom = pos.y + HITBOX_HEIGHT;

        let draw_x = (hitbox_center_x - center_x * scale).round() as i32;
        let draw_y = (hitbox_bottom - anim.feet_y * scale).round() as i32;

        sprite.draw_frame(
            framebuffer,
            canvas_width,
            canvas_height,
            self.animation.current_frame,
            anim.frame_width,
            anim.frame_height,
            draw_x,
            draw_y,
            scale,
            flip_x,
        );
    }
}