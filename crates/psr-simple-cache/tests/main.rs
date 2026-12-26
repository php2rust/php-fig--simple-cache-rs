//! The one test binary: an in-memory cache written against the trait, to
//! check that it can be implemented and used as PSR-16 describes. The
//! package has no PHPUnit tests upstream.
//!
//! Upstream: none

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::sync::{Mutex, MutexGuard};

use php2rs_compatibility_tools::value::Value;
use php2rs_compatibility_tools::value::date_interval::DateInterval;
use php2rs_php_fig_simple_cache::{CacheInterface, Throwable, Ttl};

/// A stored value and the TTL it was stored with.
type Entry = (Value, Option<Ttl>);

#[derive(Default)]
struct Cache {
    values: Mutex<HashMap<Vec<u8>, Entry>>,
}

#[derive(Debug)]
struct BadKey;

impl fmt::Display for BadKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Cache key must not be empty")
    }
}

impl Error for BadKey {}

fn check(key: &[u8]) -> Result<(), Throwable> {
    if key.is_empty() {
        Err(Throwable::from(Box::<dyn Error + Send + Sync>::from(
            BadKey,
        )))
    } else {
        Ok(())
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "a test cache; a poisoned lock fails the test"
)]
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap()
}

impl CacheInterface for Cache {
    fn get(&self, key: &[u8], default: Value) -> Result<Value, Throwable> {
        check(key)?;
        Ok(lock(&self.values)
            .get(key)
            .map_or(default, |(v, _)| v.clone()))
    }

    fn set(&self, key: &[u8], value: Value, ttl: Option<Ttl>) -> Result<bool, Throwable> {
        check(key)?;
        lock(&self.values).insert(key.to_vec(), (value, ttl));
        Ok(true)
    }

    fn delete(&self, key: &[u8]) -> Result<bool, Throwable> {
        check(key)?;
        lock(&self.values).remove(key);
        Ok(true)
    }

    fn clear(&self) -> bool {
        lock(&self.values).clear();
        true
    }

    fn get_multiple(
        &self,
        keys: &[&[u8]],
        default: Value,
    ) -> Result<Vec<(Vec<u8>, Value)>, Throwable> {
        keys.iter()
            .map(|k| Ok((k.to_vec(), self.get(k, default.clone())?)))
            .collect()
    }

    fn set_multiple(&self, values: &[(&[u8], Value)], ttl: Option<Ttl>) -> Result<bool, Throwable> {
        values.iter().try_for_each(|(k, _)| check(k))?;
        values
            .iter()
            .try_for_each(|(k, v)| self.set(k, v.clone(), ttl).map(drop))?;
        Ok(true)
    }

    fn delete_multiple(&self, keys: &[&[u8]]) -> Result<bool, Throwable> {
        keys.iter().try_for_each(|k| check(k))?;
        keys.iter().try_for_each(|k| self.delete(k).map(drop))?;
        Ok(true)
    }

    fn has(&self, key: &[u8]) -> Result<bool, Throwable> {
        check(key)?;
        Ok(lock(&self.values).contains_key(key))
    }
}

#[test]
fn get_set_has_delete() {
    let cache = Cache::default();
    assert!(matches!(
        cache.get(b"foo", Value::Int(7)).unwrap(),
        Value::Int(7)
    ));
    assert!(
        cache
            .set(b"foo", Value::Int(42), Some(Ttl::from(60)))
            .unwrap()
    );
    assert!(matches!(
        cache.get(b"foo", Value::Null).unwrap(),
        Value::Int(42)
    ));
    assert!(cache.has(b"foo").unwrap());
    assert!(cache.delete(b"foo").unwrap());
    assert!(!cache.has(b"foo").unwrap());
}

#[test]
fn multiple() {
    let cache = Cache::default();
    let interval = DateInterval::new(b"PT1H").unwrap().unwrap();
    let values: [(&[u8], Value); 2] = [(b"a", Value::Int(1)), (b"b", Value::Bool(true))];
    assert!(
        cache
            .set_multiple(&values, Some(Ttl::from(interval)))
            .unwrap()
    );
    let got = cache
        .get_multiple(&[b"a", b"c"], Value::Bool(false))
        .unwrap();
    assert_eq!(got.len(), 2);
    assert_eq!(got[1].0, b"c");
    assert!(matches!(got[0].1, Value::Int(1)));
    assert!(matches!(got[1].1, Value::Bool(false)));
    assert!(cache.delete_multiple(&[b"a", b"b"]).unwrap());
    assert!(!cache.has(b"b").unwrap());
    assert!(cache.clear());
}

#[test]
fn an_illegal_key_is_an_error() {
    let cache = Cache::default();
    let error = cache.get(b"", Value::Null).unwrap_err();
    assert_eq!(error.to_string(), "Cache key must not be empty");
    assert!(cache.delete_multiple(&[b"ok", b""]).is_err());
}
