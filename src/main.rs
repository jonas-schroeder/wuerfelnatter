mod natter;
mod output;
mod read_key;

use std::sync::{Arc, RwLock};

use output::{make_buffer, paint_rect, send_pixels};
use read_key::{KeyPress, last_key_channel};

const SCREEN_OFFSET: (u32, u32) = (5760, 0);

fn main() {
    let old_buffer = make_buffer(&paint_rect(
        (161 + SCREEN_OFFSET.0, 161 + SCREEN_OFFSET.1),
        161,
        161,
        0xACAB,
    ))
    .into_boxed_slice();
    let buffer = Arc::new(RwLock::new(Arc::new(old_buffer)));

    std::thread::scope(|s| {
        let key_receiver = last_key_channel();
        let mut brightness = 0;

        let buffer_clone = buffer.clone();
        s.spawn(move || send_pixels(buffer_clone, 5));

        loop {
            while let Ok(key) = key_receiver.try_recv() {
                println!("{}", brightness);
                brightness = match key {
                    KeyPress::Up => 255,
                    KeyPress::Down => 127,
                    KeyPress::Left => 63,
                    KeyPress::Right => 31,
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
                *buffer.write().unwrap() = Arc::new(new_buffer);
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    });
}
