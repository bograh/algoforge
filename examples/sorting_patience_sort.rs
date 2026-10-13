use algoforge::sorting::patience_sort::{patience_sort, pile_count};

fn main() {
    let mut cards = vec![9, 4, 7, 1, 8, 2, 6];
    println!("piles needed: {}", pile_count(&cards));
    patience_sort(&mut cards);
    println!("sorted: {cards:?}");
}
