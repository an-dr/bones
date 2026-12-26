//! The paths a source file names inside its own crate, read from its tokens:
//! a syntax tree would leave out what stands inside a macro call.

use proc_macro2::{Delimiter, TokenStream, TokenTree};

use crate::Result;

/// Each `crate::`, `self::`, or `super::` path in `text`, resolved from the
/// crate root, with its line. `text` is the file of `module`. `crate as name`
/// counts as the whole crate, because paths through `name` are not followed.
pub fn named_in(module: &[String], text: &str) -> Result<Vec<(usize, Vec<String>)>> {
    let tokens: TokenStream = text
        .parse()
        .map_err(|error: proc_macro2::LexError| error.to_string())?;
    let mut named = Vec::new();
    scan(tokens, module, &mut named);
    Ok(named)
}

fn scan(tokens: TokenStream, module: &[String], named: &mut Vec<(usize, Vec<String>)>) {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    let mut at = 0;
    while at < tokens.len() {
        // `mod name { … }`: its `super` is this module.
        if let (Some("mod"), Some(name), Some(TokenTree::Group(body))) = (
            ident(tokens.get(at)).as_deref(),
            ident(tokens.get(at + 1)),
            tokens.get(at + 2),
        ) {
            let inner = [module, &[name]].concat();
            scan(body.stream(), &inner, named);
            at += 3;
            continue;
        }
        if ident(tokens.get(at)).as_deref() == Some("crate")
            && ident(tokens.get(at + 1)).as_deref() == Some("as")
        {
            named.push((tokens[at].span().start().line, Vec::new()));
        }
        // These keywords only ever start a path, so what stands before one
        // does not matter: `field: crate::x` has a colon there too.
        if separator(&tokens, at + 1) {
            let start = match ident(tokens.get(at)).as_deref() {
                Some("crate") => Some(Vec::new()),
                Some("self") => Some(module.to_vec()),
                Some("super") => Some(parent(module)),
                _ => None,
            };
            if let Some(start) = start {
                let line = tokens[at].span().start().line;
                at = follow(&tokens, at + 3, start, line, named);
                continue;
            }
        }
        if let TokenTree::Group(group) = &tokens[at] {
            scan(group.stream(), module, named);
        }
        at += 1;
    }
}

/// Reads the rest of a path from `at`, just after a `::`, and records it;
/// a `{…}` list records one path for each entry. Returns where it ends.
fn follow(
    tokens: &[TokenTree],
    mut at: usize,
    mut path: Vec<String>,
    line: usize,
    named: &mut Vec<(usize, Vec<String>)>,
) -> usize {
    loop {
        match tokens.get(at) {
            Some(TokenTree::Group(list)) if list.delimiter() == Delimiter::Brace => {
                let entries: Vec<TokenTree> = list.stream().into_iter().collect();
                for entry in entries.split(|token| is_punct(Some(token), ',')) {
                    if !entry.is_empty() {
                        let line = entry[0].span().start().line;
                        follow(entry, 0, path.clone(), line, named);
                    }
                }
                return at + 1;
            }
            Some(TokenTree::Ident(name)) => {
                match name.to_string().as_str() {
                    "super" => path = parent(&path),
                    "self" => {}
                    name => path.push(name.to_string()),
                }
                if separator(tokens, at + 1) {
                    at += 3;
                } else {
                    named.push((line, path));
                    return at + 1;
                }
            }
            // `*`, or the `<` of generic arguments.
            _ => {
                named.push((line, path));
                return at;
            }
        }
    }
}

fn parent(module: &[String]) -> Vec<String> {
    module[..module.len().saturating_sub(1)].to_vec()
}

/// Whether `::` stands at `at`.
fn separator(tokens: &[TokenTree], at: usize) -> bool {
    is_colon(tokens.get(at)) && is_colon(tokens.get(at + 1))
}

fn is_colon(token: Option<&TokenTree>) -> bool {
    is_punct(token, ':')
}

fn is_punct(token: Option<&TokenTree>, expected: char) -> bool {
    matches!(token, Some(TokenTree::Punct(punct)) if punct.as_char() == expected)
}

fn ident(token: Option<&TokenTree>) -> Option<String> {
    match token {
        Some(TokenTree::Ident(ident)) => Some(ident.to_string()),
        _ => None,
    }
}
