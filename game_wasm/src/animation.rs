
pub struct Animation {
    pub current_frame: usize,
    pub total_frames: usize,
    pub frame_duration: f32,
    elapsed: f32,
}

impl Animation {
    pub fn new(total_frames: usize, frame_duration: f32) -> Self {
        Self {
            current_frame: 0,
            total_frames,
            frame_duration,
            elapsed: 0.0,
        }
    }

    pub fn update(&mut self, dt: f32) {
        if self.total_frames == 0 || self.frame_duration <= 0.0 {
            return;
        }

        self.elapsed += dt.max(0.0);

        while self.elapsed >= self.frame_duration {
            self.elapsed -= self.frame_duration;

            self.current_frame =
                (self.current_frame + 1) % self.total_frames;
        }
    }

    pub fn reset(&mut self) {
        self.current_frame = 0;
        self.elapsed = 0.0;
    }

    pub fn set(&mut self, total_frames: usize, frame_duration: f32) {
        if self.total_frames != total_frames
            || self.frame_duration != frame_duration
        {
            self.total_frames = total_frames;
            self.frame_duration = frame_duration;
            self.reset();
        }
    }
}
