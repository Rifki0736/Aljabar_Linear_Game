use std::io::Cursor;

pub struct SpriteSheet {
    pub width: u32,
    pub height: u32,
    pixels: Vec<u8>,
}

impl SpriteSheet {
    /// Membaca PNG dan mengubahnya menjadi RGBA.
    pub fn from_png(bytes: &[u8]) -> Result<Self, String> {
        let mut decoder = png::Decoder::new(Cursor::new(bytes));

        decoder.set_transformations(
        png::Transformations::EXPAND
            | png::Transformations::STRIP_16,
        );

        let mut reader = decoder
            .read_info()
            .map_err(|e| format!("Gagal membaca PNG: {e}"))?;

        let mut buffer = vec![0; reader.output_buffer_size()];

        let info = reader
            .next_frame(&mut buffer)
            .map_err(|e| format!("Gagal decode PNG: {e}"))?;

        let width = info.width;
        let height = info.height;
        let source = &buffer[..info.buffer_size()];

        let mut pixels = Vec::with_capacity(
            (width * height * 4) as usize
        );

        match info.color_type {
            png::ColorType::Rgba => {
                pixels.extend_from_slice(source);
            }

            png::ColorType::Rgb => {
                for pixel in source.chunks_exact(3) {
                    pixels.extend_from_slice(&[
                        pixel[0],
                        pixel[1],
                        pixel[2],
                        255,
                    ]);
                }
            }

            png::ColorType::Grayscale => {
                for &gray in source {
                    pixels.extend_from_slice(&[
                        gray, gray, gray, 255,
                    ]);
                }
            }

            png::ColorType::GrayscaleAlpha => {
                for pixel in source.chunks_exact(2) {
                    pixels.extend_from_slice(&[
                        pixel[0],
                        pixel[0],
                        pixel[0],
                        pixel[1],
                    ]);
                }
            }

            png::ColorType::Indexed => {
                return Err(
                    "PNG indexed belum berhasil diekspansi.".to_string()
                );
            }
        }

        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    /// Menggambar satu frame sprite ke framebuffer.
    pub fn draw_frame(
        &self,
        framebuffer: &mut [u8],
        canvas_width: usize,
        canvas_height: usize,
        frame_index: usize,
        frame_width: usize,
        frame_height: usize,
        dest_x: i32,
        dest_y: i32,
        scale: f32,
        flip_x: bool,
    ) {
        if scale <= 0.0 || frame_width == 0 || frame_height == 0 {
            return;
        }

        let source_x = frame_index * frame_width;

        // Pastikan frame tidak keluar dari sprite sheet.
        if source_x + frame_width > self.width as usize
            || frame_height > self.height as usize
        {
            return;
        }

        let output_width = (frame_width as f32 * scale).round() as usize;
        let output_height = (frame_height as f32 * scale).round() as usize;

        for dy in 0..output_height {
            for dx in 0..output_width {
                let px = dest_x + dx as i32;
                let py = dest_y + dy as i32;

                if px < 0
                    || py < 0
                    || px >= canvas_width as i32
                    || py >= canvas_height as i32
                {
                    continue;
                }

                // Nearest-neighbor sampling.
                let mut sx = ((dx as f32 / scale).floor() as usize)
                    .min(frame_width - 1);

                if flip_x {
                    sx = frame_width - 1 - sx;
                }

                let sy = ((dy as f32 / scale).floor() as usize)
                    .min(frame_height - 1);

                let source_index = (
                    sy * self.width as usize
                    + source_x
                    + sx
                ) * 4;

                let dest_index = (
                    py as usize * canvas_width
                    + px as usize
                ) * 4;

                let alpha = self.pixels[source_index + 3] as u32;

                if alpha == 0 {
                    continue;
                }

                // Alpha blending agar background transparan.
                let inverse_alpha = 255 - alpha;

                for channel in 0..3 {
                    let src = self.pixels[source_index + channel] as u32;
                    let dst = framebuffer[dest_index + channel] as u32;

                    framebuffer[dest_index + channel] = (
                        (src * alpha + dst * inverse_alpha) / 255
                    ) as u8;
                }

                framebuffer[dest_index + 3] = 255;
            }
        }
    }
}
