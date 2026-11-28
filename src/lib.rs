//! [`MaybeSend`] and [`MaybeSync`] marker traits that can be relaxed for single-threaded builds.
//!
//! By default, [`MaybeSend`] requires [`Send`] and [`MaybeSync`] requires [`Sync`]. Enabling the
//! `not_send` feature relaxes them to no-op marker traits that every type satisfies.
//!
//! This lets the same API require thread safety in threaded builds and accept types like `Rc<T>`
//! in single-threaded builds.
//!
//! # Enabling `not_send` per target
//!
//! Use the default `Send` and `Sync` bounds on threaded targets such as `wasm32-wasip1-threads`,
//! as well as threaded `wasm32-unknown-unknown` builds (e.g. with `+atomics`).
//!
//! Only final applications — not library crates — should enable `not_send` directly. If your
//! application's `wasm32-unknown-unknown` builds are always single-threaded, you can enable
//! `not_send` for that exact target:
//!
//! ```toml
//! [dependencies]
//! maybe_send_sync = "0.1"
//!
//! [target.wasm32-unknown-unknown.dependencies]
//! maybe_send_sync = { version = "0.1", features = ["not_send"] }
//! ```
//!
//! # Feature unification
//!
//! Cargo unifies features for a dependency instance, so enabling `not_send` relaxes the bounds
//! for all consumers of that instance.
//!
//! - **Libraries should not enable `not_send` directly**, even under
//!   `[target.wasm32-unknown-unknown.dependencies]`, as doing so forces `not_send` onto downstream
//!   multithreaded `wasm32-unknown-unknown` (`+atomics`) consumers with no way to opt out.
//! - **Resolver version**: With Cargo resolver `"2"` or `"3"`, building each target in a separate
//!   Cargo invocation keeps a target-specific `not_send` dependency scoped to that target
//!   ([Cargo feature resolver](https://doc.rust-lang.org/cargo/reference/resolver.html#feature-resolver-version-2)).
//!   Under resolver `"1"`, target-specific features unify into host builds as well.
//! - **`--all-features`**: Passing `--all-features` (such as `cargo test --all-features`) enables
//!   `not_send`, which will fail compilation for code that relies on `MaybeSend: Send` or
//!   `MaybeSync: Sync`.
//!
//! For per-build control, pair the regular `[dependencies]` entry with a passthrough feature. The
//! final application can enable it for single-threaded builds, even when both build modes use the
//! same target:
//!
//! ```toml
//! [features]
//! not_send = ["maybe_send_sync/not_send"]
//! ```
//!
//! # Feature flags
//!
//! - `not_send` — relax [`MaybeSend`] and [`MaybeSync`] to no-op marker traits implemented for
//!   every type.
//!
//! # Example
//!
//! ```
//! use maybe_send_sync::{MaybeSend, MaybeSync};
//!
//! trait Storage: MaybeSend + MaybeSync {
//!     fn get(&self) -> u8;
//! }
//! ```
//!
//! Without `not_send`, a `!Send` type does not satisfy a [`MaybeSend`] bound:
//!
//! ```compile_fail
//! # #[cfg(feature = "not_send")]
//! # compile_error!("this example only fails to compile without `not_send`");
//! use maybe_send_sync::MaybeSend;
//!
//! fn assert_maybe_send<T: MaybeSend>() {}
//! assert_maybe_send::<*const u8>();
//! ```
//!
//! # Minimum supported Rust version
//!
//! The minimum supported Rust version (MSRV) is 1.63.
//!
//! # Prior art
//!
//! The approach is taken from [`iced`](https://github.com/iced-rs/iced/blob/master/futures/src/maybe.rs),
//! which gates on `target_arch` directly rather than on a feature.
//!
//! # Licence
//!
//! `maybe_send_sync` is licensed under either of
//! - the Apache License, Version 2.0 [LICENSE-APACHE](https://docs.rs/crate/maybe_send_sync/latest/source/LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0> or
//! - the MIT License [LICENSE-MIT](https://docs.rs/crate/maybe_send_sync/latest/source/LICENSE-MIT) or <http://opensource.org/licenses/MIT>, at your option.
#![no_std]
#![forbid(unsafe_code)]

#[cfg(not(feature = "not_send"))]
mod platform {
    /// A marker trait requiring [`Send`].
    ///
    /// Implemented for every `T: Send + ?Sized`. With the `not_send` feature enabled, the [`Send`]
    /// supertrait is dropped and this trait is implemented for every type.
    pub trait MaybeSend: Send {}

    impl<T: Send + ?Sized> MaybeSend for T {}

    /// A marker trait requiring [`Sync`].
    ///
    /// Implemented for every `T: Sync + ?Sized`. With the `not_send` feature enabled, the [`Sync`]
    /// supertrait is dropped and this trait is implemented for every type.
    pub trait MaybeSync: Sync {}

    impl<T: Sync + ?Sized> MaybeSync for T {}
}

#[cfg(feature = "not_send")]
mod platform {
    /// A no-op marker trait implemented for every type.
    ///
    /// Without the `not_send` feature enabled, this trait requires [`Send`].
    pub trait MaybeSend {}

    impl<T: ?Sized> MaybeSend for T {}

    /// A no-op marker trait implemented for every type.
    ///
    /// Without the `not_send` feature enabled, this trait requires [`Sync`].
    pub trait MaybeSync {}

    impl<T: ?Sized> MaybeSync for T {}
}

pub use platform::{MaybeSend, MaybeSync};

#[cfg(doctest)]
#[allow(missing_docs)]
pub mod _doctests {
    /// ```compile_fail
    /// use core::cell::RefCell;
    /// use maybe_send_sync::MaybeSync;
    ///
    /// fn assert_maybe_sync<T: MaybeSync>() {}
    /// assert_maybe_sync::<RefCell<u8>>();
    /// ```
    #[cfg(not(feature = "not_send"))]
    pub struct NotSyncFailsMaybeSync;

    /// ```compile_fail
    /// use maybe_send_sync::MaybeSend;
    ///
    /// type _Dyn = dyn Fn() + MaybeSend;
    /// ```
    pub struct DynTraitObjectAdditionalBoundFails;

    /// ```compile_fail
    /// use maybe_send_sync::MaybeSend;
    ///
    /// struct Handle(*mut u8);
    /// unsafe impl MaybeSend for Handle {}
    /// ```
    pub struct UnsafeImplFails;
}
