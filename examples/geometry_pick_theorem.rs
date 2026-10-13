use algoforge::geometry::pick_theorem::lattice_counts;

fn main() {
    let shapes: [(&str, &[(i64, i64)]); 3] = [
        ("unit square", &[(0, 0), (1, 0), (1, 1), (0, 1)]),
        ("right triangle", &[(0, 0), (4, 0), (0, 3)]),
        ("2x2 square", &[(0, 0), (2, 0), (2, 2), (0, 2)]),
    ];
    for (name, polygon) in shapes {
        match lattice_counts(polygon) {
            Some(c) => println!(
                "{name}: boundary {}, interior {}, area {}",
                c.boundary,
                c.interior,
                c.interior as f64 + c.boundary as f64 / 2.0 - 1.0
            ),
            None => println!("{name}: not a lattice polygon"),
        }
    }
}
