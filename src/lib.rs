//! [`MaybeSend`] and [`MaybeSync`] marker traits that can be relaxed for single-threaded builds.
//!
//! [`MaybeSend`] requires [`Send`] and [`MaybeSync`] requires [`Sync`], except in single-threaded builds, where they are no-op marker traits that every type satisfies. The `auto` feature relaxes them on wasm targets without threads; the `not_send` feature relaxes them everywhere.
//!
//! This lets the same API require thread safety in threaded builds and accept types like `Rc<T>` in single-threaded builds.
//!
//! ```
//! use maybe_send_sync::{MaybeSend, MaybeSync};
//!
//! trait Storage: MaybeSend + MaybeSync {
//!     fn get(&self) -> u8;
//! }
//! ```
//!
//! When [`MaybeSend`] requires [`Send`], a `!Send` type does not satisfy it:
//!
//! ```compile_fail
//! # maybe_send_sync::cfg_not_send! {
//! #     compile_error!("this example only fails to compile when `MaybeSend` requires `Send`");
//! # }
//! use maybe_send_sync::MaybeSend;
//!
//! fn assert_maybe_send<T: MaybeSend>() {}
//! assert_maybe_send::<*const u8>();
//! ```
//!
//! # Platform support
//!
//! The mode depends on the target and the enabled features. Rows use the target's default flags unless they specify `+atomics`, which needs nightly.
//!
//! | Target | No features | `not_send` | `auto` |
//! |---|---|---|---|
//! | Native targets (Linux, macOS, Windows, …) | `Send`/`Sync` | no-op | `Send`/`Sync` |
//! | `wasm32-unknown-unknown` | `Send`/`Sync` | no-op | no-op |
//! | `wasm32-unknown-unknown` with `+atomics` (nightly) | `Send`/`Sync` | no-op | `Send`/`Sync` |
//! | `wasm32-wasip1` | `Send`/`Sync` | no-op | `Send`/`Sync` |
//! | `wasm32-wasip2` | `Send`/`Sync` | no-op | no-op |
//! | `wasm32-wasip1-threads` | `Send`/`Sync` | no-op | `Send`/`Sync` |
//! | `wasm32-unknown-emscripten` | `Send`/`Sync` | no-op | no-op |
//! | `wasm32-unknown-emscripten` with `+atomics` (pthreads, nightly) | `Send`/`Sync` | no-op | `Send`/`Sync` |
//! | `wasm32v1-none` | `Send`/`Sync` | no-op | no-op |
//! | Other `target_family = "wasm"` targets | `Send`/`Sync` | no-op | See rule below |
//!
//! CI probes every listed target: the expected bounds must hold and the opposite bounds must fail to compile.
//!
//! `not_send` takes precedence over `auto`. With `auto`, the traits are no-ops exactly when
//!
//! ```text
//! all(
//!     target_family = "wasm",
//!     not(target_feature = "atomics"),
//!     any(
//!         target_os = "unknown",                      // wasm32-unknown-unknown
//!         target_os = "none",                         // wasm32v1-none
//!         target_os = "emscripten",                   // wasm32-unknown-emscripten
//!         all(target_os = "wasi", target_env = "p2"), // wasm32-wasip2
//!     ),
//! )
//! ```
//!
//! The allowlist covers Wasm targets whose default builds are single-threaded. `wasm32-wasip1` and `wasm32-wasip1-threads` both report `target_os = "wasi"` and `target_env = "p1"`, so neither is on it.
//!
//! `atomics` is an unstable target feature, so threaded `wasm32-unknown-unknown` and Emscripten builds need nightly, which also rebuilds the standard library with atomics. Nightly sets `cfg(target_feature = "atomics")`, so `auto` keeps `Send`/`Sync`. Do not pass `+atomics` to stable rustc: stable never sets the cfg, and the flag is being phased out there. Configure the whole build on nightly, e.g. in `.cargo/config.toml`:
//!
//! ```toml
//! [target.wasm32-unknown-unknown]
//! rustflags = ["-C", "target-feature=+atomics,+bulk-memory"]
//!
//! [unstable]
//! build-std = ["panic_abort", "std"]
//! ```
//!
//! ## Caveat: `Send`-requiring APIs
//!
//! Where `auto` relaxes the bounds, code must not rely on `MaybeSend: Send` or `MaybeSync: Sync`. Some single-threaded targets still have APIs that require `Send`, such as `tokio::spawn` on `wasm32-wasip2`: passing a `MaybeSend` value to them compiles on native targets but not there. Bound such values by `Send` directly, or use a `!Send` alternative (e.g. `tokio::task::spawn_local`) under `cfg_not_send!`.
//!
//! # Which feature to enable
//!
//! - **Libraries** enable `auto`. It relaxes the bounds only where threads cannot exist, so it never weakens a threaded build of a dependent.
//! - **Applications** may enable `not_send`, which relaxes the bounds on every target, e.g. for a single-threaded build on a target with `atomics`.
//!
//! ```toml
//! [dependencies]
//! maybe_send_sync = { version = "0.1.2", features = ["auto"] }
//! ```
//!
//! **Libraries should not enable `not_send`**, even under a target-specific dependency table: it relaxes the bounds for every crate in the build, including threaded builds that need `Send`, with no way to opt out. Enable `auto` instead. A library may forward `not_send` as a passthrough feature, so the final application decides:
//!
//! ```toml
//! [features]
//! not_send = ["maybe_send_sync/not_send"]
//! ```
//!
//! # Feature unification
//!
//! Cargo unifies features for a dependency instance, so every crate in a build sees the same mode: if any crate enables `auto` or `not_send`, it applies to all of them. Code must therefore compile in every mode its targets allow. `#[maybe_send_sync::async_trait]`, `cfg_send!` and `cfg_not_send!` follow the mode without restating the rule.
//!
//! - **Resolver version**: with Cargo resolver `"2"` or `"3"`, building each target in a separate Cargo invocation keeps target-specific features (e.g. `[target.wasm32-unknown-unknown.dependencies]`) scoped to that target ([Cargo feature resolver](https://doc.rust-lang.org/cargo/reference/resolver.html#feature-resolver-version-2)). Under resolver `"1"`, target-specific features unify into host builds as well.
//! - **`--all-features`**: passing `--all-features` (such as `cargo test --all-features`) enables `not_send`, which fails compilation for code that relies on `MaybeSend: Send` or `MaybeSync: Sync`.
//!
//! # Async traits
//!
//! The `async_trait` feature adds the `#[maybe_send_sync::async_trait]` attribute. It applies [`#[async_trait]`](https://docs.rs/async-trait) when `MaybeSend` requires `Send`, and `#[async_trait(?Send)]` otherwise. Use it on trait definitions and implementations alike:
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
//! The mode comes from the single `maybe_send_sync` instance in the build, so a trait defined in one crate and implemented in another always agree. Each crate using the attribute must depend on `maybe_send_sync` directly, with the `async_trait` feature, under its own name: the attribute expands to a macro path rooted at `::maybe_send_sync`, so renaming the dependency in `Cargo.toml` breaks it.
//!
//! The feature is off by default, as it adds `async-trait` (and with it `syn`, `quote` and `proc-macro2`) and the `maybe_send_sync_macros` proc-macro crate as dependencies.
//!
//! # Mode-dependent items
//!
//! `cfg_send!` keeps its contents only when `MaybeSend` requires `Send`, and `cfg_not_send!` only when it does not. They accept items or statements:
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
//! # Feature flags
//!
//! - `auto`: relax `MaybeSend` and `MaybeSync` to no-ops on known single-threaded wasm targets.
//! - `not_send`: relax `MaybeSend` and `MaybeSync` to no-ops on every target (applications only).
//! - `async_trait`: add `#[maybe_send_sync::async_trait]`.
//!
//! # Minimum supported Rust version
//!
//! The minimum supported Rust version (MSRV) is 1.63.
//!
//! # Prior art
//!
//! The approach is taken from [`iced`](https://github.com/iced-rs/iced/blob/master/futures/src/maybe.rs), which gates on `target_arch` directly rather than on a feature.
//!
//! # Licence
//!
//! `maybe_send_sync` is licensed under either of
//! - the Apache License, Version 2.0 [LICENSE-APACHE](https://docs.rs/crate/maybe_send_sync/latest/source/LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0> or
//! - the MIT License [LICENSE-MIT](https://docs.rs/crate/maybe_send_sync/latest/source/LICENSE-MIT) or <http://opensource.org/licenses/MIT>, at your option.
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
        /// Implemented for every `T: Send + ?Sized`. In single-threaded builds (see
        /// [platform support](crate#platform-support)), the [`Send`] supertrait is dropped and this
        /// trait is implemented for every type.
        pub trait MaybeSend: Send {}

        impl<T: Send + ?Sized> MaybeSend for T {}

        /// A marker trait requiring [`Sync`].
        ///
        /// Implemented for every `T: Sync + ?Sized`. In single-threaded builds (see
        /// [platform support](crate#platform-support)), the [`Sync`] supertrait is dropped and this
        /// trait is implemented for every type.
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
        }

        /// The expansion of `#[maybe_send_sync::async_trait]` in this mode.
        #[cfg(feature = "async_trait")]
        #[doc(hidden)]
        #[macro_export]
        macro_rules! __async_trait {
            ($($item:tt)*) => {
                #[$crate::__private::async_trait::async_trait]
                $($item)*
            };
        }
    }
    no_op {
        /// A no-op marker trait implemented for every type.
        ///
        /// In threaded builds (see [platform support](crate#platform-support)), this trait requires
        /// [`Send`].
        pub trait MaybeSend {}

        impl<T: ?Sized> MaybeSend for T {}

        /// A no-op marker trait implemented for every type.
        ///
        /// In threaded builds (see [platform support](crate#platform-support)), this trait requires
        /// [`Sync`].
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
        }

        /// The expansion of `#[maybe_send_sync::async_trait]` in this mode.
        #[cfg(feature = "async_trait")]
        #[doc(hidden)]
        #[macro_export]
        macro_rules! __async_trait {
            ($($item:tt)*) => {
                #[$crate::__private::async_trait::async_trait(?Send)]
                $($item)*
            };
        }
    }
}

pub use platform::{MaybeSend, MaybeSync};

#[cfg(feature = "async_trait")]
pub use maybe_send_sync_macros::async_trait;

/// Keeps its contents (items or statements) only when [`MaybeSend`] requires [`Send`].
///
/// See [mode-dependent items](crate#mode-dependent-items).
#[macro_export]
macro_rules! cfg_send {
    ($($tokens:tt)*) => {
        $crate::__cfg_send! { $($tokens)* }
    };
}

/// Keeps its contents (items or statements) only when [`MaybeSend`] is a no-op.
///
/// See [mode-dependent items](crate#mode-dependent-items).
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
