//! Reading `filter[...]` values handed to spatie-laravel-query-builder callbacks.

use serde_json::Value;

/// A filter value as trimmed text, or `None` when blank. The query builder
/// turns `true` and `false` into booleans, so those are read back as text.
pub fn text(value: &Value) -> Option<String> {
    let text = match value {
        Value::String(text) => text.trim().to_owned(),
        Value::Bool(flag) => flag.to_string(),
        Value::Number(number) => number.to_string(),
        _ => return None,
    };
    (!text.is_empty()).then_some(text)
}

/// A filter value as a list: `filter[tag]=a,b` arrives as an array.
pub fn texts(value: &Value) -> Vec<String> {
    match value {
        Value::Array(values) => values.iter().filter_map(text).collect(),
        value => text(value).into_iter().collect(),
    }
}

/// Unknown filters or sorts, and malformed query strings, are the client's mistake.
pub fn bad_request(error: spatie_query_builder::Error) -> laravel::Error {
    laravel::Error::new(400, error)
}
