# maybe_send_sync

[![crates.io](https://img.shields.io/crates/v/maybe_send_sync.svg)](https://crates.io/crates/maybe_send_sync)
[![docs.rs](https://docs.rs/maybe_send_sync/badge.svg)](https://docs.rs/maybe_send_sync)

`MaybeSend` and `MaybeSync` marker traits that require `Send`/`Sync` in threaded builds and relax to no-ops in single-threaded builds.

This lets the same API require thread safety on threaded targets while accepting `!Send`/`!Sync` types like `Rc<T>` in single-threaded builds.

```rust
use maybe_send_sync::{MaybeSend, MaybeSync};

trait Storage: MaybeSend + MaybeSync {
    fn get(&self) -> u8;
}
```

## Features

All features are off by default, so `MaybeSend` requires `Send` and `MaybeSync` requires `Sync` on every target.

- **`auto`** *(libraries)*: Relaxes the bounds on single-threaded Wasm targets built without `+atomics`: `wasm32-unknown-unknown`, `wasm32-wasip2`, `wasm32-unknown-emscripten`, and `wasm32v1-none`. Other targets—including native, `wasm32-wasip1`, `wasm32-wasip1-threads`, and nightly `+atomics` Wasm—keep `Send`/`Sync`.
- **`not_send`** *(applications only)*: Relaxes the bounds on every target, taking precedence over `auto`. Libraries should not enable `not_send` directly (feature unification would weaken threaded dependents), though they may forward a passthrough `not_send = ["maybe_send_sync/not_send"]` feature.
- **`async_trait`**: Adds `#[maybe_send_sync::async_trait]`, applying [`#[async_trait]`](https://docs.rs/async-trait) or `#[async_trait(?Send)]` to match the active mode.

```toml
[dependencies]
maybe_send_sync = { version = "0.1.2", features = ["auto"] }
```

## Async traits

With the `async_trait` feature, apply `#[maybe_send_sync::async_trait]` to both trait definitions and implementations:

```rust
use maybe_send_sync::MaybeSync;

#[maybe_send_sync::async_trait]
pub trait AsyncStorage: MaybeSync {
    async fn get(&self) -> u8;
}

struct Store;

#[maybe_send_sync::async_trait]
impl AsyncStorage for Store {
    async fn get(&self) -> u8 {
        0
    }
}
```

## Mode-dependent code

`cfg_send!` and `cfg_not_send!` conditionally include items or statements based on the active mode (e.g. for type aliases or switching between `Send` and `!Send` APIs):

```rust
use core::{future::Future, pin::Pin};

maybe_send_sync::cfg_send! {
    pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
}
maybe_send_sync::cfg_not_send! {
    pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;
}
```

## MSRV

Rust 1.63.

## Prior art

Adapted from [`iced`](https://github.com/iced-rs/iced/blob/master/futures/src/maybe.rs), which gates on `target_arch` directly rather than on a feature.

## Licence

Licensed under either of [Apache-2.0](./LICENSE-APACHE) or [MIT](./LICENSE-MIT), at your option.
