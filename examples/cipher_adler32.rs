use algoforge::cipher::adler32::{checksum, Adler32};

fn main() {
    let message = b"Wikipedia";
    println!("one-shot: {:#010x}", checksum(message));

    let mut streaming = Adler32::new();
    for piece in message.chunks(3) {
        streaming.update(piece);
    }
    println!("streamed: {:#010x}", streaming.finish());
    println!("empty:    {:#010x}", checksum(b""));
}
