// Internal cache structures ported from lodash
// Hash -> ListCache -> MapCache -> SetCache -> Stack

use std::collections::HashMap;

use super::value::Value;

/// Hash is lodash's internal hashmap implementation.
#[derive(Clone, Debug)]
pub struct Hash {
    data: HashMap<String, Value>,
}

impl Hash {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    pub fn from_entries(entries: Vec<(String, Value)>) -> Self {
        let mut data = HashMap::with_capacity(entries.len());
        for (k, v) in entries {
            data.insert(k, v);
        }
        Self { data }
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.data.get(key)
    }

    pub fn set(&mut self, key: String, value: Value) -> &mut Self {
        self.data.insert(key, value);
        self
    }

    pub fn has(&self, key: &str) -> bool {
        self.data.contains_key(key)
    }

    pub fn delete(&mut self, key: &str) -> bool {
        self.data.remove(key).is_some()
    }

    pub fn clear(&mut self) {
        self.data.clear();
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

impl Default for Hash {
    fn default() -> Self {
        Self::new()
    }
}

/// ListCache: For small collections, lodash uses a simple array-based
/// linear search for cache locality.
#[derive(Clone, Debug)]
pub struct ListCache {
    entries: Vec<(String, Value)>,
}

impl ListCache {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn from_entries(entries: Vec<(String, Value)>) -> Self {
        Self { entries }
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        for (k, v) in &self.entries {
            if k == key {
                return Some(v);
            }
        }
        None
    }

    pub fn set(&mut self, key: String, value: Value) -> &mut Self {
        for entry in &mut self.entries {
            if entry.0 == key {
                entry.1 = value;
                return self;
            }
        }
        self.entries.push((key, value));
        self
    }

    pub fn has(&self, key: &str) -> bool {
        self.entries.iter().any(|(k, _)| k == key)
    }

    pub fn delete(&mut self, key: &str) -> bool {
        if let Some(pos) = self.entries.iter().position(|(k, _)| k == key) {
            self.entries.swap_remove(pos);
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl Default for ListCache {
    fn default() -> Self {
        Self::new()
    }
}

/// Switch threshold for MapCache (matches lodash's 64-entry threshold).
const MAP_CACHE_THRESHOLD: usize = 64;

/// MapCache: Switches between ListCache (small) and Hash (large).
#[derive(Clone, Debug)]
pub enum MapCacheInner {
    List(ListCache),
    Hash(Hash),
}

#[derive(Clone, Debug)]
pub struct MapCache {
    inner: MapCacheInner,
}

impl MapCache {
    pub fn new() -> Self {
        Self {
            inner: MapCacheInner::List(ListCache::new()),
        }
    }

    pub fn from_entries(entries: Vec<(String, Value)>) -> Self {
        let mut mc = Self::new();
        for (k, v) in entries {
            mc.set(k, v);
        }
        mc
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        match &self.inner {
            MapCacheInner::List(l) => l.get(key),
            MapCacheInner::Hash(h) => h.get(key),
        }
    }

    pub fn set(&mut self, key: String, value: Value) -> &mut Self {
        let list_len = match &self.inner {
            MapCacheInner::List(l) => l.len(),
            _ => 0,
        };

        let should_switch =
            matches!(self.inner, MapCacheInner::List(_)) && list_len >= MAP_CACHE_THRESHOLD;

        if should_switch {
            let mut hash = Hash::new();
            if let MapCacheInner::List(list) =
                std::mem::replace(&mut self.inner, MapCacheInner::Hash(Hash::new()))
            {
                for (k, v) in list.entries {
                    hash.set(k, v);
                }
            }
            hash.set(key, value);
            self.inner = MapCacheInner::Hash(hash);
        } else {
            match &mut self.inner {
                MapCacheInner::List(l) => {
                    l.set(key, value);
                }
                MapCacheInner::Hash(h) => {
                    h.set(key, value);
                }
            }
        }
        self
    }

    pub fn has(&self, key: &str) -> bool {
        match &self.inner {
            MapCacheInner::List(l) => l.has(key),
            MapCacheInner::Hash(h) => h.has(key),
        }
    }

    pub fn delete(&mut self, key: &str) -> bool {
        match &mut self.inner {
            MapCacheInner::List(l) => l.delete(key),
            MapCacheInner::Hash(h) => h.delete(key),
        }
    }

    pub fn clear(&mut self) {
        match &mut self.inner {
            MapCacheInner::List(l) => l.clear(),
            MapCacheInner::Hash(h) => h.clear(),
        }
    }

    pub fn len(&self) -> usize {
        match &self.inner {
            MapCacheInner::List(l) => l.len(),
            MapCacheInner::Hash(h) => h.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Default for MapCache {
    fn default() -> Self {
        Self::new()
    }
}

/// SetCache: Set-like structure backed by MapCache.
/// Used by `uniq`, `intersection`, `difference`, `xor`.
#[derive(Clone, Debug)]
pub struct SetCache {
    data: MapCache,
}

impl SetCache {
    pub fn new(values: Option<Vec<Value>>) -> Self {
        let mut sc = Self {
            data: MapCache::new(),
        };
        if let Some(vals) = values {
            for v in vals {
                sc.add(v);
            }
        }
        sc
    }

    pub fn add(&mut self, value: Value) -> &mut Self {
        let key = value_as_key(&value);
        self.data.set(key, super::Value::Null);
        self
    }

    pub fn has(&self, value: &super::Value) -> bool {
        let key = value_as_key(value);
        self.data.has(&key)
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

impl Default for SetCache {
    fn default() -> Self {
        Self::new(None)
    }
}

/// Stack: Tracks visited objects in deep operations for circular ref detection.
#[derive(Clone, Debug)]
pub struct Stack {
    entries: Vec<(Value, Value)>,
}

impl Stack {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn add(&mut self, key: Value, value: Value) -> &mut Self {
        self.entries.push((key, value));
        self
    }

    pub fn push(&mut self, key: Value, value: Value) -> &mut Self {
        self.entries.push((key, value));
        self
    }

    pub fn get(&self, key: &Value) -> Option<&Value> {
        for (k, v) in &self.entries {
            if k == key {
                return Some(v);
            }
        }
        None
    }

    pub fn has(&self, key: &Value) -> bool {
        self.entries.iter().any(|(k, _)| k == key)
    }

    pub fn delete(&mut self, key: &Value) -> bool {
        if let Some(pos) = self.entries.iter().position(|(k, _)| k == key) {
            self.entries.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn last(&self) -> Option<&(Value, Value)> {
        self.entries.last()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl Default for Stack {
    fn default() -> Self {
        Self::new()
    }
}

/// Convert a Value to a key string for SetCache/MapCache keys.
fn value_as_key(value: &super::Value) -> String {
    match value {
        super::Value::String(s) => s.clone(),
        super::Value::Number(n) => {
            if n.is_nan() {
                "NaN".to_string()
            } else {
                format!("{}", n)
            }
        }
        super::Value::Bool(b) => format!("{}", b),
        super::Value::Null => "null".to_string(),
        super::Value::Undefined => "undefined".to_string(),
        super::Value::Symbol(id) => format!("symbol_{}", id),
        _ => format!("{:?}", value),
    }
}

/// Helper functions used by lang.rs for circular reference tracking.
pub fn stack_contains(stack: &Stack, a: &Value, b: &Value) -> bool {
    stack.entries.iter().any(|(sa, sb)| sa == a && sb == b)
}

pub fn stack_push(stack: &mut Stack, a: &Value, b: &Value) {
    stack.push(a.clone(), b.clone());
}
