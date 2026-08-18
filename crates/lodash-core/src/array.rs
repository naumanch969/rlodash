// Array methods
use super::cache::SetCache;
use super::value::*;
use std::collections::HashMap;

fn value_to_key(value: &Value) -> String {
    match value {
        Value::String(s) => format!("s:{}", s),
        Value::Number(n) => if n.is_nan() {"n:NaN".to_string()} else if *n == f64::INFINITY {"n:Infinity".to_string()} else if *n == f64::NEG_INFINITY {"n:-Infinity".to_string()} else {format!("n:{}", n)},
        Value::Bool(b) => format!("b:{}", b), Value::Null => "null".to_string(), Value::Undefined => "undefined".to_string(), Value::Symbol(id) => format!("sym:{}", id),
        _ => { use std::collections::hash_map::DefaultHasher; use std::hash::{Hash, Hasher}; let mut h = DefaultHasher::new(); format!("{:?}", value).hash(&mut h); format!("h:{}", h.finish()) }
    }
}

pub fn chunk(array: &Value, size: Option<usize>) -> Value {
    let arr = match array { Value::Array(a) => a, _ => return Value::Array(Vec::new()) };
    if arr.is_empty() { return Value::Array(Vec::new()); }
    let size = size.unwrap_or(1).max(1); let len = arr.len();
    let mut result = Vec::with_capacity((len + size - 1) / size);
    let mut i = 0;
    while i < len { let end = (i + size).min(len); result.push(Value::Array(arr[i..end].to_vec())); i = end; }
    Value::Array(result)
}

pub fn compact(array: &Value) -> Value {
    let arr = match array { Value::Array(a) => a, _ => return Value::Array(Vec::new()) };
    let mut result = Vec::with_capacity(arr.len());
    for val in arr { if !is_falsey(val) { result.push(val.clone()); } }
    Value::Array(result)
}

fn is_falsey(value: &Value) -> bool {
    match value { Value::Undefined | Value::Null => true, Value::Bool(false) => true, Value::Number(n) => n.is_nan() || *n == 0.0, Value::String(s) => s.is_empty(), _ => false }
}

pub fn uniq(array: &Value) -> Value {
    match array {
        Value::Array(arr) => { let mut seen: HashMap<String, bool> = HashMap::new(); let mut result = Vec::with_capacity(arr.len());
            for item in arr { let key = value_to_key(item); if !seen.contains_key(&key) { seen.insert(key, true); result.push(item.clone()); } }
            Value::Array(result) }
        _ => Value::Array(Vec::new()),
    }
}

pub fn uniq_with(array: &Value, comparator: fn(&Value, &Value) -> bool) -> Value {
    match array { Value::Array(arr) => { let mut result = Vec::with_capacity(arr.len()); for item in arr { if !result.iter().any(|r| comparator(r, item)) { result.push(item.clone()); } } Value::Array(result) } _ => Value::Array(Vec::new()) }
}

pub fn xor(arrays: &[Value]) -> Value {
    let mut combined: Vec<Value> = Vec::new();
    for arr in arrays { if let Value::Array(a) = arr { combined.extend(a.iter().cloned()); } }
    let mut counts: HashMap<String, (Value, usize)> = HashMap::new();
    for item in &combined { let key = value_to_key(item); if let Some((_, count)) = counts.get_mut(&key) { *count += 1; } else { counts.insert(key, (item.clone(), 1)); } }
    Value::Array(counts.into_iter().filter_map(|(_, (val, count))| if count % 2 == 1 { Some(val) } else { None }).collect())
}

pub fn difference(array: &Value, values: &[Value]) -> Value {
    match array { Value::Array(arr) => {
        let excluded: SetCache = SetCache::new(Some(values.iter().flat_map(|v| match v { Value::Array(a) => a.iter().cloned().collect::<Vec<_>>(), _ => vec![v.clone()] }).collect()));
        Value::Array(arr.iter().filter(|item| !excluded.has(item)).cloned().collect())
    } _ => Value::Array(Vec::new()) }
}

pub fn union(arrays: &[Value]) -> Value {
    let mut seen: HashMap<String, bool> = HashMap::new(); let mut result = Vec::new();
    for arr in arrays { if let Value::Array(a) = arr { for item in a { let key = value_to_key(item); if !seen.contains_key(&key) { seen.insert(key, true); result.push(item.clone()); } } } else { let key = value_to_key(arr); if !seen.contains_key(&key) { seen.insert(key, true); result.push(arr.clone()); } } }
    Value::Array(result)
}

pub fn intersection(arrays: &[Value]) -> Value {
    if arrays.is_empty() { return Value::Array(Vec::new()); }
    let first = match &arrays[0] { Value::Array(a) => a, _ => return Value::Array(Vec::new()) };
    let mut result = Vec::new(); let mut seen: HashMap<String, bool> = HashMap::new();
    for item in first { let key = value_to_key(item); if seen.contains_key(&key) { continue; } seen.insert(key.clone(), true);
        let in_all = arrays[1..].iter().all(|other| if let Value::Array(a) = other { a.iter().any(|i| value_to_key(i) == key) } else { false });
        if in_all { result.push(item.clone()); } }
    Value::Array(result)
}

pub fn flatten(array: &Value) -> Value { flatten_depth(array, 1) }
pub fn flatten_deep(array: &Value) -> Value { flatten_depth(array, usize::MAX) }
pub fn flatten_depth(array: &Value, depth: usize) -> Value {
    let arr = match array { Value::Array(a) => a, _ => return Value::Array(vec![array.clone()]) };
    let mut result = Vec::with_capacity(arr.len()); flatten_into(arr, depth, &mut result); Value::Array(result)
}
fn flatten_into(arr: &[Value], depth: usize, result: &mut Vec<Value>) {
    if depth == 0 { result.extend(arr.iter().cloned()); return; }
    for item in arr { if let Value::Array(sub) = item { flatten_into(sub, depth - 1, result); } else { result.push(item.clone()); } }
}

pub fn head(array: &Value) -> Value { match array { Value::Array(a) => a.first().cloned().unwrap_or(Value::Undefined), _ => Value::Undefined } }
pub fn last(array: &Value) -> Value { match array { Value::Array(a) => a.last().cloned().unwrap_or(Value::Undefined), _ => Value::Undefined } }
pub fn tail(array: &Value) -> Value { match array { Value::Array(a) => if a.len() <= 1 { Value::Array(Vec::new()) } else { Value::Array(a[1..].to_vec()) }, _ => Value::Array(Vec::new()) } }
pub fn initial(array: &Value) -> Value { match array { Value::Array(a) => if a.is_empty() { Value::Array(Vec::new()) } else { Value::Array(a[..a.len() - 1].to_vec()) }, _ => Value::Array(Vec::new()) } }

pub fn nth(array: &Value, n: isize) -> Value {
    match array { Value::Array(a) => { let len = a.len() as isize; if len == 0 { return Value::Undefined; } let idx = if n < 0 { (len + n).max(0) as usize } else { n as usize }; a.get(idx).cloned().unwrap_or(Value::Undefined) } _ => Value::Undefined }
}

pub fn slice(array: &Value, start: isize, end: Option<isize>) -> Value {
    match array { Value::Array(arr) => { let len = arr.len() as isize; if len == 0 { return Value::Array(Vec::new()); } let s = if start < 0 { (len + start).max(0) } else { start.min(len) }; let e = end.unwrap_or(len); let e = if e < 0 { (len + e).max(0) } else { e.min(len) }; let s = s.max(0) as usize; let e = e.max(0) as usize; if s >= e { return Value::Array(Vec::new()); } Value::Array(arr[s..e].to_vec()) } _ => Value::Array(Vec::new()) }
}

pub fn take(array: &Value, n: Option<usize>) -> Value { let n = n.unwrap_or(1); match array { Value::Array(arr) => { let take_n = n.min(arr.len()); Value::Array(arr[..take_n].to_vec()) } _ => Value::Array(Vec::new()) } }
pub fn take_right(array: &Value, n: Option<usize>) -> Value { let n = n.unwrap_or(1); match array { Value::Array(arr) => { let len = arr.len(); let take_n = n.min(len); Value::Array(arr[len - take_n..].to_vec()) } _ => Value::Array(Vec::new()) } }
pub fn drop(array: &Value, n: Option<usize>) -> Value { let n = n.unwrap_or(1); match array { Value::Array(arr) => { let drop_n = n.min(arr.len()); Value::Array(arr[drop_n..].to_vec()) } _ => Value::Array(Vec::new()) } }
pub fn drop_right(array: &Value, n: Option<usize>) -> Value { let n = n.unwrap_or(1); match array { Value::Array(arr) => { let drop_n = n.min(arr.len()); Value::Array(arr[..arr.len() - drop_n].to_vec()) } _ => Value::Array(Vec::new()) } }
pub fn drop_while(array: &Value, pred: fn(&Value) -> bool) -> Value { match array { Value::Array(arr) => { let mut start = 0; while start < arr.len() && pred(&arr[start]) { start += 1; } Value::Array(arr[start..].to_vec()) } _ => Value::Array(Vec::new()) } }
pub fn drop_right_while(array: &Value, pred: fn(&Value) -> bool) -> Value { match array { Value::Array(arr) => { let mut end = arr.len(); while end > 0 && pred(&arr[end - 1]) { end -= 1; } Value::Array(arr[..end].to_vec()) } _ => Value::Array(Vec::new()) } }

fn compare_values(a: &Value, b: &Value) -> std::cmp::Ordering {
    match (a, b) { (Value::Number(x), Value::Number(y)) => x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal), (Value::String(x), Value::String(y)) => x.cmp(y), (Value::Bool(x), Value::Bool(y)) => x.cmp(y), _ => std::cmp::Ordering::Equal }
}

pub fn sort_by(array: &Value, iteratee: fn(&Value) -> Value) -> Value {
    match array { Value::Array(arr) => { let mut indexed: Vec<(Value, Value)> = arr.iter().map(|item| (iteratee(item), item.clone())).collect(); indexed.sort_by(|a, b| compare_values(&a.0, &b.0)); Value::Array(indexed.into_iter().map(|(_, v)| v).collect()) } _ => Value::Array(Vec::new()) }
}

pub fn sorted_index(array: &Value, value: &Value) -> usize {
    match array { Value::Array(arr) => { let mut lo = 0usize; let mut hi = arr.len(); while lo < hi { let mid = lo + ((hi - lo) >> 1); if compare_values(&arr[mid], value) == std::cmp::Ordering::Less { lo = mid + 1; } else { hi = mid; } } lo } _ => 0 }
}

pub fn sorted_last_index(array: &Value, value: &Value) -> usize {
    match array { Value::Array(arr) => { let mut lo = 0usize; let mut hi = arr.len(); while lo < hi { let mid = lo + ((hi - lo) >> 1); let cmp = compare_values(&arr[mid], value); if cmp == std::cmp::Ordering::Less || cmp == std::cmp::Ordering::Equal { lo = mid + 1; } else { hi = mid; } } lo } _ => 0 }
}

pub fn sorted_uniq(array: &Value) -> Value {
    match array { Value::Array(arr) => if arr.is_empty() { Value::Array(Vec::new()) } else { let mut result = vec![arr[0].clone()]; for i in 1..arr.len() { if compare_values(&arr[i], &arr[i - 1]) != std::cmp::Ordering::Equal { result.push(arr[i].clone()); } } Value::Array(result) }, _ => Value::Array(Vec::new()) }
}

pub fn unzip(array: &Value) -> Value {
    match array { Value::Array(arr) => { if arr.is_empty() { return Value::Array(Vec::new()); } let max_len = arr.iter().map(|sub| match sub { Value::Array(a) => a.len(), _ => 0 }).max().unwrap_or(0); let mut result = Vec::with_capacity(max_len); for i in 0..max_len { let mut group = Vec::with_capacity(arr.len()); for sub in arr { match sub { Value::Array(a) => group.push(a.get(i).cloned().unwrap_or(Value::Undefined)), _ => group.push(Value::Undefined) } } result.push(Value::Array(group)); } Value::Array(result) } _ => Value::Array(Vec::new()) }
}

pub fn zip(arrays: &[Value]) -> Value {
    if arrays.is_empty() { return Value::Array(Vec::new()); } let max_len = arrays.iter().map(|a| match a { Value::Array(arr) => arr.len(), _ => 0 }).max().unwrap_or(0); let mut result = Vec::with_capacity(max_len);
    for i in 0..max_len { let mut group = Vec::with_capacity(arrays.len()); for arr in arrays { match arr { Value::Array(a) => group.push(a.get(i).cloned().unwrap_or(Value::Undefined)), _ => group.push(Value::Undefined) } } result.push(Value::Array(group)); }
    Value::Array(result)
}

pub fn zip_object(props: &Value, values: &Value) -> Value {
    let mut obj = std::collections::HashMap::new(); let props_arr = match props { Value::Array(a) => a, _ => return Value::Object(obj) }; let values_arr = match values { Value::Array(a) => a, _ => return Value::Object(obj) }; let len = props_arr.len().min(values_arr.len());
    for i in 0..len { let key = match &props_arr[i] { Value::String(s) => s.clone(), _ => format!("{}", props_arr[i]) }; obj.insert(key, values_arr[i].clone()); }
    Value::Object(obj)
}

pub fn from_pairs(pairs: &Value) -> Value {
    let mut obj = std::collections::HashMap::new(); if let Value::Array(arr) = pairs { for pair in arr { if let Value::Array(pair_arr) = pair { if pair_arr.len() >= 2 { let key = match &pair_arr[0] { Value::String(s) => s.clone(), _ => format!("{}", pair_arr[0]) }; obj.insert(key, pair_arr[1].clone()); } } } }
    Value::Object(obj)
}
