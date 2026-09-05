# maybe_send_sync

[![crates.io](https://img.shields.io/crates/v/maybe_send_sync.svg)](https://crates.io/crates/maybe_send_sync)
[![docs.rs](https://docs.rs/maybe_send_sync/badge.svg)](https://docs.rs/maybe_send_sync)

`MaybeSend` and `MaybeSync` marker traits that relax to no-ops on single-threaded targets.

By default these are re-exports of `Send` and `Sync`. Enabling the `not_send` feature replaces them with blanket-implemented marker traits that every type satisfies.

This allows a single set of trait definitions and bounds to serve both multi-threaded targets and single-threaded ones such as `wasm32-unknown-unknown`, where requiring `Send`/`Sync` is unnecessary and often impossible to satisfy.

```rust
use maybe_send_sync::{MaybeSend, MaybeSync};

trait Storage: MaybeSend + MaybeSync {
    fn get(&self) -> u8;
}
```

## Enabling `not_send` per target

A crate cannot enable its own feature conditionally on the target, so this crate is deliberately target-agnostic and leaves that choice to you. To relax the bounds on `wasm32` only, depend on this crate twice — once normally, and once under a target-specific table:

```toml
[dependencies]
maybe_send_sync = "0.1"

[target.'cfg(target_arch = "wasm32")'.dependencies]
maybe_send_sync = { version = "0.1", features = ["not_send"] }
```

## Feature unification

`not_send` is a cargo feature, so it is additive and unifies across the dependency graph: if any crate in a build enables it, the bounds are relaxed for every other consumer in that build.

Enabling it via a target-specific dependency as above is safe, because features do not unify across targets. Enabling it unconditionally in a library is not — prefer to expose your own passthrough feature and let the final binary decide:

```toml
[features]
not_send = ["maybe_send_sync/not_send"]
```

## Feature flags

- `not_send` — relax `MaybeSend` and `MaybeSync` to no-op marker traits implemented for every type.

## Prior art

The approach is taken from [`iced`](https://github.com/iced-rs/iced/blob/master/futures/src/maybe.rs), which gates on `target_arch` directly rather than on a feature.

Note that `cfg(target_has_threads)` would express this more directly, but it is currently an internal, unstable `rustc` feature. On stable it evaluates to false with no diagnostic, which would silently relax the bounds on every target, so it is not usable here.

## Licence

Licensed under either of

- Apache Licence, Version 2.0 ([LICENSE-APACHE](./LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT Licence ([LICENSE-MIT](./LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.
