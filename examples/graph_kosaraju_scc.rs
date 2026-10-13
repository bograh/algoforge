use algoforge::graph::kosaraju_scc::{component_ids, kosaraju_scc};

fn main() {
    // Web pages and hyperlinks: an edge u -> v means u links to v.
    let pages = ["home", "blog", "post", "about", "archive", "legal"];
    let links = vec![
        vec![1, 3], // home -> blog, about
        vec![2],    // blog -> post
        vec![1, 4], // post -> blog, archive
        vec![0],    // about -> home
        vec![],     // archive (dead end)
        vec![0],    // legal -> home
    ];

    println!("link clusters, in topological order:");
    for comp in kosaraju_scc(&links) {
        let names: Vec<&str> = comp.iter().map(|&p| pages[p]).collect();
        println!("  {{{}}}", names.join(", "));
    }

    let ids = component_ids(&links);
    println!(
        "archive is in cluster {}, home in cluster {}",
        ids[4], ids[0]
    );
}
