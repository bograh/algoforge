use algoforge::cipher::atbash::atbash;

fn main() {
    let phrase = "Attack at dawn";
    let scrambled = atbash(phrase);
    println!("{phrase} -> {scrambled}");
    println!("{scrambled} -> {}", atbash(&scrambled));

    for letter in ['a', 'm', 'n', 'z'] {
        println!("{letter} maps to {}", atbash(&letter.to_string()));
    }
}
