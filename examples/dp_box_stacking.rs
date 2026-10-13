use algoforge::dp::box_stacking::max_stack_height;

fn main() {
    let boxes = [(50, 45, 20), (95, 37, 53), (45, 23, 12)];
    println!("boxes: {boxes:?}");
    println!("tallest stack: {}", max_stack_height(&boxes));

    let cube = [(3, 3, 3); 4];
    println!("four cubes stacked: {}", max_stack_height(&cube));
}
