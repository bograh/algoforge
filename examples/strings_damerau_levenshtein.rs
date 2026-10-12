use algoforge::strings::damerau_levenshtein::{distance, unrestricted_distance};

fn main() {
    let typos = [("recieve", "receive"), ("teh", "the"), ("ca", "abc")];
    for (typo, intended) in typos {
        println!(
            "{typo} -> {intended}: osa = {}, unrestricted = {}",
            distance(typo.as_bytes(), intended.as_bytes()),
            unrestricted_distance(typo.as_bytes(), intended.as_bytes()),
        );
    }
}
