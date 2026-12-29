use std::io::Read;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{self, Receiver};

#[derive(Debug)]
pub enum KeyPress {
    Up,
    Down,
    Left,
    Right,
    ScaleUp,
    ScaleDown,
    Exit,
}

pub fn last_key_channel(termination_flag: Arc<AtomicBool>) -> Receiver<KeyPress> {
    let (sender, receiver) = mpsc::channel();

    std::thread::spawn(move || {
        loop {
            if termination_flag.load(std::sync::atomic::Ordering::SeqCst) {
                return;
            }
            let mut stdin = std::io::stdin();
            let mut buf = [0u8];
            let read_byte = {
                let res = stdin.read(&mut buf);
                if let Ok(read_bytes) = res {
                    read_bytes
                } else {
                    return;
                }
            };
            if read_byte == 0 {
                println!("Last key thread terminating. Received: {:?}\r", &buf);
            }

            let new_key = match buf[0] {
                b'h' => KeyPress::Left,
                b'j' => KeyPress::Down,
                b'k' => KeyPress::Up,
                b'l' => KeyPress::Right,
                b'q' => KeyPress::Exit,
                b'u' => KeyPress::ScaleUp,
                b'd' => KeyPress::ScaleDown,
                _ => {
                    continue;
                }
            };

            if sender.send(new_key).is_err() {
                return;
            }
        }
    });

    receiver
}
