use lodash_core::*;
use std::time::Instant;

fn rand_f64() -> f64 {
    (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos() % 1000) as f64 / 1000.0
}

fn main() {
    let n = 1_000_000;
    let data: Vec<Value> = (0..n).map(|i| Value::int((i % 7) as i64)).collect();

    println!("=== Rust lodash benchmark (release, 1M elements) ===\n");

    let start = Instant::now();
    let result = uniq(&Value::Array(data.clone()));
    let elapsed = start.elapsed();
    println!("Rust uniq: {:.2}ms ({} unique)",
        elapsed.as_secs_f64() * 1000.0,
        match &result { Value::Array(a) => a.len(), _ => 0 });

    let start = Instant::now();
    let result = chunk(&Value::Array(data.clone()), Some(10));
    let elapsed = start.elapsed();
    println!("Rust chunk: {:.2}ms ({} chunks)",
        elapsed.as_secs_f64() * 1000.0,
        match &result { Value::Array(a) => a.len(), _ => 0 });

    let nested: Vec<Value> = (0..10000)
        .map(|i| Value::Array(vec![Value::int(i as i64), Value::int((i + 1) as i64)]))
        .collect();
    let start = Instant::now();
    let result = flatten(&Value::Array(nested));
    let elapsed = start.elapsed();
    println!("Rust flatten: {:.2}ms ({} elements)",
        elapsed.as_secs_f64() * 1000.0,
        match &result { Value::Array(a) => a.len(), _ => 0 });

    let mut obj_a = std::collections::HashMap::new();
    let mut obj_b = std::collections::HashMap::new();
    for i in 0..5000 {
        let mut na = std::collections::HashMap::new();
        let mut nv = std::collections::HashMap::new();
        nv.insert("value".to_string(), Value::int(i as i64));
        na.insert("nested".to_string(), Value::Object(nv));
        obj_a.insert(format!("key_{}", i), Value::Object(na));

        let mut nb = std::collections::HashMap::new();
        let mut nv2 = std::collections::HashMap::new();
        nv2.insert("value".to_string(), Value::int(i as i64));
        nb.insert("nested".to_string(), Value::Object(nv2));
        obj_b.insert(format!("key_{}", i), Value::Object(nb));
    }
    let start = Instant::now();
    let _ = is_equal(&Value::Object(obj_a), &Value::Object(obj_b));
    let elapsed = start.elapsed();
    println!("Rust is_equal (5k nested): {:.2}ms", elapsed.as_secs_f64() * 1000.0);

    let unsorted: Vec<Value> = (0..100000).map(|_| Value::num(rand_f64())).collect();
    let start = Instant::now();
    let _ = sort_by(&Value::Array(unsorted), |v| v.clone());
    let elapsed = start.elapsed();
    println!("Rust sort_by (100k): {:.2}ms", elapsed.as_secs_f64() * 1000.0);

    println!("\n=== Complete ===");
}
