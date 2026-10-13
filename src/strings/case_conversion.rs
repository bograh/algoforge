//! Case conversion between snake, kebab, camel, Pascal and title case.
//!
//! Every conversion goes through one tokenizer, [`split_words`], which turns
//! the input into lowercase words. It treats any non-alphanumeric character as
//! a separator and starts a new word at a case boundary: a lowercase letter
//! followed by an uppercase one (`fooBar`), or an uppercase letter that ends an
//! acronym (`HTTPRequest` splits before `R`). Each style is then just a
//! different way of joining the words.
//!
//! - Time: O(n) in the length of the input
//! - Space: O(n) for the word list and output
//! - Digits end a word, so an uppercase letter after one starts a new word
//!   (`version2Beta` gives `version2`, `beta`)

/// Splits text into lowercase words on separators and case boundaries.
///
/// # Examples
///
/// ```
/// use algoforge::strings::case_conversion::split_words;
///
/// assert_eq!(split_words("parseHTTPRequest"), ["parse", "http", "request"]);
/// ```
pub fn split_words(input: &str) -> Vec<String> {
    let chars: Vec<char> = input.chars().collect();
    let mut words = Vec::new();
    let mut current = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if !c.is_alphanumeric() {
            if !current.is_empty() {
                words.push(std::mem::take(&mut current));
            }
            continue;
        }
        if c.is_uppercase() && !current.is_empty() {
            // `fooBar` starts a word at `B`; `HTTPRequest` starts one at `R`.
            let prev_lower =
                i > 0 && (chars[i - 1].is_lowercase() || chars[i - 1].is_ascii_digit());
            let prev_upper = i > 0 && chars[i - 1].is_uppercase();
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_lowercase());
            if prev_lower || (prev_upper && next_lower) {
                words.push(std::mem::take(&mut current));
            }
        }
        current.extend(c.to_lowercase());
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

/// Converts text to `snake_case`.
///
/// # Examples
///
/// ```
/// use algoforge::strings::case_conversion::to_snake_case;
///
/// assert_eq!(to_snake_case("parseHTTPRequest"), "parse_http_request");
/// ```
pub fn to_snake_case(input: &str) -> String {
    split_words(input).join("_")
}

/// Converts text to `kebab-case`.
///
/// # Examples
///
/// ```
/// use algoforge::strings::case_conversion::to_kebab_case;
///
/// assert_eq!(to_kebab_case("some_var name"), "some-var-name");
/// ```
pub fn to_kebab_case(input: &str) -> String {
    split_words(input).join("-")
}

/// Converts text to `camelCase`.
///
/// # Examples
///
/// ```
/// use algoforge::strings::case_conversion::to_camel_case;
///
/// assert_eq!(to_camel_case("user_id-token"), "userIdToken");
/// ```
pub fn to_camel_case(input: &str) -> String {
    let mut out = String::new();
    for (i, word) in split_words(input).iter().enumerate() {
        if i == 0 {
            out.push_str(word);
        } else {
            out.push_str(&capitalize(word));
        }
    }
    out
}

/// Converts text to `PascalCase`.
///
/// # Examples
///
/// ```
/// use algoforge::strings::case_conversion::to_pascal_case;
///
/// assert_eq!(to_pascal_case("user_id-token"), "UserIdToken");
/// ```
pub fn to_pascal_case(input: &str) -> String {
    split_words(input).iter().map(|w| capitalize(w)).collect()
}

/// Converts text to `Title Case`, with each word capitalized and separated by spaces.
///
/// # Examples
///
/// ```
/// use algoforge::strings::case_conversion::to_title_case;
///
/// assert_eq!(to_title_case("the_quick-brown fox"), "The Quick Brown Fox");
/// ```
pub fn to_title_case(input: &str) -> String {
    split_words(input)
        .iter()
        .map(|w| capitalize(w))
        .collect::<Vec<_>>()
        .join(" ")
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_on_separators() {
        assert_eq!(
            split_words("  hello--world_now "),
            ["hello", "world", "now"]
        );
        assert!(split_words("").is_empty());
        assert!(split_words("---").is_empty());
    }

    #[test]
    fn splits_camel_and_acronyms() {
        assert_eq!(split_words("fooBar"), ["foo", "bar"]);
        assert_eq!(
            split_words("parseHTTPRequest"),
            ["parse", "http", "request"]
        );
        assert_eq!(split_words("XMLHttp"), ["xml", "http"]);
    }

    #[test]
    fn converts_to_snake_and_kebab() {
        assert_eq!(to_snake_case("Hello World"), "hello_world");
        assert_eq!(to_snake_case("parseHTTPRequest"), "parse_http_request");
        assert_eq!(to_kebab_case("some_var name"), "some-var-name");
    }

    #[test]
    fn converts_to_camel_and_pascal() {
        assert_eq!(to_camel_case("user_id-token"), "userIdToken");
        assert_eq!(to_pascal_case("user_id-token"), "UserIdToken");
        assert_eq!(to_camel_case(""), "");
        assert_eq!(to_pascal_case("ABC"), "Abc");
    }

    #[test]
    fn digit_then_capital_starts_word() {
        assert_eq!(to_snake_case("version2Beta"), "version2_beta");
    }

    #[test]
    fn converts_to_title_case() {
        assert_eq!(to_title_case("the_quick-brown fox"), "The Quick Brown Fox");
        assert_eq!(to_title_case("parseHTTPRequest"), "Parse Http Request");
        assert_eq!(to_title_case(""), "");
    }
}
