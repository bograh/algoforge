use algoforge::collections::bloom_filter::BloomFilter;

fn main() {
    let mut seen_urls = BloomFilter::new(1000, 0.01).expect("valid false positive rate");
    let urls = [
        "https://example.com/a",
        "https://example.com/b",
        "https://example.com/c",
    ];
    for url in urls {
        seen_urls.insert(url);
    }
    println!(
        "sized {} bits with {} hashes",
        seen_urls.bit_len(),
        seen_urls.hash_count()
    );

    for probe in ["https://example.com/b", "https://example.com/z"] {
        println!("{probe} seen before: {}", seen_urls.contains(probe));
    }
    println!(
        "estimated false positive rate: {:.4}",
        seen_urls.estimated_false_positive_rate()
    );
}
