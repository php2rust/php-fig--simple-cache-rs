# Differences from PHP

This is the list of the known differences between `php2rs-php-fig-simple-cache` and `psr/simple-cache` 3.0.0.
Each one has its reason, and the test that fixes the behaviour of the port.
"Types" in the last column means that the compiler enforces it.

Review: the list was made from the source, the notes and the tests of the port on
2026-12-26. It waits for the approval of the owner.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | The lifetime is null, an int or a `DateInterval`. | It is `Option<Ttl>` with one variant for each type. Another type does not compile. | Rust types. | Types |
| 2 | `getMultiple()`, `setMultiple()` and `deleteMultiple()` take an `iterable`; a value that is not iterable is an error. | They take slices, so that error cannot occur. `getMultiple()` gives a `Vec` of pairs in the order of the keys. | Rust types. | `main.rs::multiple`, Types |
| 3 | `CacheException` and `InvalidArgumentException` are interfaces that an exception class implements. | They are constants with the names. A cache returns any shared Rust error, and the error itself says which interface it has. | The interfaces add no method to `\Throwable`. | `main.rs::an_illegal_key_is_an_error` |
