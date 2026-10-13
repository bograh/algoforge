use algoforge::cipher::crc32::{checksum, Crc32};

fn main() {
    println!("check value: {:08x}", checksum(b"123456789"));
    println!("empty:       {:08x}", checksum(b""));

    let mut streaming = Crc32::new();
    for part in ["The quick ", "brown fox ", "jumps over the lazy dog"] {
        streaming.update(part.as_bytes());
    }
    println!("streamed:    {:08x}", streaming.finish());
}
