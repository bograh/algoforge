use algoforge::graph::tarjan_scc::{condensation, tarjan_scc};

fn main() {
    // Modules and their imports: an edge u -> v means u imports v.
    let modules = ["api", "auth", "db", "cache", "logger", "cli"];
    let imports = vec![
        vec![1, 2], // api -> auth, db
        vec![0],    // auth -> api (cycle with api)
        vec![3, 4], // db -> cache, logger
        vec![2],    // cache -> db (cycle with db)
        vec![],     // logger
        vec![0, 4], // cli -> api, logger
    ];

    let comps = tarjan_scc(&imports);
    println!("{} strongly connected groups:", comps.len());
    for comp in &comps {
        let names: Vec<&str> = comp.iter().map(|&m| modules[m]).collect();
        let kind = if names.len() > 1 { "cycle" } else { "single" };
        println!("  [{kind}] {}", names.join(", "));
    }

    let (id, dag) = condensation(&imports);
    println!("component of api: {}, edges out: {:?}", id[0], dag[id[0]]);
}
