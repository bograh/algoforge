//! Full text justification into fixed-width lines.

/// Packs words greedily into lines of exactly `width` characters, padding
/// gaps so both margins align. Returns `None` if a word is wider than `width`.
pub fn text_justify<S: AsRef<str>>(words: &[S], width: usize) -> Option<Vec<String>> {
    let mut lines = Vec::new();
    let mut start = 0;
    while start < words.len() {
        // Grow the line while the words plus single spaces still fit.
        let mut end = start;
        let mut letters = 0;
        while end < words.len() {
            let w = words[end].as_ref().chars().count();
            let needed = letters + w + (end - start);
            if needed > width {
                break;
            }
            letters += w;
            end += 1;
        }
        if end == start {
            return None;
        }
        let is_last = end == words.len();
        lines.push(render_line(&words[start..end], width, is_last));
        start = end;
    }
    Some(lines)
}

fn render_line<S: AsRef<str>>(words: &[S], width: usize, is_last: bool) -> String {
    let letters: usize = words.iter().map(|w| w.as_ref().chars().count()).sum();
    let mut out = String::with_capacity(width);
    if is_last || words.len() == 1 {
        for (i, w) in words.iter().enumerate() {
            if i > 0 {
                out.push(' ');
            }
            out.push_str(w.as_ref());
        }
        let used = letters + words.len() - 1;
        out.push_str(&" ".repeat(width - used));
        return out;
    }
    let gaps = words.len() - 1;
    let spaces = width - letters;
    let (base, extra) = (spaces / gaps, spaces % gaps);
    for (i, w) in words.iter().enumerate() {
        out.push_str(w.as_ref());
        if i < gaps {
            out.push_str(&" ".repeat(base + usize::from(i < extra)));
        }
    }
    out
}
