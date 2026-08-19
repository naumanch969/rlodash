#![allow(dead_code, clippy::all, non_snake_case)]

use lodash_core::Value;
use napi_derive::napi;
use std::collections::HashMap;

fn parse_json(s: &str) -> Value {
    match serde_json::from_str::<serde_json::Value>(s) {
        Ok(j) => json_to_value(&j),
        Err(_) => Value::Null,
    }
}

fn json_to_value(json: &serde_json::Value) -> Value {
    match json {
        serde_json::Value::Null => Value::Null,
        serde_json::Value::Bool(b) => Value::Bool(*b),
        serde_json::Value::Number(n) => {
            if n.is_f64() { Value::Number(n.as_f64().unwrap_or(0.0)) }
            else if n.is_i64() { Value::Number(n.as_i64().unwrap_or(0) as f64) }
            else { Value::Number(n.as_u64().unwrap_or(0) as f64) }
        }
        serde_json::Value::String(s) => Value::String(s.clone()),
        serde_json::Value::Array(arr) => Value::Array(arr.iter().map(json_to_value).collect()),
        serde_json::Value::Object(obj) => {
            let mut map = HashMap::new();
            for (k, v) in obj { map.insert(k.clone(), json_to_value(v)); }
            Value::Object(map)
        }
    }
}

fn to_json(val: &Value) -> String {
    serde_json::to_string(&value_to_json(val)).unwrap_or_default()
}

fn value_to_json(val: &Value) -> serde_json::Value {
    match val {
        Value::Undefined | Value::Symbol(_) | Value::Function | Value::RegExp(_, _)
        | Value::Date(_) | Value::Error(_) | Value::TypedArray(_, _) => serde_json::Value::Null,
        Value::Null => serde_json::Value::Null,
        Value::Bool(b) => serde_json::Value::Bool(*b),
        Value::Number(n) => serde_json::json!(n),
        Value::String(s) => serde_json::Value::String(s.clone()),
        Value::Array(arr) => serde_json::Value::Array(arr.iter().map(value_to_json).collect()),
        Value::Object(map) => serde_json::Value::Object(
            serde_json::Map::from_iter(map.iter().map(|(k, v)| (k.clone(), value_to_json(v))))
        ),
        Value::Map(entries) => serde_json::Value::Array(
            entries.iter().map(|(k, v)| serde_json::json!({"key": value_to_json(k), "value": value_to_json(v)})).collect()
        ),
        Value::Set(items) => serde_json::Value::Array(items.iter().map(value_to_json).collect()),
    }
}

macro_rules! arr_fn {
    ($name:ident, $core_fn:ident) => {
        #[napi]
        pub fn $name(input: String) -> napi::Result<String> {
            let val = parse_json(&input);
            let result = lodash_core::$core_fn(&val);
            Ok(to_json(&result))
        }
    };
}

macro_rules! bool_fn {
    ($name:ident, $core_fn:ident) => {
        #[napi]
        pub fn $name(val: String) -> napi::Result<bool> {
            Ok(lodash_core::$core_fn(&parse_json(&val)))
        }
    };
}

// === Array operations ===
arr_fn!(uniq, uniq);
arr_fn!(flatten, flatten);
arr_fn!(flatten_deep, flatten_deep);
arr_fn!(compact, compact);
arr_fn!(head, head);
arr_fn!(last, last);
arr_fn!(tail, tail);
arr_fn!(initial, initial);
arr_fn!(invert_fn, invert);
arr_fn!(clone_deep_fn, clone_deep);
arr_fn!(clone_fn, clone);
arr_fn!(unzip, unzip);

#[napi]
pub fn chunk(input: String, size: u32) -> napi::Result<String> {
    let val = parse_json(&input);
    Ok(to_json(&lodash_core::chunk(&val, Some(size as usize))))
}

#[napi]
pub fn flatten_depth(input: String, depth: u32) -> napi::Result<String> {
    let val = parse_json(&input);
    Ok(to_json(&lodash_core::flatten_depth(&val, depth as usize)))
}

#[napi]
pub fn nth(input: String, n: i32) -> napi::Result<String> {
    let val = parse_json(&input);
    Ok(to_json(&lodash_core::nth(&val, n as isize)))
}

#[napi]
pub fn slice_fn(input: String, start: i32, end: i32) -> napi::Result<String> {
    let val = parse_json(&input);
    let end_opt = if end < 0 { None } else { Some(end as isize) };
    Ok(to_json(&lodash_core::slice(&val, start as isize, end_opt)))
}

#[napi]
pub fn take(input: String, n: u32) -> napi::Result<String> {
    let val = parse_json(&input);
    Ok(to_json(&lodash_core::take(&val, Some(n as usize))))
}

#[napi]
pub fn take_right_fn(input: String, n: u32) -> napi::Result<String> {
    let val = parse_json(&input);
    Ok(to_json(&lodash_core::take_right(&val, Some(n as usize))))
}

#[napi]
pub fn drop_fn(input: String, n: u32) -> napi::Result<String> {
    let val = parse_json(&input);
    Ok(to_json(&lodash_core::drop(&val, Some(n as usize))))
}

#[napi]
pub fn drop_right_fn(input: String, n: u32) -> napi::Result<String> {
    let val = parse_json(&input);
    Ok(to_json(&lodash_core::drop_right(&val, Some(n as usize))))
}

#[napi]
pub fn sort_by_fn(input: String) -> napi::Result<String> {
    let val = parse_json(&input);
    Ok(to_json(&lodash_core::sort_by(&val, |item: &Value| item.clone())))
}

#[napi]
pub fn sorted_index_fn(input: String, value: String) -> napi::Result<u32> {
    let val = parse_json(&input);
    let target = parse_json(&value);
    Ok(lodash_core::sorted_index(&val, &target) as u32)
}

#[napi]
pub fn sorted_last_index_fn(input: String, value: String) -> napi::Result<u32> {
    let val = parse_json(&input);
    let target = parse_json(&value);
    Ok(lodash_core::sorted_last_index(&val, &target) as u32)
}

#[napi]
pub fn sorted_uniq_fn(input: String) -> napi::Result<String> {
    let val = parse_json(&input);
    Ok(to_json(&lodash_core::sorted_uniq(&val)))
}

#[napi]
pub fn zip_object_fn(props: String, values: String) -> napi::Result<String> {
    let p = parse_json(&props);
    let v = parse_json(&values);
    Ok(to_json(&lodash_core::zip_object(&p, &v)))
}

#[napi]
pub fn from_pairs_fn(pairs: String) -> napi::Result<String> {
    let val = parse_json(&pairs);
    Ok(to_json(&lodash_core::from_pairs(&val)))
}

#[napi]
pub fn difference_fn(input: String, values: String) -> napi::Result<String> {
    let val = parse_json(&input);
    let vals = parse_json(&values);
    let parsed = match vals { Value::Array(a) => a, _ => vec![vals] };
    Ok(to_json(&lodash_core::difference(&val, &parsed)))
}

#[napi]
pub fn union_fn(input: String, arrays: String) -> napi::Result<String> {
    let val = parse_json(&input);
    let vals = parse_json(&arrays);
    let parsed = match vals { Value::Array(a) => a, _ => vec![vals] };
    let all: Vec<Value> = std::iter::once(val).chain(parsed).collect();
    Ok(to_json(&lodash_core::union(&all)))
}

#[napi]
pub fn intersection_fn(input: String, arrays: String) -> napi::Result<String> {
    let val = parse_json(&input);
    let vals = parse_json(&arrays);
    let parsed = match vals { Value::Array(a) => a, _ => vec![vals] };
    let all: Vec<Value> = std::iter::once(val).chain(parsed).collect();
    Ok(to_json(&lodash_core::intersection(&all)))
}

#[napi]
pub fn xor_fn(input: String, arrays: String) -> napi::Result<String> {
    let val = parse_json(&input);
    let vals = parse_json(&arrays);
    let parsed = match vals { Value::Array(a) => a, _ => vec![vals] };
    let all: Vec<Value> = std::iter::once(val).chain(parsed).collect();
    Ok(to_json(&lodash_core::xor(&all)))
}

#[napi]
pub fn without_fn(input: String, values: String) -> napi::Result<String> {
    let val = parse_json(&input);
    let vals = parse_json(&values);
    let parsed = match vals { Value::Array(a) => a, _ => vec![vals] };
    Ok(to_json(&lodash_core::without(&val, &parsed)))
}

// === Object operations ===
#[napi]
pub fn keys_fn(obj: String) -> napi::Result<String> {
    let val = parse_json(&obj);
    let result = lodash_core::keys(&val);
    Ok(serde_json::to_string(&value_to_json(&result)).unwrap_or_default())
}

#[napi]
pub fn get_fn(obj: String, path: String) -> napi::Result<String> {
    let val = parse_json(&obj);
    Ok(to_json(&lodash_core::get(&val, &path, Value::Undefined)))
}

#[napi]
pub fn set_fn(obj: String, path: String, value: String) -> napi::Result<String> {
    let val = parse_json(&obj);
    let v = parse_json(&value);
    Ok(to_json(&lodash_core::set(&val, &path, v)))
}

#[napi]
pub fn has_fn(obj: String, path: String) -> napi::Result<bool> {
    let val = parse_json(&obj);
    Ok(lodash_core::has(&val, &path))
}

#[napi]
pub fn pick_fn(obj: String, paths: Vec<String>) -> napi::Result<String> {
    let val = parse_json(&obj);
    let p: Vec<&str> = paths.iter().map(|s| s.as_str()).collect();
    Ok(to_json(&lodash_core::pick(&val, &p)))
}

#[napi]
pub fn omit_fn(obj: String, paths: Vec<String>) -> napi::Result<String> {
    let val = parse_json(&obj);
    let p: Vec<&str> = paths.iter().map(|s| s.as_str()).collect();
    Ok(to_json(&lodash_core::omit(&val, &p)))
}

#[napi]
pub fn merge_fn(obj: String, sources: Vec<String>) -> napi::Result<String> {
    let val = parse_json(&obj);
    let mut result = lodash_core::clone_deep(&val);
    for source in &sources {
        let src = parse_json(source);
        lodash_core::merge(&mut result, std::slice::from_ref(&src));
    }
    Ok(to_json(&result))
}

#[napi]
pub fn assign_fn(obj: String, sources: Vec<String>) -> napi::Result<String> {
    let val = parse_json(&obj);
    let mut result = val;
    for source in &sources {
        let src = parse_json(source);
        lodash_core::assign(&mut result, std::slice::from_ref(&src));
    }
    Ok(to_json(&result))
}

// === Equality ===
#[napi]
pub fn is_equal(a: String, b: String) -> napi::Result<bool> {
    Ok(lodash_core::is_equal(&parse_json(&a), &parse_json(&b)))
}

#[napi]
pub fn is_match(object: String, source: String) -> napi::Result<bool> {
    Ok(lodash_core::is_match(&parse_json(&object), &parse_json(&source)))
}

// === Type checking ===
bool_fn!(is_array, is_array);
bool_fn!(is_boolean, is_boolean);
bool_fn!(is_date, is_date);
bool_fn!(is_empty, is_empty);
bool_fn!(is_error, is_error);
bool_fn!(is_function, is_function);
bool_fn!(is_integer, is_integer);
bool_fn!(is_map, is_map);
bool_fn!(is_nan, is_nan);
bool_fn!(is_null, is_null);
bool_fn!(is_number, is_number);
bool_fn!(is_object, is_object);
bool_fn!(is_object_like, is_object_like_fn);
bool_fn!(is_plain_object, is_plain_object);
bool_fn!(is_reg_exp, is_reg_exp);
bool_fn!(is_set, is_set);
bool_fn!(is_string, is_string);
bool_fn!(is_symbol, is_symbol);
bool_fn!(is_typed_array, is_typed_array);
bool_fn!(is_undefined, is_undefined);
bool_fn!(is_weak_map, is_weak_map);
bool_fn!(is_weak_set, is_weak_set);
bool_fn!(is_safe_integer, is_safe_integer);
bool_fn!(is_finite, is_finite);
bool_fn!(is_arguments, is_arguments);
bool_fn!(is_array_like, is_array_like);
bool_fn!(is_array_like_object, is_array_like_object);
bool_fn!(is_nil, is_nil);
