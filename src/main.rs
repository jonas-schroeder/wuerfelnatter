use std::{
    collections::VecDeque,
    io::{Bytes, Read, Write},
    net::{self, TcpStream},
    sync::Arc,
};

const COMMAND_LENGTH: usize = "PX 9999 9999 ffaabb\n".len();

fn main() {
    let buffer = make_buffer(&paint_rect((123, 456), 200, 200, 0xaabbcc));

    let mut socket = net::TcpStream::connect("flood.c3pixelflut.de:1337").unwrap();
    loop {
        send_buffer(&buffer, &mut socket);
    }
}

fn paint_rect(offset: (u32, u32), width: u32, height: u32, color: u32) -> Vec<Pixel> {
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

fn send_buffer(buf: &[u8], socket: &mut TcpStream) {
    let mut written = 0;
    while written < buf.len() {
        written += socket.write(&buf[written..]).unwrap();
    }
}

fn simple_read_px() {
    let mut socket = net::TcpStream::connect("flood.c3pixelflut.de:1337").unwrap();
    let written = socket.write(b"PX 200 200\n").unwrap();
    let mut recv_buf = [0u8; 255];
    let read_bytes = socket.read(&mut recv_buf).unwrap();
    println!("Written bytes: {}", written);
    println!("Read bytes: {}", read_bytes);
    println!("Received message: {:?}", &recv_buf);
}

struct Pixel {
    x_pos: u32,
    y_pos: u32,
    rgb: u32,
}

fn make_buffer(pixel: &[Pixel]) -> Vec<u8> {
    let mut res = Vec::with_capacity(pixel.len() * COMMAND_LENGTH);

    for p in pixel {
        let _ = res.write(format!("PX {} {} {:06x}\n", p.x_pos, p.y_pos, p.rgb).as_bytes());
    }

    res
}
