//! Small, bounded lexical pass for the active buffer. All offsets are UTF-8 bytes.
use rune::{Span, oklch};
use std::path::Path;

pub fn language(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|v| v.to_str())
        .unwrap_or_default()
    {
        "rs" => "Rust",
        "ts" | "tsx" => "TypeScript",
        "js" | "jsx" | "mjs" | "cjs" => "JavaScript",
        "json" => "JSON",
        "toml" => "TOML",
        "py" => "Python",
        "md" => "Markdown",
        "css" => "CSS",
        "html" => "HTML",
        _ => "Text",
    }
}
pub fn spans(path: &Path, source: &str) -> Vec<Span> {
    let lang = language(path);
    if source.len() > 128 * 1024 || matches!(lang, "Text" | "Markdown" | "HTML" | "CSS") {
        return vec![];
    }
    let hash = matches!(lang, "Python" | "TOML");
    let mut spans = Vec::new();
    let mut i = 0;
    let b = source.as_bytes();
    while i < b.len() && spans.len() < 8192 {
        let start = i;
        let rest = &source[i..];
        let color = if (hash && rest.starts_with('#')) || (!hash && rest.starts_with("//")) {
            i += rest.find('\n').unwrap_or(rest.len());
            oklch(0.66, 0.03, 246.)
        } else if !hash && rest.starts_with("/*") {
            i += rest[2..].find("*/").map_or(rest.len(), |j| j + 4);
            oklch(0.66, 0.03, 246.)
        } else if matches!(b[i], b'"' | b'\'' | b'`')
            && !(lang == "Rust"
                && b[i] == b'\''
                && b.get(i + 1).is_some_and(u8::is_ascii_alphabetic)
                && b.get(i + 2) != Some(&b'\''))
        {
            let q = b[i];
            i += 1;
            while i < b.len() {
                let v = b[i];
                i += 1;
                if v == q || v == b'\n' {
                    break;
                }
                if v == b'\\' && i < b.len() {
                    i += 1
                }
            }
            oklch(0.83, 0.115, 157.)
        } else if b[i].is_ascii_digit() {
            i += 1;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1
            }
            oklch(0.84, 0.125, 71.)
        } else if b[i].is_ascii_alphabetic() || b[i] == b'_' {
            i += 1;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1
            }
            match &source[start..i] {
                "fn" | "let" | "pub" | "const" | "mut" | "use" | "impl" | "mod" | "as"
                | "match" | "if" | "else" | "for" | "while" | "loop" | "in" | "return" | "true"
                | "false" | "struct" | "enum" | "trait" | "self" | "async" | "await" | "move"
                | "dyn" | "break" | "continue" | "type" | "where" | "ref" | "class" | "import"
                | "export" | "function" | "def" | "from" | "var" | "default" | "new" | "null"
                | "None" | "True" | "False" | "try" | "catch" | "except" | "throw" | "yield"
                | "interface" | "switch" | "case" => oklch(0.78, 0.13, 306.),
                _ if matches!(b.get(i), Some(b'(' | b'!')) => oklch(0.80, 0.108, 233.),
                _ if b[start].is_ascii_uppercase() => oklch(0.83, 0.105, 189.),
                _ => continue,
            }
        } else {
            i += rest.chars().next().unwrap().len_utf8();
            continue;
        };
        spans.push(Span::new(start, i).color(color))
    }
    spans
}
#[test]
fn bilingual_and_incomplete_source() {
    let source = "fn سلام() { // می‌نویسم\nlet x = \"متن فارسی";
    assert_eq!(spans(Path::new("x.rs"), source).len(), 4);
    assert!(spans(Path::new("x.txt"), source).is_empty());
}
