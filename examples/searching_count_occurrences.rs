use algoforge::searching::count_occurrences::count_occurrences;

fn main() {
    let status_codes = [200, 200, 200, 301, 404, 404, 500, 503, 503];
    for code in [200, 404, 418] {
        println!(
            "{code} appears {} times",
            count_occurrences(&status_codes, &code)
        );
    }
}
