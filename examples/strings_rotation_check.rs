use algoforge::strings::rotation_check::is_rotation;

fn main() {
    let pairs = [
        ("waterbottle", "erbottlewat"),
        ("waterbottle", "bottlewater"),
        ("abc", "acb"),
    ];
    for (a, b) in pairs {
        println!(
            "{b:?} is a rotation of {a:?}: {}",
            is_rotation(a.as_bytes(), b.as_bytes())
        );
    }
    println!(
        "ring buffers [1,2,3] and [3,1,2]: {}",
        is_rotation(&[1, 2, 3], &[3, 1, 2])
    );
}
