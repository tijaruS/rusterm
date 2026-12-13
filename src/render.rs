use crate::grid::{Grid, COLS, ROWS};
use ab_glyph::{point, Font, FontVec, PxScale, ScaleFont};

pub const BG: u32 = 0x001e1e2e;
pub const FG: u32 = 0x00cdd6f4;

// Paths to try, in order. The first is where Arch's ttf-dejavu installs it.
const FONT_PATHS: &[&str] = &[
    "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
];

pub struct Renderer {
    font: FontVec,
    scale: PxScale,
    pub cell_w: usize,
    pub cell_h: usize,
    ascent: f32,
}

impl Renderer {
    pub fn new(px: f32) -> Result<Self, String> {
        let bytes = FONT_PATHS
            .iter()
            .find_map(|p| std::fs::read(p).ok())
            .ok_or("no monospace font found; install ttf-dejavu")?;
        let font = FontVec::try_from_vec(bytes).map_err(|e| e.to_string())?;
        // ab_glyph's PxScale is the line height; convert so `px` is the em size.
        let em = font.units_per_em().unwrap_or(2048.0);
        let scale = PxScale::from(px * font.height_unscaled() / em);
        let scaled = font.as_scaled(scale);
        let cell_w = scaled.h_advance(font.glyph_id('M')).round() as usize;
        let cell_h = (scaled.ascent() - scaled.descent() + scaled.line_gap()).ceil() as usize;
        let ascent = scaled.ascent();
        Ok(Renderer {
            font,
            scale,
            cell_w,
            cell_h,
            ascent,
        })
    }

    pub fn window_size(&self) -> (usize, usize) {
        (COLS * self.cell_w, ROWS * self.cell_h)
    }

    // Draw the whole grid into `buf`, a width*height array of 0x00RRGGBB pixels.
    pub fn render(&mut self, grid: &Grid, buf: &mut [u32], width: usize, height: usize) {
        buf.fill(BG);
        for row in 0..ROWS {
            for col in 0..COLS {
                let c = grid.cell(row, col);
                if c != ' ' {
                    self.draw_glyph(c, col * self.cell_w, row * self.cell_h, buf, width, height);
                }
            }
        }
    }

    fn draw_glyph(&self, c: char, x0: usize, y0: usize, buf: &mut [u32], w: usize, h: usize) {
        // The glyph's origin sits on the baseline, at the left edge of the cell.
        let glyph = self
            .font
            .glyph_id(c)
            .with_scale_and_position(self.scale, point(x0 as f32, y0 as f32 + self.ascent));
        let Some(outlined) = self.font.outline_glyph(glyph) else { return };
        let bounds = outlined.px_bounds();
        outlined.draw(|gx, gy, coverage| {
            let x = bounds.min.x as i32 + gx as i32;
            let y = bounds.min.y as i32 + gy as i32;
            if x < 0 || y < 0 || x as usize >= w || y as usize >= h {
                return;
            }
            let i = y as usize * w + x as usize;
            buf[i] = blend(buf[i], FG, (coverage * 255.0) as u32);
        });
    }
}

// Mix two colors; `a` is how much of `fg` to use (0..=255).
fn blend(bg: u32, fg: u32, a: u32) -> u32 {
    let mix = |shift: u32| {
        let b = (bg >> shift) & 0xff;
        let f = (fg >> shift) & 0xff;
        ((f * a + b * (255 - a)) / 255) << shift
    };
    mix(16) | mix(8) | mix(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(text: &[u8]) -> (Renderer, Vec<u32>) {
        let mut grid = Grid::new();
        vte::Parser::new().advance(&mut grid, text);
        let mut r = Renderer::new(18.0).expect("font");
        let (w, h) = r.window_size();
        let mut buf = vec![0; w * h];
        r.render(&grid, &mut buf, w, h);
        (r, buf)
    }

    // Count pixels that differ from the background inside one cell.
    fn ink(r: &Renderer, buf: &[u32], row: usize, col: usize) -> usize {
        let w = COLS * r.cell_w;
        let mut n = 0;
        for y in row * r.cell_h..(row + 1) * r.cell_h {
            for x in col * r.cell_w..(col + 1) * r.cell_w {
                if buf[y * w + x] != BG {
                    n += 1;
                }
            }
        }
        n
    }

    #[test]
    fn character_cell_has_ink_and_blank_cell_does_not() {
        let (r, buf) = draw(b"H");
        assert!(ink(&r, &buf, 0, 0) > 10);
        assert_eq!(ink(&r, &buf, 0, 1), 0);
        assert_eq!(ink(&r, &buf, 5, 5), 0);
    }

    #[test]
    fn glyph_stays_inside_its_cell() {
        // Draw a wide, tall letter in the middle and check the neighbours are untouched.
        let (r, buf) = draw(b"\x1b[5;10HW");
        assert!(ink(&r, &buf, 4, 9) > 10);
        for (row, col) in [(4, 8), (4, 10), (3, 9), (5, 9)] {
            assert_eq!(ink(&r, &buf, row, col), 0, "leak into ({row},{col})");
        }
    }

    #[test]
    fn blend_mixes_colors() {
        assert_eq!(blend(0x000000, 0xffffff, 255), 0xffffff);
        assert_eq!(blend(0x000000, 0xffffff, 0), 0x000000);
    }
}
