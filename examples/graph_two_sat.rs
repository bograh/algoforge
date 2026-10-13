use algoforge::graph::two_sat::{satisfies, two_sat};

fn main() {
    // Variables: 1 = hire Ann, 2 = hire Ben, 3 = hire Cal.
    // At least one of Ann or Ben must be hired.
    // Ann and Cal cannot both be hired.
    // Cal can only be hired if Ben is hired.
    let clauses = [(1, 2), (-1, -3), (-3, 2)];

    match two_sat(3, &clauses) {
        Ok(Some(hire)) => {
            println!("Ann: {}, Ben: {}, Cal: {}", hire[0], hire[1], hire[2]);
            println!("all constraints hold: {}", satisfies(&clauses, &hire));
        }
        Ok(None) => println!("no valid hiring plan"),
        Err(e) => println!("bad constraint: {e:?}"),
    }

    let contradiction = [(2, 2), (-2, -2)];
    println!("contradiction: {:?}", two_sat(2, &contradiction));
}
