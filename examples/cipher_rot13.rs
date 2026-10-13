use algoforge::cipher::rot13::{rot13, rot13_in_place};

fn main() {
    let spoiler = "Gur bgure fvqr vf Ebbz.";
    println!("hidden:   {spoiler}");
    println!("revealed: {}", rot13(spoiler));

    let message = "Meet at the usual place.";
    let scrambled = rot13(message);
    println!("encoded:  {scrambled}");
    println!("decoded:  {}", rot13(&scrambled));

    let mut buffer = *b"Fubj zl obk!";
    rot13_in_place(&mut buffer);
    println!("in place: {}", String::from_utf8_lossy(&buffer));
}
