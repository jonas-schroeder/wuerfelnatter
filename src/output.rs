use image::imageops::{self, FilterType};
use std::{
    io::Write,
    net, path,
    sync::{Arc, RwLock, atomic::AtomicBool},
};

use crate::coordinates::Coordinate;

const COMMAND_LENGTH: usize = "PX 9999 9999 ffaabb\n".len();
// TODO prevent rendering to pixels outside of the screen size?
pub fn paint_rect(offset: (u32, u32), width: u32, height: u32, color: u32) -> Vec<Pixel> {
    let mut res = Vec::with_capacity((width * height) as usize);

    for i in offset.0..(offset.0 + width) {
        for j in offset.1..(offset.1 + height) {
            res.push(Pixel {
                x_pos: i,
                y_pos: j,
                rgb: color,
            });
        }
    }
    res
}
pub fn paint_asset(filename: &str, offset: (u32, u32), grid_size: u8) -> Vec<Pixel> {
    let path = path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(filename);

    // TODO use the more efficient rgb
    let img = image::open(path).expect("Failed to load image").to_rgba8();

    // Use filter type nearest as it should be the fastest
    let img = imageops::resize(
        &img,
        grid_size as u32,
        grid_size as u32,
        FilterType::Nearest,
    );

    let mut res = Vec::with_capacity((img.width() * img.height()) as usize);
    for (x, y, pixel) in img.enumerate_pixels() {
        let [r, g, b, a] = pixel.0;

        // invisible
        if a == 0 {
            continue;
        }

        res.push(Pixel {
            // TODO do not hardcode?
            // TODO add scaling options depending on the width
            x_pos: offset.0 + x,
            y_pos: offset.1 + y,
            rgb: ((r as u32) << 16) | ((g as u32) << 8) | (b as u32),
        });
    }

    res
}

#[derive(Debug)]
pub struct Pixel {
    pub x_pos: u32,
    pub y_pos: u32,
    pub rgb: u32,
}

pub fn make_buffer(pixel: &[Pixel], offset: (u32, u32)) -> Vec<u8> {
    let mut res = Vec::with_capacity(pixel.len() * COMMAND_LENGTH);

    for p in pixel {
        let _ = res.write(
            format!(
                "PX {} {} {:06x}\n",
                p.x_pos + offset.0,
                p.y_pos + offset.1,
                p.rgb
            )
            .as_bytes(),
        );
    }

    res
}

pub fn send_pixels(
    pixels: Arc<RwLock<Arc<Box<[u8]>>>>,
    num_threads: usize,
    termination_flag: Arc<AtomicBool>,
    pixelflut_address: &str,
) {
    let work = || {
        loop {
            let mut socket = loop {
                if let Ok(socket) = net::TcpStream::connect(pixelflut_address) {
                    break socket;
                }
                if termination_flag.load(std::sync::atomic::Ordering::SeqCst) {
                    return;
                }
            };
            println!("Thread connected\r");

            loop {
                let pixel_content = { pixels.read().expect("Pixel buffer lock poisoned").clone() };
                if let Err(e) = socket.write_all(pixel_content.as_ref()) {}
                if termination_flag.load(std::sync::atomic::Ordering::SeqCst) {
                    return;
                }
            }
        }
    };

    std::thread::scope(|s| {
        for _ in 0..num_threads {
            s.spawn(work);
        }
    });
}
