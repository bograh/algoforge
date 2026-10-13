use algoforge::collections::sparse_vector::SparseVector;

fn main() {
    // Bag-of-words counts over a 10,000-word vocabulary, where most words are absent.
    let doc_a = SparseVector::from_entries(10_000, [(12, 3), (407, 1), (9_001, 2)]).unwrap();
    let doc_b = SparseVector::from_entries(10_000, [(407, 4), (5_000, 2), (9_001, 5)]).unwrap();

    println!(
        "dimension {}, non-zero entries in a: {}",
        doc_a.len(),
        doc_a.nnz()
    );
    println!("dot product a.b: {:?}", doc_a.dot(&doc_b));

    if let Some(sum) = doc_a.add(&doc_b) {
        println!("sum has {} non-zero entries:", sum.nnz());
        for (index, value) in sum.iter() {
            println!("  word {index:>5}: {value}");
        }
    }
}
