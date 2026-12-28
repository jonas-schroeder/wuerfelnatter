mod natter;
mod output;

use std::sync::{Arc, RwLock};

use output::{make_buffer, paint_rect, send_pixels};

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
        // let new_buffer = make_buffer(&paint_rect((161, 161), 161, 161, 0xff00ff));
        // *(buffer.write().unwrap()) = new_buffer.as_ref();

        let buffer_clone = buffer.clone();
        s.spawn(move || send_pixels(buffer_clone, 20));

        loop {
            for i in 0..255 {
                let new_buffer = make_buffer(&paint_rect(
                    (161 + SCREEN_OFFSET.0, 161 + SCREEN_OFFSET.1),
                    161,
                    161,
                    i + 0x100 * i + 0x10000 * i,
                ))
                .into_boxed_slice();

                {
                    *buffer.write().unwrap() = Arc::new(new_buffer);
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
    });
}
