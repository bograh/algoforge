use algoforge::collections::min_stack::MinStack;

fn main() {
    let mut prices = MinStack::new();
    for price in [14, 9, 12, 7, 11] {
        prices.push(price);
        println!("pushed {price:>2}, lowest so far {:?}", prices.min());
    }

    println!("unwinding:");
    while let Some(price) = prices.pop() {
        println!("popped {price:>2}, lowest now {:?}", prices.min());
    }
}
