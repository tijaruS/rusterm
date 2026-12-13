mod grid;
use grid::{Grid, COLS, ROWS};

use portable_pty::{native_pty_system, CommandBuilder, PtySize};

use std::io::{Read, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let size = PtySize {
        rows: 24,
        cols: 80,
        pixel_width: 0,
        pixel_height: 0,
    };
    let pair = native_pty_system().openpty(size)?;
    let mut child = pair.slave.spawn_command(CommandBuilder::new("zsh"))?;
    drop(pair.slave);

    let mut reader = pair.master.try_clone_reader()?;
    let mut writer = pair.master.take_writer()?;
    writer.write_all(b"ls\nexit\n")?;

    let mut parser = vte::Parser::new();
    let mut grid = Grid::new();
    let mut buf = [0u8; 4096];
    loop {
        match reader.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => parser.advance(&mut grid, &buf[..n]),
        }
    }

    child.wait()?;
    for row in 0..ROWS {
        println!("{}", grid.line(row));
    }

    Ok(())
}
