use algoforge::sorting::radix_sort_msd::radix_sort_msd;

fn main() {
    let mut addresses: Vec<u32> = vec![
        0xC0A8_0101,
        0x0A00_0001,
        0xC0A8_0042,
        0x7F00_0001,
        0xC0A8_0007,
    ];
    println!("before: {addresses:x?}");
    radix_sort_msd(&mut addresses);
    println!("after:  {addresses:x?}");

    let mut counts: Vec<u32> = (0..40u32)
        .map(|i| i.wrapping_mul(2_654_435_761) % 1000)
        .collect();
    radix_sort_msd(&mut counts);
    println!("first five of 40 sorted values: {:?}", &counts[..5]);
}
