use lodash_core::*;
use std::collections::HashMap;

fn make_obj(key: &str, val: Value) -> Value {
    let mut o = HashMap::new();
    o.insert(key.to_string(), val);
    Value::Object(o)
}

#[test]
fn test_is_array() {
    assert!(is_array(&Value::arr(vec![Value::int(1)])));
    assert!(!is_array(&Value::int(1)));
    assert!(!is_array(&Value::Null));
}

#[test]
fn test_is_equal_numbers() {
    assert!(is_equal(&Value::num(1.0), &Value::num(1.0)));
    assert!(!is_equal(&Value::num(1.0), &Value::num(2.0)));
    assert!(is_equal(&Value::num(f64::NAN), &Value::num(f64::NAN)));
}

#[test]
fn test_is_equal_arrays() {
    assert!(is_equal(
        &Value::arr(vec![Value::int(1), Value::int(2)]),
        &Value::arr(vec![Value::int(1), Value::int(2)]),
    ));
    assert!(!is_equal(
        &Value::arr(vec![Value::int(1), Value::int(2)]),
        &Value::arr(vec![Value::int(1), Value::int(3)]),
    ));
}

#[test]
fn test_is_equal_objects() {
    let mut a = HashMap::new();
    a.insert("x".to_string(), Value::int(1));
    let mut b = HashMap::new();
    b.insert("x".to_string(), Value::int(1));

    let obj_a = Value::Object(a);
    let obj_b = Value::Object(b);
    assert!(is_equal(&obj_a, &obj_b));
}

#[test]
fn test_is_match() {
    let mut obj = HashMap::new();
    obj.insert("a".to_string(), Value::int(1));
    obj.insert("b".to_string(), Value::int(2));
    let obj_val = Value::Object(obj);

    let mut src = HashMap::new();
    src.insert("a".to_string(), Value::int(1));
    let src_val = Value::Object(src);

    assert!(is_match(&obj_val, &src_val));
}

#[test]
fn test_is_nan() {
    assert!(is_nan(&Value::num(f64::NAN)));
    assert!(!is_nan(&Value::num(1.0)));
    assert!(!is_nan(&Value::int(1)));
}

#[test]
fn test_is_length() {
    assert!(is_length(&Value::int(0)));
    assert!(is_length(&Value::int(100)));
    assert!(!is_length(&Value::num(-1.0)));
    assert!(!is_length(&Value::num(1.5)));
}
