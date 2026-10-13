use algoforge::graph::greedy_coloring::greedy_coloring;

fn main() {
    // A 5-cycle followed by a pendant vertex attached to vertex 0.
    let adj = vec![
        vec![1, 4, 5],
        vec![0, 2],
        vec![1, 3],
        vec![2, 4],
        vec![3, 0],
        vec![0],
    ];
    match greedy_coloring(&adj) {
        Some(color) => {
            let colours = color.iter().max().map_or(0, |c| c + 1);
            println!("colours per vertex: {color:?} ({colours} colours in total)");
        }
        None => println!("invalid graph"),
    }
}
