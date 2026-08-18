// Type detection functions — mirrors lodash's is* family

use super::cache;
use super::value::*;

/// Mirrors `_.isArguments`.
pub fn is_arguments(value: &Value) -> bool {
    if let Value::Object(o) = value {
        o.contains_key("callee") && o.contains_key("length")
    } else {
        false
    }
}

/// Mirrors `_.isArray`.
pub fn is_array(value: &Value) -> bool {
    matches!(value, Value::Array(_))
}

/// Mirrors `_.isArrayBuffer`.
pub fn is_array_buffer(value: &Value) -> bool {
    matches!(value, Value::TypedArray(name, _) if name == "ArrayBuffer")
}

/// Mirrors `_.isArrayLike`.
pub fn is_array_like(value: &Value) -> bool {
    if matches!(value, Value::Function) {
        return false;
    }
    value.is_array_like() && value.length() <= MAX_ARRAY_INDEX as usize
}

/// Mirrors `_.isArrayLikeObject`.
pub fn is_array_like_object(value: &Value) -> bool {
    is_array_like(value) && value.is_object_like()
}

/// Mirrors `_.isBoolean`.
pub fn is_boolean(value: &Value) -> bool {
    matches!(value, Value::Bool(_))
}

/// Mirrors `_.isBuffer`.
pub fn is_buffer(value: &Value) -> bool {
    matches!(value, Value::TypedArray(name, _) if name == "Buffer")
}

/// Mirrors `_.isDate`.
pub fn is_date(value: &Value) -> bool {
    matches!(value, Value::Date(_))
}

/// Mirrors `_.isElement`.
pub fn is_element(value: &Value) -> bool {
    match value {
        Value::Object(o) => {
            if let Some(Value::Number(n)) = o.get("nodeType") {
                if *n == 1.0 {
                    return true;
                }
            }
            o.contains_key("tagName")
        }
        _ => false,
    }
}

/// Mirrors `_.isEmpty`.
pub fn is_empty(value: &Value) -> bool {
    if matches!(value, Value::Undefined | Value::Null) {
        return true;
    }
    value.is_empty()
}

/// Mirrors `_.isEqual`.
pub fn is_equal(a: &Value, b: &Value) -> bool {
    let mut stack = cache::Stack::new();
    is_equal_with(a, b, None, CompareFlags(0), &mut stack)
}

/// Mirrors `_.isEqualWith`.
pub fn is_equal_with(
    a: &Value,
    b: &Value,
    customizer: Option<&Customizer>,
    flags: CompareFlags,
    stack: &mut cache::Stack,
) -> bool {
    if std::ptr::eq(a, b) {
        return true;
    }
    if a == b {
        return true;
    }

    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            if x.is_nan() && y.is_nan() {
                return true;
            }
            return x == y;
        }
        (Value::Undefined, Value::Undefined) => return true,
        (Value::Null, Value::Null) => return true,
        (Value::Bool(x), Value::Bool(y)) => return x == y,
        (Value::String(x), Value::String(y)) => return x == y,
        _ => {}
    }

    if let Some(c) = customizer {
        if let Some(result) = c(a, b) {
            return result;
        }
    }

    match (a, b) {
        (Value::Array(arr_a), Value::Array(arr_b)) => {
            if arr_a.len() != arr_b.len() {
                return false;
            }
            if !cache::stack_contains(stack, a, b) {
                cache::stack_push(stack, a, b);
                for (va, vb) in arr_a.iter().zip(arr_b.iter()) {
                    if !is_equal_with(va, vb, customizer, flags, stack) {
                        return false;
                    }
                }
            }
            true
        }
        (Value::Object(obj_a), Value::Object(obj_b)) => {
            if obj_a.len() != obj_b.len() {
                return false;
            }
            if !cache::stack_contains(stack, a, b) {
                cache::stack_push(stack, a, b);
                let keys_a: Vec<_> = obj_a.keys().collect();
                for key in &keys_a {
                    if !obj_b.contains_key(key.as_str()) {
                        return false;
                    }
                    let a_val = &obj_a[key.as_str()];
                    let b_val = &obj_b[key.as_str()];
                    if !is_equal_with(a_val, b_val, customizer, flags, stack) {
                        return false;
                    }
                }
            }
            true
        }
        (Value::Map(map_a), Value::Map(map_b)) => map_a.len() == map_b.len(),
        (Value::Set(set_a), Value::Set(set_b)) => set_a.len() == set_b.len(),
        (Value::Date(d1), Value::Date(d2)) => d1 == d2,
        (Value::RegExp(s1, f1), Value::RegExp(s2, f2)) => s1 == s2 && f1 == f2,
        _ => false,
    }
}

/// Mirrors `_.isError`.
pub fn is_error(value: &Value) -> bool {
    matches!(value, Value::Error(_))
}

/// Mirrors `_.isFinite`.
pub fn is_finite(value: &Value) -> bool {
    matches!(value, Value::Number(n) if n.is_finite() && !n.is_nan())
}

/// Mirrors `_.isFunction`.
pub fn is_function(value: &Value) -> bool {
    matches!(value, Value::Function)
}

/// Mirrors `_.isInteger`.
pub fn is_integer(value: &Value) -> bool {
    matches!(value, Value::Number(n) if n.fract() == 0.0 && n.is_finite())
}

/// Mirrors `_.isLength`.
pub fn is_length(value: &Value) -> bool {
    matches!(
        value,
        Value::Number(n) if *n >= 0.0 && *n <= MAX_SAFE_INTEGER as f64 && n.fract() == 0.0
    )
}

/// Mirrors `_.isMap`.
pub fn is_map(value: &Value) -> bool {
    matches!(value, Value::Map(_))
}

/// Mirrors `_.isMatch`.
pub fn is_match(object: &Value, source: &Value) -> bool {
    is_match_with(object, source, None)
}

/// Mirrors `_.isMatchWith`.
pub fn is_match_with(object: &Value, source: &Value, customizer: Option<&Customizer>) -> bool {
    match (object, source) {
        (Value::Object(obj), Value::Object(src)) => {
            let mut stack = cache::Stack::new();
            for (key, src_val) in src.iter() {
                if !obj.contains_key(key.as_str()) {
                    return false;
                }
                let obj_val = &obj[key.as_str()];
                if let Some(c) = customizer {
                    if let Some(result) = c(obj_val, src_val) {
                        if !result {
                            return false;
                        }
                        continue;
                    }
                }
                if !is_equal_with(
                    obj_val,
                    src_val,
                    customizer,
                    CompareFlags::PARTIAL,
                    &mut stack,
                ) {
                    return false;
                }
            }
            true
        }
        _ => false,
    }
}

/// Mirrors `_.isNaN`.
pub fn is_nan(value: &Value) -> bool {
    matches!(value, Value::Number(n) if n.is_nan())
}

/// Mirrors `_.isNative`.
pub fn is_native(value: &Value) -> bool {
    matches!(value, Value::Function)
}

/// Mirrors `_.isNull`.
pub fn is_null(value: &Value) -> bool {
    matches!(value, Value::Null)
}

/// Mirrors `_.isNil`.
pub fn is_nil(value: &Value) -> bool {
    matches!(value, Value::Null | Value::Undefined)
}

/// Mirrors `_.isNumber`.
pub fn is_number(value: &Value) -> bool {
    matches!(value, Value::Number(_))
}

/// Mirrors `_.isObject`.
pub fn is_object(value: &Value) -> bool {
    value.is_object_like() || matches!(value, Value::Function)
}

/// Mirrors `_.isObjectLike`.
pub fn is_object_like_fn(value: &Value) -> bool {
    value.is_object_like()
}

/// Mirrors `_.isPlainObject`.
pub fn is_plain_object(value: &Value) -> bool {
    value.is_plain_object()
}

/// Mirrors `_.isRegExp`.
pub fn is_reg_exp(value: &Value) -> bool {
    matches!(value, Value::RegExp(_, _))
}

/// Mirrors `_.isSafeInteger`.
pub fn is_safe_integer(value: &Value) -> bool {
    matches!(
        value,
        Value::Number(n) if is_integer(value) && n.abs() <= MAX_SAFE_INTEGER as f64
    )
}

/// Mirrors `_.isSet`.
pub fn is_set(value: &Value) -> bool {
    matches!(value, Value::Set(_))
}

/// Mirrors `_.isString`.
pub fn is_string(value: &Value) -> bool {
    matches!(value, Value::String(_))
}

/// Mirrors `_.isSymbol`.
pub fn is_symbol(value: &Value) -> bool {
    matches!(value, Value::Symbol(_))
}

/// Mirrors `_.isTypedArray`.
pub fn is_typed_array(value: &Value) -> bool {
    matches!(value, Value::TypedArray(_, _))
}

/// Mirrors `_.isUndefined`.
pub fn is_undefined(value: &Value) -> bool {
    matches!(value, Value::Undefined)
}

/// Mirrors `_.isWeakMap`.
pub fn is_weak_map(_value: &Value) -> bool {
    false
}

/// Mirrors `_.isWeakSet`.
pub fn is_weak_set(_value: &Value) -> bool {
    false
}

/// Mirrors `_.lt`.
pub fn lt(value: &Value, other: &Value) -> Option<bool> {
    match (value, other) {
        (Value::Number(a), Value::Number(b)) => Some(a < b),
        _ => None,
    }
}

/// Mirrors `_.lte`.
pub fn lte(value: &Value, other: &Value) -> Option<bool> {
    match (value, other) {
        (Value::Number(a), Value::Number(b)) => Some(a <= b),
        _ => None,
    }
}

/// Mirrors `_.gt`.
pub fn gt(value: &Value, other: &Value) -> Option<bool> {
    match (value, other) {
        (Value::Number(a), Value::Number(b)) => Some(a > b),
        _ => None,
    }
}

/// Mirrors `_.gte`.
pub fn gte(value: &Value, other: &Value) -> Option<bool> {
    match (value, other) {
        (Value::Number(a), Value::Number(b)) => Some(a >= b),
        _ => None,
    }
}

/// Customizer type for deep comparisons.
pub type Customizer = fn(&Value, &Value) -> Option<bool>;
