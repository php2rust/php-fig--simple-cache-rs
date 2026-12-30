<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# PSR-16 simple cache interface

A port of `psr/simple-cache` 3.0.0 (`764e0b39`),
as installed by symfony/demo. MIT; psr/simple-cache copyright PHP
Framework Interoperability Group. Unofficial.

| Contract | Source | Evidence |
|---|---|---|
| `CacheInterface`: `get()`, `set()`, `delete()`, `clear()`, `getMultiple()`, `setMultiple()`, `deleteMultiple()`, `has()`; values are php-value `Value`s, a TTL is seconds, a php-value `DateInterval` or `None`; the key methods err for an illegal key | `CacheInterface.php` | `tests/main.rs` implements it |
| The names of `CacheException` and `InvalidArgumentException`, for implementations' `instanceof` | `CacheException.php`, `InvalidArgumentException.php` | Constants only |

The package has no PHPUnit tests upstream (`parity/psr/simple-cache.tsv`
is empty). Keys are PHP strings (bytes). The `iterable` arguments and
results are slices and vectors of keys or `key => value` pairs, in order;
PHP's "neither an array nor a Traversable" error cannot happen. The
exception interfaces add nothing to `\Throwable`, so there is no Rust type
for them: a cache returns any shared error, and says through its own
`instanceof` answer which interface that error implements.
