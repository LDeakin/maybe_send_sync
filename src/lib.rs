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
//! Use the default `Send` and `Sync` bounds on threaded targets such as `wasm32-wasip1-threads`.
//! If your `wasm32-unknown-unknown` builds are always single-threaded, you can enable `not_send`
//! for that exact target.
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
//! With Cargo resolver `"2"` or `"3"`, building each target in a separate Cargo invocation keeps
//! the example's `not_send` feature scoped to `wasm32-unknown-unknown`.
//! [Cargo feature resolver](https://doc.rust-lang.org/cargo/reference/resolver.html#feature-resolver-version-2)
//!
//! For per-build control, pair the regular `[dependencies]` entry with a passthrough feature. The
//! final application can enable it for single-threaded builds, even when both build modes use the
//! same target.
//!
//! ```toml
//! [features]
//! not_send = ["maybe_send_sync/not_send"]
//! ```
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
//! # #[cfg(not(feature = "not_send"))]
//! # fn main() {
//! use maybe_send_sync::MaybeSend;
//!
//! fn assert_maybe_send<T: MaybeSend>() {}
//! assert_maybe_send::<*const u8>();
//! # }
//! ```
//!
//! Reference: <https://github.com/iced-rs/iced/blob/master/futures/src/maybe.rs>
//!
//! ## Licence
//! `maybe_send_sync` is licensed under either of
//! - the Apache License, Version 2.0 [LICENSE-APACHE](https://docs.rs/crate/maybe_send_sync/latest/source/LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0> or
//! - the MIT license [LICENSE-MIT](https://docs.rs/crate/maybe_send_sync/latest/source/LICENSE-MIT) or <http://opensource.org/licenses/MIT>, at your option.
#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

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
