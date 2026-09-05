//! [`MaybeSend`] and [`MaybeSync`] marker traits that relax to no-ops on single-threaded targets.
//!
//! By default these are re-exports of [`Send`] and [`Sync`]. Enabling the `not_send` feature
//! replaces them with blanket-implemented marker traits that every type satisfies.
//!
//! This allows a single set of trait definitions and bounds to serve both multi-threaded targets
//! and single-threaded ones such as `wasm32-unknown-unknown`, where requiring `Send`/`Sync` is
//! unnecessary and often impossible to satisfy.
//!
//! # Enabling `not_send` per target
//!
//! A crate cannot enable its own feature conditionally on the target, so this crate is
//! deliberately target-agnostic and leaves that choice to you. To relax the bounds on `wasm32`
//! only, depend on this crate twice — once normally, and once under a target-specific table:
//!
//! ```toml
//! [dependencies]
//! maybe_send_sync = "0.1"
//!
//! [target.'cfg(target_arch = "wasm32")'.dependencies]
//! maybe_send_sync = { version = "0.1", features = ["not_send"] }
//! ```
//!
//! # Feature unification
//!
//! `not_send` is a cargo feature, so it is additive and unifies across the dependency graph: if
//! any crate in a build enables it, the bounds are relaxed for every other consumer in that build.
//! Enabling it via a target-specific dependency as above is safe, because features do not unify
//! across targets. Enabling it unconditionally in a library is not — prefer to expose your own
//! passthrough feature and let the final binary decide.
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
    /// A marker trait that is an alias for [`Send`].
    ///
    /// With the `not_send` feature enabled, this is instead a no-op marker trait implemented for
    /// every type.
    pub use core::marker::Send as MaybeSend;

    /// A marker trait that is an alias for [`Sync`].
    ///
    /// With the `not_send` feature enabled, this is instead a no-op marker trait implemented for
    /// every type.
    pub use core::marker::Sync as MaybeSync;
}

#[cfg(feature = "not_send")]
mod platform {
    /// A no-op marker trait implemented for every type.
    ///
    /// Without the `not_send` feature enabled, this is instead an alias for [`Send`].
    pub trait MaybeSend {}

    impl<T: ?Sized> MaybeSend for T {}

    /// A no-op marker trait implemented for every type.
    ///
    /// Without the `not_send` feature enabled, this is instead an alias for [`Sync`].
    pub trait MaybeSync {}

    impl<T: ?Sized> MaybeSync for T {}
}

pub use platform::{MaybeSend, MaybeSync};
