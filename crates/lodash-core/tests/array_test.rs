use lodash_core::*;

#[test]
fn test_chunk() {
    let arr = Value::arr(vec![Value::int(1), Value::int(2), Value::int(3), Value::int(4)]);
    assert_eq!(
        chunk(&arr, Some(2)),
        Value::arr(vec![
            Value::arr(vec![Value::int(1), Value::int(2)]),
            Value::arr(vec![Value::int(3), Value::int(4)]),
        ])
    );
}

#[test]
fn test_compact() {
    let arr = Value::arr(vec![
        Value::int(1),
        Value::Bool(false),
        Value::int(2),
        Value::Null,
        Value::Undefined,
        Value::str("a"),
        Value::num(0.0),
        Value::num(f64::NAN),
    ]);
    assert_eq!(
        compact(&arr),
        Value::arr(vec![Value::int(1), Value::int(2), Value::str("a")])
    );
}

#[test]
fn test_uniq() {
    let arr = Value::arr(vec![
        Value::int(1),
        Value::int(2),
        Value::int(1),
        Value::int(3),
        Value::int(2),
        Value::int(4),
    ]);
    assert_eq!(
        uniq(&arr),
        Value::arr(vec![Value::int(1), Value::int(2), Value::int(3), Value::int(4)])
    );
}

#[test]
fn test_difference() {
    let a = Value::arr(vec![Value::int(2), Value::int(1)]);
    let b = Value::arr(vec![Value::int(2)]);
    assert_eq!(difference(&a, &[b]), Value::arr(vec![Value::int(1)]));
}

#[test]
fn test_union() {
    let a = Value::arr(vec![Value::int(1), Value::int(2)]);
    let b = Value::arr(vec![Value::int(2), Value::int(3)]);
    assert_eq!(
        union(&[a, b]),
        Value::arr(vec![Value::int(1), Value::int(2), Value::int(3)])
    );
}

#[test]
fn test_intersection() {
    let a = Value::arr(vec![Value::int(1), Value::int(2), Value::int(3)]);
    let b = Value::arr(vec![Value::int(2), Value::int(3), Value::int(4)]);
    assert_eq!(
        intersection(&[a, b]),
        Value::arr(vec![Value::int(2), Value::int(3)])
    );
}

#[test]
fn test_flatten() {
    let arr = Value::arr(vec![Value::int(1), Value::arr(vec![Value::int(2)])]);
    assert_eq!(
        flatten(&arr),
        Value::arr(vec![Value::int(1), Value::int(2)])
    );
}

#[test]
fn test_head_last_tail() {
    let arr = Value::arr(vec![Value::int(1), Value::int(2), Value::int(3)]);
    assert_eq!(head(&arr), Value::int(1));
    assert_eq!(last(&arr), Value::int(3));
    assert_eq!(tail(&arr), Value::arr(vec![Value::int(2), Value::int(3)]));
    assert_eq!(initial(&arr), Value::arr(vec![Value::int(1), Value::int(2)]));
}

#[test]
fn test_nth() {
    let arr = Value::arr(vec![Value::int(1), Value::int(2), Value::int(3)]);
    assert_eq!(nth(&arr, 0), Value::int(1));
    assert_eq!(nth(&arr, -1), Value::int(3));
}

#[test]
fn test_slice() {
    let arr = Value::arr(vec![Value::int(1), Value::int(2), Value::int(3), Value::int(4)]);
    assert_eq!(slice(&arr, 1, Some(3)), Value::arr(vec![Value::int(2), Value::int(3)]));
}

#[test]
fn test_unzip() {
    let input = Value::arr(vec![
        Value::arr(vec![Value::str("a"), Value::str("b")]),
        Value::arr(vec![Value::str("c"), Value::str("d")]),
    ]);
    assert_eq!(
        unzip(&input),
        Value::arr(vec![
            Value::arr(vec![Value::str("a"), Value::str("c")]),
            Value::arr(vec![Value::str("b"), Value::str("d")]),
        ])
    );
}
