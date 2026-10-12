use algoforge::sorting::dual_pivot_quick_sort::{dual_pivot_quick_sort, dual_pivot_quick_sort_by};

fn main() {
    let mut readings: Vec<i32> = (0..12).map(|i| (i * 37 + 11) % 50 - 20).collect();
    println!("before: {readings:?}");
    dual_pivot_quick_sort(&mut readings);
    println!("after:  {readings:?}");

    let mut temps = vec![21.5, -3.0, 18.25, 30.0, 0.5];
    dual_pivot_quick_sort_by(&mut temps, |a, b| {
        a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
    });
    println!("temperatures: {temps:?}");
}
