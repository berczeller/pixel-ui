/// Renders a square pixel-art grid into a `size` x `size` RGBA buffer.
///
/// Each string in `grid` is one row; `color` maps a cell's character to a color, or
/// None for a transparent cell. When `size` holds a whole multiple of the grid that
/// fills at least 80% of it, cells are scaled by that integer and centered, so the
/// pixels stay crisp; otherwise it falls back to nearest-neighbour sampling.
pub fn render_grid(grid: &[&str], size: usize, color: impl Fn(u8) -> Option<[u8; 4]>) -> Vec<u8> {
    let n = grid.len();
    let mut px = vec![0u8; size * size * 4];
    if n == 0 || size == 0 {
        return px;
    }
    let scale = size / n;
    let whole = scale > 0 && (scale * n) as f64 >= size as f64 * 0.8;
    let off = if whole { (size - scale * n) / 2 } else { 0 };
    for y in 0..size {
        for x in 0..size {
            let cell = if whole {
                if x < off || y < off || x >= off + scale * n || y >= off + scale * n {
                    continue;
                }
                ((x - off) / scale, (y - off) / scale)
            } else {
                let c = |v: usize| (((v as f64 + 0.5) * n as f64 / size as f64) as usize).min(n - 1);
                (c(x), c(y))
            };
            let Some(&ch) = grid[cell.1].as_bytes().get(cell.0) else { continue };
            if let Some(c) = color(ch) {
                let i = (y * size + x) * 4;
                px[i..i + 4].copy_from_slice(&c);
            }
        }
    }
    px
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRID: [&str; 3] = ["#..", ".#.", "..#"];
    const INK: [u8; 4] = [1, 2, 3, 255];

    fn at(px: &[u8], size: usize, x: usize, y: usize) -> [u8; 4] {
        let i = (y * size + x) * 4;
        px[i..i + 4].try_into().unwrap()
    }

    #[test]
    fn whole_scale_is_centered_and_crisp() {
        let px = render_grid(&GRID, 7, |c| (c == b'#').then_some(INK));
        // Scale 2 fills 6 of 7 pixels, so one transparent row and column sit at the end.
        assert_eq!(at(&px, 7, 0, 0), INK);
        assert_eq!(at(&px, 7, 1, 1), INK);
        assert_eq!(at(&px, 7, 2, 0), [0; 4]);
        assert_eq!(at(&px, 7, 6, 6), [0; 4]);
    }

    #[test]
    fn short_rows_stay_transparent() {
        let px = render_grid(&["#", "##"], 2, |_| Some(INK));
        assert_eq!(at(&px, 2, 1, 0), [0; 4]);
        assert_eq!(at(&px, 2, 1, 1), INK);
    }
}
