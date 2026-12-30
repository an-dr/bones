//! Values the game sets, and how documents refer to them.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// A value the game sets by name and a document binds to.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Value {
    /// A number; shown without a fraction when it is whole.
    Number(f64),
    /// Text.
    Text(String),
    /// A bool.
    Bool(bool),
    /// Records a `list` repeats over.
    List(Vec<Record>),
}

/// One entry of a list value: named fields.
pub type Record = BTreeMap<String, Value>;

/// Builds a record from `(field, value)` pairs.
pub fn record<K: Into<String>>(fields: impl IntoIterator<Item = (K, Value)>) -> Record {
    fields
        .into_iter()
        .map(|(key, value)| (key.into(), value))
        .collect()
}

impl Value {
    fn as_number(&self) -> f64 {
        match self {
            Value::Number(number) => *number,
            Value::Bool(flag) => f64::from(u8::from(*flag)),
            Value::Text(text) => text.trim().parse().unwrap_or(0.0),
            Value::List(items) => items.len() as f64,
        }
    }

    fn as_bool(&self) -> bool {
        match self {
            Value::Bool(flag) => *flag,
            Value::Number(number) => *number != 0.0,
            Value::Text(text) => !text.is_empty(),
            Value::List(items) => !items.is_empty(),
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Number(number) if number.fract() == 0.0 && number.abs() < 1e15 => {
                write!(f, "{}", *number as i64)
            }
            Value::Number(number) => write!(f, "{number}"),
            Value::Text(text) => f.write_str(text),
            Value::Bool(flag) => write!(f, "{flag}"),
            Value::List(items) => write!(f, "{}", items.len()),
        }
    }
}

macro_rules! number_from {
    ($($ty:ty),*) => {
        $( impl From<$ty> for Value { fn from(value: $ty) -> Self { Value::Number(value as f64) } } )*
    };
}
number_from!(i8, i16, i32, i64, u8, u16, u32, u64, usize, f32, f64);

impl From<bool> for Value {
    fn from(value: bool) -> Self {
        Value::Bool(value)
    }
}

impl From<&str> for Value {
    fn from(value: &str) -> Self {
        Value::Text(value.to_owned())
    }
}

impl From<String> for Value {
    fn from(value: String) -> Self {
        Value::Text(value)
    }
}

impl From<Vec<Record>> for Value {
    fn from(value: Vec<Record>) -> Self {
        Value::List(value)
    }
}

/// Where binding names are looked up: the game's values, plus the current
/// record inside a `list` template.
pub(crate) struct Scope<'a> {
    pub values: &'a BTreeMap<String, Value>,
    pub item: Option<(usize, &'a Record)>,
    /// The owner's strings in the current language, for `{@key}`.
    pub strings: &'a BTreeMap<String, String>,
}

impl Scope<'_> {
    fn lookup(&self, name: &str, missing: &mut BTreeSet<String>) -> Option<Value> {
        if let Some((index, record)) = self.item {
            if name == "index" {
                return Some(Value::from(index));
            }
            if let Some(field) = name.strip_prefix("item.") {
                return match record.get(field) {
                    Some(value) => Some(value.clone()),
                    None => {
                        missing.insert(name.to_owned());
                        None
                    }
                };
            }
        }
        match self.values.get(name) {
            Some(value) => Some(value.clone()),
            None => {
                missing.insert(name.to_owned());
                None
            }
        }
    }

    pub fn number(&self, name: &str, missing: &mut BTreeSet<String>) -> f64 {
        self.lookup(name, missing).map_or(0.0, |v| v.as_number())
    }

    pub fn bool(&self, name: &str, missing: &mut BTreeSet<String>) -> bool {
        self.lookup(name, missing).is_some_and(|v| v.as_bool())
    }

    pub fn list(&self, name: &str, missing: &mut BTreeSet<String>) -> Vec<Record> {
        match self.lookup(name, missing) {
            Some(Value::List(items)) => items,
            _ => Vec::new(),
        }
    }

    /// Replaces every `{name}` in `template` with its value, and `{@key}`
    /// with the string of that key; `{{` and `}}` are literal braces. An
    /// unset name inserts nothing, and a missing string inserts its key.
    pub fn interpolate(&self, template: &str, missing: &mut BTreeSet<String>) -> String {
        self.expand(template, true, missing)
    }

    fn expand(&self, template: &str, strings: bool, missing: &mut BTreeSet<String>) -> String {
        let mut out = String::with_capacity(template.len());
        let mut chars = template.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '{' if chars.peek() == Some(&'{') => {
                    chars.next();
                    out.push('{');
                }
                '}' if chars.peek() == Some(&'}') => {
                    chars.next();
                    out.push('}');
                }
                '{' => {
                    let mut name = String::new();
                    let mut closed = false;
                    for c in chars.by_ref() {
                        if c == '}' {
                            closed = true;
                            break;
                        }
                        name.push(c);
                    }
                    if closed {
                        let name = name.trim();
                        match name.strip_prefix('@') {
                            // A string may hold bindings, but no strings.
                            Some(key) if strings => match self.strings.get(key) {
                                Some(text) => out.push_str(&self.expand(text, false, missing)),
                                None => {
                                    missing.insert(name.to_owned());
                                    out.push_str(key);
                                }
                            },
                            _ => {
                                if let Some(value) = self.lookup(name, missing) {
                                    out.push_str(&value.to_string());
                                }
                            }
                        }
                    } else {
                        out.push('{');
                        out.push_str(&name);
                    }
                }
                c => out.push(c),
            }
        }
        out
    }
}
