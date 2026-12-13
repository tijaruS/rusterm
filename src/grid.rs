use vte::{Params, Perform};

pub const ROWS: usize = 24;
pub const COLS: usize = 80;

pub struct Grid {
    cells: Vec<Vec<char>>,
    row: usize,
    col: usize,
}

impl Grid {
    pub fn new() -> Self {
        Grid {
            cells: vec![vec![' '; COLS]; ROWS],
            row: 0,
            col: 0,
        }
    }
    pub fn cell(&self, row: usize, col: usize) -> char {
        self.cells[row][col]
    }
    pub fn line(&self, row: usize) -> String {
        self.cells[row]
            .iter()
            .collect::<String>()
            .trim_end()
            .to_string()
    }

    fn newline(&mut self) {
        if self.row + 1 < ROWS {
            self.row += 1;
        } else {
            self.cells.remove(0);
            self.cells.push(vec![' '; COLS]);
        }
    }
    // blank the cell from start to end , counting row by row
    fn erase(&mut self, start: usize, end: usize) {
        for i in start..end {
            self.cells[i / COLS][i % COLS] = ' ';
        }
    }
}

impl Perform for Grid {
    fn print(&mut self, c: char) {
        if self.col == COLS {
            self.col = 0;
            self.newline();
        }
        self.cells[self.row][self.col] = c;
        self.col += 1;
    }

    fn execute(&mut self, byte: u8) {
        match byte {
            b'\n' => self.newline(),
            b'\r' => self.col = 0,
            0x08 => self.col = self.col.min(COLS - 1).saturating_sub(1),
            b'\t' => self.col = ((self.col / 8 + 1) * 8).min(COLS - 1),
            _ => {}
        }
    }

    fn csi_dispatch(&mut self, params: &Params, intermediate: &[u8], _ignore: bool, action: char) {
        if !intermediate.is_empty() {
            return;
        }
        let mut it = params.iter().map(|p| p[0] as usize);
        let first = it.next().unwrap_or(0);
        let second = it.next().unwrap_or(0);
        let n = first.max(1);
        let col = self.col.min(COLS - 1);
        let here = self.row * COLS + col;
        let line = self.row * COLS;

        match action {
            'A' => self.row = self.row.saturating_sub(n),
            'B' => self.row = (self.row + n).min(ROWS - 1),
            'C' => self.col = (col + n).min(COLS - 1),
            'D' => self.col = col.saturating_sub(n),
            'H' => {
                self.row = n.min(ROWS) - 1;
                self.col = second.max(1).min(COLS) - 1;
            }
            'J' => match first {
                0 => self.erase(here, line * COLS),
                1 => self.erase(line, here + 1),
                2 => self.erase(line, line * COLS),
                _ => {}
            },
            'K' => match first {
                0 => self.erase(here, line + COLS),
                1 => self.erase(line, here + 1),
                2 => self.erase(line, line + COLS),
                _ => {}
            },
            _ => {}
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn run(bytes: &[u8]) -> Grid {
        let mut grid = Grid::new();
        vte::Parser::new().advance(&mut grid, bytes);
        grid
    }

    #[test]
    fn carriage_return_overwrites() {
        assert_eq!(run(b"hello\rJ").line(0), "Jello");
    }

    #[test]
    fn erase_to_the_end_of_line() {
        assert_eq!(run(b"hello\x1b[1;3H\x1b[K").line(0), "he");
    }

    #[test]
    fn long_test_wraps() {
        assert_eq!(run(&[b'a'; 81]).line(1), "a");
    }
    #[test]
    fn scrolls_at_buttom() {
        assert_eq!(run(b"top\r\nnext\x1b[24;1H\n").line(0), "next");
    }
}
