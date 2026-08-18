// Array methods - mirrors lodash's array.* functions
// Performance-critical - implemented iteratively where possible

use super::cache::SetCache;
use super::value::*;
use std::collections::HashMap;

/// Creates chunks of `size` from `array`.
/// Mirrors `_.chunk`.
pub fn chunk(array: &Value, size: Option<usize>) -> Value {
    let arr = match array {
        Value::Array(a) => a,
        _ => return Value::Array(Vec::new()),
    };

    if arr.is_empty() {
        return Value::Array(Vec::new());
    }

    let size = size.unwrap_or(1).max(1);
    let len = arr.len();
    let mut result = Vec::with_capacity((len + size - 1) / size);

    let mut i = 0;
    while i < len {
        let end = (i + size).min(len);
        result.push(Value::Array(arr[i..end].to_vec()));
        i = end;
    }

    Value::Array(result)
}

/// Creates an array with all falsey values removed.
/// Mirrors `_.compact`.
pub fn compact(array: &Value) -> Value {
    let arr = match array {
        Value::Array(a) => a,
        _ => return Value::Array(Vec::new()),
    };

    let mut result = Vec::with_capacity(arr.len());
    for val in arr {
        if !is_falsey(val) {
            result.push(val.clone());
        }
    }

    Value::Array(result)
}

fn is_falsey(value: &Value) -> bool {
    match value {
        Value::Undefined | Value::Null => true,
        Value::Bool(false) => true,
        Value::Number(n) => n.is_nan() || *n == 0.0,
        Value::String(s) => s.is_empty(),
        _ => false,
    }
}

fn value_to_key(value: &Value) -> String {
    match value {
        Value::String(s) => format!("s:{}", s),
        Value::Number(n) => {
            if n.is_nan() {
                "n:NaN".to_string()
            } else if *n == f64::INFINITY {
                "n:Infinity".to_string()
            } else if *n == f64::NEG_INFINITY {
                "n:-Infinity".to_string()
            } else {
                format!("n:{}", n)
            }
        }
        Value::Bool(b) => format!("b:{}", b),
        Value::Null => "null".to_string(),
        Value::Undefined => "undefined".to_string(),
        Value::Symbol(id) => format!("sym:{}", id),
        _ => {
            use std::collections::hash_map::DefaultHasher;
            use std::hash::{Hash, Hasher};
            let mut hasher = DefaultHasher::new();
            format!("{:?}", value).hash(&mut hasher);
            format!("h:{}", hasher.finish())
        }
    }
}

/// Mirrors `_.uniq`.
pub fn uniq(array: &Value) -> Value {
    match array {
        Value::Array(arr) => {
            let mut seen: HashMap<String, bool> = HashMap::new();
            let mut result = Vec::with_capacity(arr.len());
            for item in arr {
                let key = value_to_key(item);
                if !seen.contains_key(&key) {
                    seen.insert(key, true);
                    result.push(item.clone());
                }
            }
            Value::Array(result)
        }
        _ => Value::Array(Vec::new()),
    }
}

/// Mirrors `_.uniqWith`.
pub fn uniq_with(array: &Value, comparator: fn(&Value, &Value) -> bool) -> Value {
    match array {
        Value::Array(arr) => {
            let mut result = Vec::with_capacity(arr.len());
            for item in arr {
                if !result.iter().any(|r| comparator(r, item)) {
                    result.push(item.clone());
                }
            }
            Value::Array(result)
        }
        _ => Value::Array(Vec::new()),
    }
}

/// Mirrors `_.xor`.
pub fn xor(arrays: &[Value]) -> Value {
    let mut combined: Vec<Value> = Vec::new();
    for arr in arrays {
        if let Value::Array(a) = arr {
            combined.extend(a.iter().cloned());
        }
    }

    let mut counts: HashMap<String, (Value, usize)> = HashMap::new();
    for item in &combined {
        let key = value_to_key(item);
        if let Some((_, count)) = counts.get_mut(&key) {
            *count += 1;
        } else {
            counts.insert(key, (item.clone(), 1));
        }
    }

    let result: Vec<Value> = counts
        .into_iter()
        .filter_map(|(_, (val, count))| if count % 2 == 1 { Some(val) } else { None })
        .collect();

    Value::Array(result)
}

/// Mirrors `_.difference`.
pub fn difference(array: &Value, values: &[Value]) -> Value {
    match array {
        Value::Array(arr) => {
            let mut excluded: SetCache = SetCache::new(Some(
                values
                    .iter()
                    .flat_map(|v| match v {
                        Value::Array(a) => a.iter().cloned().collect::<Vec<_>>(),
                        _ => vec![v.clone()],
                    })
                    .collect(),
            ));

            let result: Vec<Value> = arr
                .iter()
                .filter(|item| !excluded.has(item))
                .cloned()
                .collect();

            Value::Array(result)
        }
        _ => Value::Array(Vec::new()),
    }
}

/// Mirrors `_.union`.
pub fn union(arrays: &[Value]) -> Value {
    let mut seen: HashMap<String, bool> = HashMap::new();
    let mut result = Vec::new();

    for arr in arrays {
        if let Value::Array(a) = arr {
            for item in a {
                let key = value_to_key(item);
                if !seen.contains_key(&key) {
                    seen.insert(key, true);
                    result.push(item.clone());
                }
            }
        } else {
            let key = value_to_key(arr);
            if !seen.contains_key(&key) {
                seen.insert(key, true);
                result.push(arr.clone());
            }
        }
    }

    Value::Array(result)
}

/// Mirrors `_.intersection`.
pub fn intersection(arrays: &[Value]) -> Value {
    if arrays.is_empty() {
        return Value::Array(Vec::new());
    }

    let first = match &arrays[0] {
        Value::Array(a) => a,
        _ => return Value::Array(Vec::new()),
    };

    let mut result = Vec::new();
    let mut seen: HashMap<String, bool> = HashMap::new();

    for item in first {
        let key = value_to_key(item);
        if seen.contains_key(&key) {
            continue;
        }
        seen.insert(key.clone(), true);

        let in_all = arrays[1..].iter().all(|other| {
            if let Value::Array(a) = other {
                a.iter().any(|i| value_to_key(i) == key)
            } else {
                false
            }
        });

        if in_all {
            result.push(item.clone());
        }
    }

    Value::Array(result)
}
