mod output;

use output::{make_buffer, paint_rect, send_buffer};
use std::net::{self};

fn main() {
    let buffer = make_buffer(&paint_rect((123, 456), 200, 200, 0xaabbcc));

    let mut socket = net::TcpStream::connect("flood.c3pixelflut.de:1337").unwrap();
    loop {
        send_buffer(&buffer, &mut socket);
    }
}
