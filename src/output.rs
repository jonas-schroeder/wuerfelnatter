use std::{
    io::{Read, Write},
    net,
    sync::{Arc, RwLock},
};

const COMMAND_LENGTH: usize = "PX 9999 9999 ffaabb\n".len();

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

pub fn simple_read_px() {
    let mut socket = net::TcpStream::connect("flood.c3pixelflut.de:1337").unwrap();
    let written = socket.write(b"PX 200 200\n").unwrap();
    let mut recv_buf = [0u8; 255];
    let read_bytes = socket.read(&mut recv_buf).unwrap();
    println!("Written bytes: {}", written);
    println!("Read bytes: {}", read_bytes);
    println!("Received message: {:?}", &recv_buf);
}

pub struct Pixel {
    pub x_pos: u32,
    pub y_pos: u32,
    pub rgb: u32,
}

pub fn make_buffer(pixel: &[Pixel]) -> Vec<u8> {
    let mut res = Vec::with_capacity(pixel.len() * COMMAND_LENGTH);

    for p in pixel {
        let _ = res.write(format!("PX {} {} {:06x}\n", p.x_pos, p.y_pos, p.rgb).as_bytes());
    }

    res
}

pub fn send_pixels(pixels: Arc<RwLock<Arc<Box<[u8]>>>>, num_threads: usize) {
    let work = || {
        loop {
            let mut socket = loop {
                if let Ok(socket) = net::TcpStream::connect("flood.c3pixelflut.de:1337") {
                    break socket;
                }
            };
            println!("Thread connected");

            loop {
                let pixel_content = { pixels.read().unwrap().clone() };
                if let Err(e) = socket.write_all(pixel_content.as_ref()) {}
            }
        }
    };

    std::thread::scope(|s| {
        for _ in 0..num_threads {
            s.spawn(work);
        }
    });
}
