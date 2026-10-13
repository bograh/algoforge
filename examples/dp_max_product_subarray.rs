use algoforge::dp::max_product_subarray::max_product_subarray;

fn main() {
    let readings = [2, 3, -2, 4];
    println!("best product: {:?}", max_product_subarray(&readings));

    let flips = [-2, 3, -4];
    println!("two negatives win: {:?}", max_product_subarray(&flips));

    let huge = [i64::MAX, 2];
    println!("overflow reported as: {:?}", max_product_subarray(&huge));
}
