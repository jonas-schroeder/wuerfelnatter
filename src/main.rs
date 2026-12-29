mod natter;
mod output;
mod read_key;
mod terminal_render;

use std::{
    sync::{Arc, RwLock, atomic::AtomicBool},
    time::Duration,
};

use crossterm::terminal::{disable_raw_mode, enable_raw_mode, is_raw_mode_enabled};
use output::{make_buffer, paint_rect, send_pixels};
use read_key::{KeyPress, last_key_channel};
use terminal_render::render_game;

const SCREEN_OFFSET: (u32, u32) = (5760, 0);
const TICK_INTERVAL: Duration = Duration::from_millis(200);

fn main() {
    let termination_flag = Arc::new(AtomicBool::new(false));

    let termination_flag_clone = termination_flag.clone();
    ctrlc::set_handler(move || {
        if is_raw_mode_enabled().expect("Failed to detect if raw mode is enabled") {
            disable_raw_mode().expect("Failed to disable raw mode");
        }
        termination_flag_clone.store(true, std::sync::atomic::Ordering::SeqCst);
    })
    .expect("Failed to set ctrl-c handler");

    enable_raw_mode().expect("Failed to enable raw mode");

    let old_buffer =
        make_buffer(&paint_rect((161, 161), 161, 161, 0xACAB), SCREEN_OFFSET).into_boxed_slice();
    let buffer = Arc::new(RwLock::new(Arc::new(old_buffer)));

    let mut game = natter::Game::new();
    let termination_flag_clone = termination_flag.clone();
    std::thread::scope(move |s| {
        let key_receiver = last_key_channel(termination_flag.clone());

        let buffer_clone = buffer.clone();
        s.spawn(move || send_pixels(buffer_clone, 5, termination_flag_clone.clone()));

        loop {
            if termination_flag.load(std::sync::atomic::Ordering::SeqCst) {
                break;
            }
            while let Ok(key) = key_receiver.try_recv() {
                println!("{:?}\r", key);
                use natter::Direction;
                match key {
                    KeyPress::Up => game.game_state.direction = Direction::UP,
                    KeyPress::Down => game.game_state.direction = Direction::DOWN,
                    KeyPress::Left => game.game_state.direction = Direction::LEFT,
                    KeyPress::Right => game.game_state.direction = Direction::RIGHT,
                    KeyPress::ScaleUp => {
                        let new_scaling = game.game_settings.grid_size as u16 + 1;
                        if new_scaling <= 255 {
                            game.game_settings.grid_size = new_scaling as u8;
                        }
                    }
                    KeyPress::ScaleDown => {
                        let new_scaling = game.game_settings.grid_size as i16 - 1;
                        if new_scaling >= 1 {
                            game.game_settings.grid_size = new_scaling as u8;
                        }
                    }

                    KeyPress::Exit => {
                        termination_flag.store(true, std::sync::atomic::Ordering::SeqCst);
                        break;
                    }
                };
            }
            game.do_step();
            render_game(&game);
            let new_buffer =
                make_buffer(&game.render().into_boxed_slice(), SCREEN_OFFSET).into_boxed_slice();

            {
                *buffer.write().expect("Pixel buffer is poisoned on write") = Arc::new(new_buffer);
            }
            std::thread::sleep(TICK_INTERVAL);
        }
    });
}
