mod coordinates;
mod natter;
mod output;
mod read_key;
mod settings;
mod terminal_render;

use crossterm::terminal::{disable_raw_mode, enable_raw_mode, is_raw_mode_enabled};
use output::{make_buffer, paint_rect, send_pixels};
use read_key::{KeyPress, last_key_channel};
use settings::Settings;
use std::{
    sync::{Arc, RwLock, atomic::AtomicBool},
    time::Duration,
};
use terminal_render::render_game;

fn main() {
    //Load settings
    let settings = Settings::load("settings.toml");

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

    // TODO remove this
    let old_buffer = make_buffer(
        &paint_rect((161, 161), 161, 161, 0xACAB),
        settings.screen_offset,
    )
    .into_boxed_slice();
    let buffer = Arc::new(RwLock::new(Arc::new(old_buffer)));

    let mut game = natter::Game::new(settings.game_settings);
    let termination_flag_clone = termination_flag.clone();
    std::thread::scope(move |s| {
        let key_receiver = last_key_channel(termination_flag.clone());

        let buffer_clone = buffer.clone();
        s.spawn(move || {
            send_pixels(
                buffer_clone,
                1,
                termination_flag_clone.clone(),
                &settings.pixelflut_address,
            )
        });

        loop {
            if termination_flag.load(std::sync::atomic::Ordering::SeqCst) {
                break;
            }
            // TODO Fix that the natter can turn on itself on fast key press
            // TODO in general fix key polling freq vs game refresh rate
            while let Ok(key) = key_receiver.try_recv() {
                println!("{:?}\r", key);
                use natter::Direction;
                match key {
                    KeyPress::Up => game.update_dir(Direction::UP),
                    KeyPress::Down => game.update_dir(Direction::DOWN),
                    KeyPress::Left => game.update_dir(Direction::LEFT),
                    KeyPress::Right => game.update_dir(Direction::RIGHT),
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
            let new_buffer = make_buffer(&game.render().into_boxed_slice(), settings.screen_offset)
                .into_boxed_slice();

            {
                *buffer.write().expect("Pixel buffer is poisoned on write") = Arc::new(new_buffer);
            }
            std::thread::sleep(Duration::from_secs_f32(1f32 / settings.refresh_rate as f32));
        }
    });
}
