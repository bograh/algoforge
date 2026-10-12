use algoforge::math::gcd_lcm::{gcd, lcm};

fn main() {
    let pairs = [(12, 18), (17, 5), (48, 180)];
    for (a, b) in pairs {
        println!("gcd({a}, {b}) = {}", gcd(a, b));
    }

    let (a, b) = (21, 6);
    println!("lcm({a}, {b}) = {:?}", lcm(a, b));
    println!("lcm(u64::MAX, 2) = {:?}", lcm(u64::MAX, 2));
}
