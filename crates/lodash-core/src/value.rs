/**
 * Rust Lodash - Core Value Type System
 *
 * Mirrors JavaScript's dynamic typing with a Rust enum.
 * Used as the foundation for all lodash operations.
 */
use std::collections::HashMap;
use serde::Serialize;
use std::fmt;

/// The unique sentinel value used to represent "undefined" hash entries.
/// In JS, `Object.create(null)` doesn't have `.hasOwnProperty`, but we use
/// a special string marker to distinguish "key exists but value is undefined"
/// from "key doesn't exist" in our HashMap-based Hash implementation.
pub const HASH_UNDEFINED: &str = "__lodash_hash_undefined__";

/// Maximum safe integer in JavaScript (2^53 - 1).
pub const MAX_SAFE_INTEGER: i64 = 9007199254740991;

/// Maximum array length (unsigned 32-bit integer max).
pub const MAX_ARRAY_LENGTH: u32 = 4294967295;
pub const MAX_ARRAY_INDEX: u32 = MAX_ARRAY_LENGTH - 1;
pub const HALF_MAX_ARRAY_LENGTH: u32 = MAX_ARRAY_LENGTH / 2;

/// Size threshold for large array optimizations.
pub const LARGE_ARRAY_SIZE: usize = 200;

/// Maximum memoize cache size.
pub const MAX_MEMOIZE_SIZE: usize = 500;

/// Error message for expected functions.
pub const FUNC_ERROR_TEXT: &str = "Expected a function";

/// The internal argument placeholder.
pub const PLACEHOLDER: &str = "__lodash_placeholder__";

/// Bitmask flags for cloning.
/// CLONE_DEEP_FLAG = 1
/// CLONE_FLAT_FLAG = 2
/// CLONE_SYMBOLS_FLAG = 4
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CloneFlags(pub u8);
impl CloneFlags {
    pub const DEEP: Self = Self(1);
    pub const FLAT: Self = Self(2);
    pub const SYMBOLS: Self = Self(4);
}

/// Bitmask flags for comparisons.
/// COMPARE_PARTIAL_FLAG = 1
/// COMPARE_UNORDERED_FLAG = 2
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompareFlags(pub u8);
impl CompareFlags {
    pub const PARTIAL: Self = Self(1);
    pub const UNORDERED: Self = Self(2);
}

/// Bitmask flags for function wrapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WrapFlags(pub u16);
impl WrapFlags {
    pub const BIND: Self = Self(1);
    pub const BIND_KEY: Self = Self(2);
    pub const CURRY_BOUND: Self = Self(4);
    pub const CURRY: Self = Self(8);
    pub const CURRY_RIGHT: Self = Self(16);
    pub const PARTIAL: Self = Self(32);
    pub const PARTIAL_RIGHT: Self = Self(64);
    pub const ARY: Self = Self(128);
    pub const REARG: Self = Self(256);
    pub const FLIP: Self = Self(512);
}

/// Lazy evaluation flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LazyFlags(pub u8);
impl LazyFlags {
    pub const FILTER: Self = Self(1);
    pub const MAP: Self = Self(2);
    pub const WHILE: Self = Self(3);
}

/// Sentinel key used to detect "hot" functions — functions called frequently
/// within a short time span. Used to optimize dispatch.
pub const HOT_COUNT: usize = 800;
pub const HOT_SPAN: u64 = 16; // milliseconds

/// The `Value` enum is the canonical representation of any JavaScript value
/// that flows through lodash. It mirrors JS semantics as closely as possible.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub enum Value {
    /// JS `undefined`
    Undefined,
    /// JS `null`
    Null,
    /// JS `boolean`
    Bool(bool),
    /// JS `number`. We use f64 because JS numbers are IEEE 754 doubles.
    /// NaN, Infinity, -Infinity are representable.
    Number(f64),
    /// JS `string` (always valid UTF-8 in Rust)
    String(String),
    /// JS `Array` — we use Vec instead of a growable array
    Array(Vec<Value>),
    /// JS plain `Object` — HashMap keyed on string
    Object(HashMap<String, Value>),
    /// JS `Symbol` — represented by a unique internal ID.
    /// Symbols are opaque in JS; we only need identity comparison.
    Symbol(u64),
    /// JS `Map` — ordered key-value store. Keys can be any Value.
    /// We use Vec for insertion-order preservation (matching JS Map semantics).
    Map(Vec<(Value, Value)>),
    /// JS `Set` — ordered unique values. Preserves insertion order.
    Set(Vec<Value>),
    /// JS `Buffer` / `Uint8Array` or other typed arrays
    TypedArray(String, Vec<u8>),
    Date(f64),
    RegExp(String, String),
    Error(String),
    /// Used internally only for stubs like `_.identity`.
    Function,
}

impl Value {
    /// Returns true if this value is "array-like" — has a numeric `length`
    /// property and indexed access (Arrays, strings, arguments objects).
    /// Mirrors lodash's `isArrayLike`.
    pub fn is_array_like(&self) -> bool {
        match self {
            Value::Array(_) | Value::String(_) => true,
            Value::TypedArray(_, _) => true,
            _ => false,
        }
    }

    /// Returns true if this value is "object-like" — not null, not undefined,
    /// and typeof is 'object' or 'function'.
    /// Mirrors lodash's `isObjectLike`.
    pub fn is_object_like(&self) -> bool {
        matches!(
            self,
            Value::Object(_)
                | Value::Array(_)
                | Value::Map(_)
                | Value::Set(_)
                | Value::TypedArray(_, _)
                | Value::Date(_)
                | Value::RegExp(_, _)
                | Value::Error(_)
        )
    }

    /// Returns true if this is a plain object ({...} or Object.create(null)).
    /// Mirrors lodash's `isPlainObject`.
    pub fn is_plain_object(&self) -> bool {
        matches!(self, Value::Object(_))
    }

    /// Returns true if this is an empty value.
    /// Mirrors lodash's `isEmpty`.
    pub fn is_empty(&self) -> bool {
        match self {
            Value::Undefined | Value::Null => true,
            Value::Array(a) => a.is_empty(),
            Value::String(s) => s.is_empty(),
            Value::Object(o) => o.is_empty(),
            Value::Map(m) => m.is_empty(),
            Value::Set(s) => s.is_empty(),
            Value::TypedArray(_, b) => b.is_empty(),
            _ => false,
        }
    }

    /// Get the length of an array-like value.
    pub fn length(&self) -> usize {
        match self {
            Value::Array(a) => a.len(),
            Value::String(s) => s.chars().count(),
            Value::TypedArray(_, b) => b.len(),
            _ => 0,
        }
    }

    /// Get a numeric key from the value (for indexed access).
    pub fn get_index(&self, index: usize) -> Option<&Value> {
        match self {
            Value::Array(a) => a.get(index),
            _ => None,
        }
    }

    /// Safely get a key from an object, returning Undefined if not present.
    pub fn get_key(&self, key: &str) -> Value {
        match self {
            Value::Object(o) => o.get(key).cloned().unwrap_or(Value::Undefined),
            Value::Map(m) => {
                for (k, v) in m {
                    if let Value::String(s) = k {
                        if s == key {
                            return v.clone();
                        }
                    }
                }
                Value::Undefined
            }
            _ => Value::Undefined,
        }
    }

    /// Check for prototype pollution keys — used in merge/set/etc.
    pub fn is_dangerous_key(key: &str) -> bool {
        key == "__proto__" || key == "constructor" || key == "constructor.prototype"
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Undefined => write!(f, "undefined"),
            Value::Null => write!(f, "null"),
            Value::Bool(b) => write!(f, "{}", b),
            Value::Number(n) => {
                if n.is_nan() {
                    write!(f, "NaN")
                } else if *n == f64::INFINITY {
                    write!(f, "Infinity")
                } else if *n == f64::NEG_INFINITY {
                    write!(f, "-Infinity")
                } else {
                    write!(f, "{}", n)
                }
            }
            Value::String(s) => write!(f, "\"{}\"", s),
            Value::Array(a) => {
                write!(f, "[")?;
                for (i, v) in a.iter().enumerate() {
                    if i > 0 {
                        write!(f, ",")?;
                    }
                    write!(f, "{}", v)?;
                }
                write!(f, "]")
            }
            Value::Object(o) => {
                write!(f, "{{")?;
                for (i, (k, v)) in o.iter().enumerate() {
                    if i > 0 {
                        write!(f, ",")?;
                    }
                    write!(f, "\"{}\":{}", k, v)?;
                }
                write!(f, "}}")
            }
            Value::Symbol(id) => write!(f, "Symbol({})", id),
            Value::Map(m) => {
                write!(f, "Map({{")?;
                for (i, (k, v)) in m.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{} => {}", k, v)?;
                }
                write!(f, "}})")
            }
            Value::Set(s) => {
                write!(f, "Set({{")?;
                for (i, v) in s.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", v)?;
                }
                write!(f, "}})")
            }
            Value::TypedArray(name, data) => {
                write!(f, "{}([", name)?;
                for (i, b) in data.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", b)?;
                }
                write!(f, "])")
            }
            Value::Date(ms) => write!(f, "Date({})", ms),
            Value::RegExp(src, flags) => write!(f, "/{}/{}", src, flags),
            Value::Error(msg) => write!(f, "Error({:?})", msg),
            Value::Function => write!(f, "[Function: internal]"),
        }
    }
}

/// Convenience constructors for common Value variants.
impl Value {
    pub fn undefined() -> Self {
        Value::Undefined
    }
    pub fn null() -> Self {
        Value::Null
    }
    pub fn bool(b: bool) -> Self {
        Value::Bool(b)
    }
    pub fn num(n: f64) -> Self {
        Value::Number(n)
    }
    pub fn int(n: i64) -> Self {
        Value::Number(n as f64)
    }
    pub fn float(n: f64) -> Self {
        Value::Number(n)
    }
    pub fn str(s: &str) -> Self {
        Value::String(s.to_string())
    }
    pub fn arr(v: Vec<Value>) -> Self {
        Value::Array(v)
    }
    pub fn obj() -> Self {
        Value::Object(HashMap::new())
    }
    pub fn symbol() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(1);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        Value::Symbol(id)
    }
    pub fn map() -> Self {
        Value::Map(Vec::new())
    }
    pub fn set() -> Self {
        Value::Set(Vec::new())
    }
}
