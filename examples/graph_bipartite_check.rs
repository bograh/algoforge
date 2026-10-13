use algoforge::graph::bipartite_check::{bipartition, two_colour};

fn main() {
    // Job matching: workers and tasks, with an edge when a worker can do a task.
    // Vertices 0..3 are workers and 3..6 are tasks, so a valid split exists.
    let skills = [(0, 3), (0, 4), (1, 4), (2, 5)];
    let mut adj = vec![Vec::new(); 6];
    for &(w, t) in &skills {
        adj[w].push(t);
        adj[t].push(w);
    }
    match bipartition(&adj) {
        Some((left, right)) => {
            println!("workers side: {left:?}");
            println!("tasks side:   {right:?}");
        }
        None => println!("not a worker/task split"),
    }

    // Adding a link between two tasks breaks the split.
    adj[3].push(4);
    adj[4].push(3);
    println!(
        "with task-task link, two-colourable: {}",
        two_colour(&adj).is_some()
    );
}
