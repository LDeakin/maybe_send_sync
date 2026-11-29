//! [`MaybeSend`] and [`MaybeSync`] marker traits that require [`Send`]/[`Sync`] in threaded
//! builds and relax to no-ops in single-threaded builds.
//!
//! This lets the same API require thread safety on threaded targets while accepting `!Send`/`!Sync`
//! types like `Rc<T>` in single-threaded builds.
//!
//! ```
//! use maybe_send_sync::{MaybeSend, MaybeSync};
//!
//! trait Storage: MaybeSend + MaybeSync {
//!     fn get(&self) -> u8;
//! }
//! ```
//!
//! # Features
//!
//! All features are off by default, so [`MaybeSend`] requires [`Send`] and [`MaybeSync`] requires
//! [`Sync`] on every target.
//!
//! - **`auto`** *(libraries)*: Relaxes the bounds on single-threaded Wasm targets built without
//!   `+atomics`: `wasm32-unknown-unknown`, `wasm32-wasip2`, `wasm32-unknown-emscripten`, and
//!   `wasm32v1-none`. Other targets—including native, `wasm32-wasip1`, `wasm32-wasip1-threads`,
//!   and nightly `+atomics` Wasm—keep [`Send`]/[`Sync`].
//! - **`not_send`** *(applications only)*: Relaxes the bounds on every target, taking precedence
//!   over `auto`. Libraries should not enable `not_send` directly (feature unification would
//!   weaken threaded dependents), though they may forward a passthrough
//!   `not_send = ["maybe_send_sync/not_send"]` feature.
//! - **`async_trait`**: Adds `#[maybe_send_sync::async_trait]`, applying
//!   [`#[async_trait]`](https://docs.rs/async-trait) or `#[async_trait(?Send)]` to match the
//!   active mode.
//!
//! ```toml
//! [dependencies]
//! maybe_send_sync = { version = "0.1.2", features = ["auto"] }
//! ```
//!
//! # Async traits
//!
//! With the `async_trait` feature, apply `#[maybe_send_sync::async_trait]` to both trait
//! definitions and implementations:
//!
//! ```rust
//! # #[cfg(feature = "async_trait")]
//! # mod example {
//! use maybe_send_sync::MaybeSync;
//!
//! #[maybe_send_sync::async_trait]
//! pub trait AsyncStorage: MaybeSync {
//!     async fn get(&self) -> u8;
//! }
//!
//! struct Store;
//!
//! #[maybe_send_sync::async_trait]
//! impl AsyncStorage for Store {
//!     async fn get(&self) -> u8 {
//!         0
//!     }
//! }
//! # }
//! ```
//!
//! # Mode-dependent code
//!
//! [`cfg_send!`] and [`cfg_not_send!`] conditionally include items or statements based on the
//! active mode (e.g. for type aliases or switching between [`Send`] and `!Send` APIs):
//!
//! ```rust
//! use core::{future::Future, pin::Pin};
//!
//! maybe_send_sync::cfg_send! {
//!     pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
//! }
//! maybe_send_sync::cfg_not_send! {
//!     pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;
//! }
//! ```
//!
//! # MSRV
//!
//! Rust 1.63.
//!
//! # Prior art
//!
//! Adapted from [`iced`](https://github.com/iced-rs/iced/blob/master/futures/src/maybe.rs), which
//! gates on `target_arch` directly rather than on a feature.
#![no_std]
#![forbid(unsafe_code)]

/// Selects the mode: the first module requires `Send`/`Sync`, the second makes them no-ops. The
/// predicate is given once, so the two modules are always exact complements.
macro_rules! select_mode {
    (no_op_when($pred:meta) send { $($send:tt)* } no_op { $($no_op:tt)* }) => {
        #[cfg(not($pred))]
        mod platform {
            $($send)*
        }

        #[cfg($pred)]
        mod platform {
            $($no_op)*
        }
    };
}

select_mode! {
    no_op_when(any(
        feature = "not_send",
        all(
            feature = "auto",
            target_family = "wasm",
            not(target_feature = "atomics"),
            any(
                target_os = "unknown",
                target_os = "none",
                target_os = "emscripten",
                all(target_os = "wasi", target_env = "p2")
            )
        )
    ))
    send {
        /// A marker trait requiring [`Send`].
        ///
        /// Implemented for all `T: Send + ?Sized`. In single-threaded builds (see
        /// [features](crate#features)), the [`Send`] supertrait is dropped and all types implement
        /// it.
        pub trait MaybeSend: Send {}

        impl<T: Send + ?Sized> MaybeSend for T {}

        /// A marker trait requiring [`Sync`].
        ///
        /// Implemented for all `T: Sync + ?Sized`. In single-threaded builds (see
        /// [features](crate#features)), the [`Sync`] supertrait is dropped and all types implement
        /// it.
        pub trait MaybeSync: Sync {}

        impl<T: Sync + ?Sized> MaybeSync for T {}

        #[doc(hidden)]
        #[macro_export]
        macro_rules! __cfg_send {
            ($($tokens:tt)*) => {
                $($tokens)*
            };
        }

        #[doc(hidden)]
        #[macro_export]
        macro_rules! __cfg_not_send {
            ($($tokens:tt)*) => {};
        }    }
    no_op {
        /// A no-op marker trait implemented for all types.
        ///
        /// In threaded builds (see [features](crate#features)), this trait requires [`Send`].
        pub trait MaybeSend {}

        impl<T: ?Sized> MaybeSend for T {}

        /// A no-op marker trait implemented for all types.
        ///
        /// In threaded builds (see [features](crate#features)), this trait requires [`Sync`].
        pub trait MaybeSync {}

        impl<T: ?Sized> MaybeSync for T {}

        #[doc(hidden)]
        #[macro_export]
        macro_rules! __cfg_send {
            ($($tokens:tt)*) => {};
        }

        #[doc(hidden)]
        #[macro_export]
        macro_rules! __cfg_not_send {
            ($($tokens:tt)*) => {
                $($tokens)*
            };
        }    }
}

pub use platform::{MaybeSend, MaybeSync};

#[cfg(feature = "async_trait")]
pub use maybe_send_sync_macros::async_trait;

/// The expansion of `#[maybe_send_sync::async_trait]`: `#[async_trait]` or `#[async_trait(?Send)]`
/// to match the mode.
#[cfg(feature = "async_trait")]
#[doc(hidden)]
#[macro_export]
macro_rules! __async_trait {
    ($($item:tt)*) => {
        $crate::__cfg_send! { #[$crate::__private::async_trait::async_trait] $($item)* }
        $crate::__cfg_not_send! { #[$crate::__private::async_trait::async_trait(?Send)] $($item)* }
    };
}

/// Includes items or statements only when [`MaybeSend`] requires [`Send`].
///
/// See [mode-dependent code](crate#mode-dependent-code).
#[macro_export]
macro_rules! cfg_send {
    ($($tokens:tt)*) => {
        $crate::__cfg_send! { $($tokens)* }
    };
}

/// Includes items or statements only when [`MaybeSend`] is a no-op.
///
/// See [mode-dependent code](crate#mode-dependent-code).
#[macro_export]
macro_rules! cfg_not_send {
    ($($tokens:tt)*) => {
        $crate::__cfg_not_send! { $($tokens)* }
    };
}

#[doc(hidden)]
pub mod __private {
    #[cfg(feature = "async_trait")]
    pub use ::async_trait;
}
#[cfg(doctest)]
#[allow(missing_docs)]
pub mod _doctests {
    /// ```compile_fail
    /// # maybe_send_sync::cfg_not_send! {
    /// #     compile_error!("this example only fails to compile when `MaybeSend` requires `Send`");
    /// # }
    /// use maybe_send_sync::MaybeSend;
    ///
    /// fn assert_maybe_send<T: MaybeSend>() {}
    /// assert_maybe_send::<*const u8>();
    /// ```
    pub struct NotSendFailsMaybeSend;

    /// ```compile_fail
    /// # maybe_send_sync::cfg_not_send! {
    /// #     compile_error!("this example only fails to compile when `MaybeSync` requires `Sync`");
    /// # }
    /// use core::cell::RefCell;
    /// use maybe_send_sync::MaybeSync;
    ///
    /// fn assert_maybe_sync<T: MaybeSync>() {}
    /// assert_maybe_sync::<RefCell<u8>>();
    /// ```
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

    /// ```compile_fail
    /// # #[cfg(not(feature = "async_trait"))]
    /// # compile_error!("requires the `async_trait` feature");
    /// #[maybe_send_sync::async_trait(?Send)]
    /// trait Explicit {
    ///     async fn f(&self);
    /// }
    /// ```
    pub struct AsyncTraitRejectsArguments;
}
