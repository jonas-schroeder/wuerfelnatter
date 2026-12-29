use std::io::{Write, stdout};

use crate::natter;
use crossterm::terminal::{self, Clear};

pub fn render_game(game: &natter::Game) {
    let bounds = game.game_settings.bounds.clone();
    crossterm::execute!(
        stdout(),
        Clear(terminal::ClearType::All),
        terminal::ScrollUp(bounds.y as u16)
    )
    .unwrap();

    let mut frame = Vec::with_capacity(bounds.y as usize);
    for _ in 0..bounds.y {
        let mut line: Vec<u8> = (0..bounds.x * 2).map(|_| b' ').collect();
        line.push(b'\n');
        line.push(b'\r');
        frame.push(line);
    }

    for segment in &game.game_state.natter {
        let coord = segment.coord.clone();
        frame[coord.y as usize][coord.x as usize * 2] = b'O'
    }
    let first_segment = &game.game_state.natter[0].coord;
    frame[first_segment.y as usize][first_segment.x as usize * 2] = b'@';

    let apple_coords = &game.game_state.apple.coord;
    frame[apple_coords.y as usize][apple_coords.x as usize * 2] = b'a';

    for line in frame {
        stdout()
            .write_all(line.as_slice())
            .expect("Failed to render to terminal");
    }
}
