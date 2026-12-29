use std::io::Read;
use std::sync::mpsc::{self, Receiver, Sender};

pub enum KeyPress {
    Up,
    Down,
    Left,
    Right,
}

pub fn last_key_channel() -> Receiver<KeyPress> {
    let (sender, receiver) = mpsc::channel();

    std::thread::spawn(move || {
        loop {
            let mut stdin = std::io::stdin();
            let mut buf = [0u8];
            let read_byte = stdin.read(&mut buf).unwrap();
            if read_byte == 0 {
                println!("Last key thread terminating. Received: {:?}", &buf);
            }

            let new_key = match buf[0] {
                b'h' => KeyPress::Left,
                b'j' => KeyPress::Down,
                b'k' => KeyPress::Up,
                b'l' => KeyPress::Right,
                _ => {
                    continue;
                }
            };

            sender.send(new_key).unwrap();
        }
    });

    receiver
}
