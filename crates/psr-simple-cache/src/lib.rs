//! An unofficial Rust port of
//! [psr/simple-cache](https://github.com/php-fig/simple-cache) 3.0.0: the PSR-16
//! cache interface as a Rust trait.
//!
//! ```
//! use php2rs_compatibility_tools::value::Value;
//! use php2rs_php_fig_simple_cache::{CacheInterface, Throwable, Ttl};
//!
//! /// Works with every cache that has the PSR-16 interface.
//! fn answer(cache: &dyn CacheInterface) -> Result<Value, Throwable> {
//!     if cache.has(b"answer")? {
//!         return cache.get(b"answer", Value::Null);
//!     }
//!     let answer = Value::from(42);
//!     cache.set(b"answer", answer.clone(), Some(Ttl::Seconds(3600)))?;
//!     Ok(answer)
//! }
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/php-fig--simple-cache-rs/blob/main/docs/differences.md
//!
//! A key is a PHP string (bytes); a cached value is any PHP value
//! (`mixed`), a [`Value`]. The two exception interfaces have no
//! methods beyond `\Throwable`'s: an error a cache returns is any shared
//! Rust error, and an implementation reports which of the two interfaces
//! it implements through [`CACHE_EXCEPTION`] and [`INVALID_ARGUMENT_EXCEPTION`]
//! in its own `instanceof` answer.
//!
//! psr/simple-cache copyright (c) 2016 PHP Framework Interoperability
//! Group; MIT.
//!
//! Upstream: psr/simple-cache src/CacheInterface.php src/CacheException.php src/InvalidArgumentException.php

#![forbid(unsafe_code)]

use std::error::Error;
use std::sync;

use php2rs_compatibility_tools::value::Value;
use php2rs_compatibility_tools::value::date_interval::DateInterval;

/// `Psr\SimpleCache\CacheInterface`.
pub const CACHE_INTERFACE: &str = "Psr\\SimpleCache\\CacheInterface";

/// `Psr\SimpleCache\CacheException`, a `\Throwable`: any error a cache
/// throws.
pub const CACHE_EXCEPTION: &str = "Psr\\SimpleCache\\CacheException";

/// `Psr\SimpleCache\InvalidArgumentException`, a `CacheException`: an
/// invalid key or argument.
pub const INVALID_ARGUMENT_EXCEPTION: &str = "Psr\\SimpleCache\\InvalidArgumentException";

/// A thrown `\Throwable`, shared as a PHP exception object is.
#[expect(
    clippy::disallowed_types,
    reason = "a thrown PHP exception object is shared by every holder of it"
)]
pub type Throwable = sync::Arc<dyn Error + Send + Sync + 'static>;

/// The `int|\DateInterval` of a `$ttl` argument (`null` is `None`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ttl {
    /// A number of seconds.
    Seconds(i64),
    /// A `DateInterval`.
    Interval(DateInterval),
}

impl From<i64> for Ttl {
    fn from(seconds: i64) -> Self {
        Self::Seconds(seconds)
    }
}

impl From<DateInterval> for Ttl {
    fn from(interval: DateInterval) -> Self {
        Self::Interval(interval)
    }
}

/// `CacheInterface`: a cache of values by key.
///
/// Methods take `&self`: a cache is a shared object, as a PHP object
/// handle is. Every method that takes keys errs with an
/// `InvalidArgumentException` when a key is not a legal value.
pub trait CacheInterface: Send + Sync {
    /// `get($key, $default)`: the cached value, or `default` on a miss.
    fn get(&self, key: &[u8], default: Value) -> Result<Value, Throwable>;

    /// `set($key, $value, $ttl)`: stores the value, with the TTL or (for
    /// `None`) the cache's default; `true` on success.
    fn set(&self, key: &[u8], value: Value, ttl: Option<Ttl>) -> Result<bool, Throwable>;

    /// `delete($key)`: removes the item; `true` on success, `false` on an
    /// error.
    fn delete(&self, key: &[u8]) -> Result<bool, Throwable>;

    /// `clear()`: removes every key; `true` on success.
    fn clear(&self) -> bool;

    /// `getMultiple($keys, $default)`: a `key => value` pair for every
    /// key, `default` for a key that does not exist or is stale.
    fn get_multiple(
        &self,
        keys: &[&[u8]],
        default: Value,
    ) -> Result<Vec<(Vec<u8>, Value)>, Throwable>;

    /// `setMultiple($values, $ttl)`: stores the `key => value` pairs, with
    /// the TTL or (for `None`) the cache's default; `true` on success.
    fn set_multiple(&self, values: &[(&[u8], Value)], ttl: Option<Ttl>) -> Result<bool, Throwable>;

    /// `deleteMultiple($keys)`: removes the items; `true` on success,
    /// `false` on an error.
    fn delete_multiple(&self, keys: &[&[u8]]) -> Result<bool, Throwable>;

    /// `has($key)`: whether an item is cached for the key. PSR-16 advises
    /// using it only to warm a cache: another process may remove the item
    /// right after.
    fn has(&self, key: &[u8]) -> Result<bool, Throwable>;
}
