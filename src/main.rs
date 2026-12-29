mod natter;
mod output;
mod read_key;

use std::sync::{Arc, RwLock, atomic::AtomicBool};

use crossterm::terminal::{disable_raw_mode, enable_raw_mode, is_raw_mode_enabled};
use output::{make_buffer, paint_rect, send_pixels};
use read_key::{KeyPress, last_key_channel};

const SCREEN_OFFSET: (u32, u32) = (5760, 0);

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

    let old_buffer = make_buffer(&paint_rect(
        (161 + SCREEN_OFFSET.0, 161 + SCREEN_OFFSET.1),
        161,
        161,
        0xACAB,
    ))
    .into_boxed_slice();
    let buffer = Arc::new(RwLock::new(Arc::new(old_buffer)));

    let termination_flag_clone = termination_flag.clone();
    std::thread::scope(move |s| {
        let key_receiver = last_key_channel(termination_flag.clone());
        let mut brightness = 0;

        let buffer_clone = buffer.clone();
        s.spawn(move || send_pixels(buffer_clone, 5, termination_flag_clone.clone()));

        loop {
            if termination_flag.load(std::sync::atomic::Ordering::SeqCst) {
                break;
            }
            while let Ok(key) = key_receiver.try_recv() {
                println!("{:?}\r", key);
                brightness = match key {
                    KeyPress::Up => 255,
                    KeyPress::Down => 127,
                    KeyPress::Left => 63,
                    KeyPress::Right => 31,
                    KeyPress::Exit => {
                        termination_flag.store(true, std::sync::atomic::Ordering::SeqCst);
                        break;
                    }
                }
            }
            let new_buffer = make_buffer(&paint_rect(
                (161 + SCREEN_OFFSET.0, 161 + SCREEN_OFFSET.1),
                161,
                161,
                brightness + 0x100 * brightness + 0x10000 * brightness,
            ))
            .into_boxed_slice();

            {
                *buffer.write().expect("Pixel buffer is poisoned on write") = Arc::new(new_buffer);
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    });
}
