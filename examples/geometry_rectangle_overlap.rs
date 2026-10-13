use algoforge::geometry::rectangle_overlap::{intersection, overlaps, Rect};

fn main() {
    let window = Rect::new(0.0, 0.0, 4.0, 3.0);
    let panel = Rect::new(3.0, 2.0, 6.0, 5.0);
    let sidebar = Rect::new(4.0, 0.0, 5.0, 3.0);

    println!("window overlaps panel: {}", overlaps(&window, &panel));
    println!(
        "window overlaps sidebar (edge touch): {}",
        overlaps(&window, &sidebar)
    );
    match intersection(&window, &panel) {
        Some(r) => println!("shared region: {r:?}"),
        None => println!("no shared region"),
    }
}
