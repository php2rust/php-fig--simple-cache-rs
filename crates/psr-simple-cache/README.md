<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-php-fig-simple-cache

An unofficial Rust port of
[psr/simple-cache](https://github.com/php-fig/simple-cache) 3.0.0: the PSR-16
cache interface as a Rust trait.

[Documentation](https://docs.rs/php2rs-php-fig-simple-cache) ·
[Source](https://github.com/php2rust/php-fig--simple-cache-rs/tree/main/crates/psr-simple-cache) ·
[Original PHP package](https://github.com/php-fig/simple-cache)

```toml
[dependencies]
php2rs-php-fig-simple-cache = "0.1.0"
php2rs-compatibility-tools = "0.1.0"
```

```rust
use php2rs_compatibility_tools::value::Value;
use php2rs_php_fig_simple_cache::{CacheInterface, Throwable, Ttl};

/// Works with every cache that has the PSR-16 interface.
fn answer(cache: &dyn CacheInterface) -> Result<Value, Throwable> {
    if cache.has(b"answer")? {
        return cache.get(b"answer", Value::Null);
    }
    let answer = Value::from(42);
    cache.set(b"answer", answer.clone(), Some(Ttl::Seconds(3600)))?;
    Ok(answer)
}
```

Not affiliated with or endorsed by PHP-FIG (the PHP Framework Interoperability
Group). MIT, as the original: see LICENSE and LICENSE-UPSTREAM for the
licenses and copyright notices.

| Contract | Source | Evidence |
|---|---|---|
| `CacheInterface`: `get()`, `set()`, `delete()`, `clear()`, `getMultiple()`, `setMultiple()`, `deleteMultiple()`, `has()`; values are `Value`s, a TTL is seconds, a `DateInterval` or `None`; the key methods err for an illegal key | `CacheInterface.php` | `tests/main.rs` implements it |
| The names of `CacheException` and `InvalidArgumentException`, for implementations' `instanceof` | `CacheException.php`, `InvalidArgumentException.php` | Constants only |

The package has no PHPUnit tests upstream (`parity/psr/simple-cache.tsv`
is empty). Keys are PHP strings (bytes). The `iterable` arguments and
results are slices and vectors of keys or `key => value` pairs, in order;
PHP's "neither an array nor a Traversable" error cannot happen. The
exception interfaces add nothing to `\Throwable`, so there is no Rust type
for them: a cache returns any shared error, and says through its own
`instanceof` answer which interface that error implements.
