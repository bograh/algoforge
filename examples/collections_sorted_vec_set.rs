use algoforge::collections::sorted_vec_set::SortedVecSet;

fn main() {
    let mut team: SortedVecSet<&str> = ["maria", "li", "omar"].into_iter().collect();
    println!("team: {:?}", team.iter().collect::<Vec<_>>());
    println!("adding li again: {}", team.insert("li"));
    println!("adding ana: {}", team.insert("ana"));

    let on_call: SortedVecSet<&str> = ["li", "zoe", "omar"].into_iter().collect();
    println!("on call and in team: {:?}", team.intersection(&on_call));
    println!("in team only: {:?}", team.difference(&on_call));
    println!("everyone: {:?}", team.union(&on_call));
}
