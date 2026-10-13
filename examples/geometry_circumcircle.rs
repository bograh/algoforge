use algoforge::geometry::circumcircle::circumcircle;

fn main() {
    let triangles = [
        ((0.0, 0.0), (4.0, 0.0), (0.0, 3.0)),
        ((0.0, 0.0), (1.0, 1.0), (2.0, 2.0)),
    ];
    for (a, b, c) in triangles {
        match circumcircle(a, b, c) {
            Some(circle) => {
                let (x, y) = circle.center;
                println!("center = ({x:.3}, {y:.3}), radius = {:.3}", circle.radius);
                println!("contains origin: {}", circle.contains((0.0, 0.0)));
            }
            None => println!("{a:?}, {b:?}, {c:?} are collinear"),
        }
    }
}
