use algoforge::strings::case_conversion::{
    split_words, to_camel_case, to_kebab_case, to_pascal_case, to_snake_case, to_title_case,
};

fn main() {
    let names = [
        "parseHTTPRequest",
        "user_id-token",
        "XMLHttpRequest",
        "version2Beta",
    ];
    for name in names {
        println!("{name}");
        println!("  words:  {:?}", split_words(name));
        println!("  snake:  {}", to_snake_case(name));
        println!("  kebab:  {}", to_kebab_case(name));
        println!("  camel:  {}", to_camel_case(name));
        println!("  pascal: {}", to_pascal_case(name));
        println!("  title:  {}", to_title_case(name));
    }
}
