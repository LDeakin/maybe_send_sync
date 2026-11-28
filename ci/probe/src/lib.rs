//! Checks the mode `maybe_send_sync` selects against the `assert_send`/`assert_not_send`
//! expectation passed by `ci/probe.sh`, without using the crate's own mode logic.
#![no_std]
#![allow(dead_code, missing_docs, unreachable_pub)]

extern crate alloc;

// `async_trait` expansions name `Box`, which is not in the `no_std` prelude.
#[cfg(feature = "async_trait")]
use alloc::boxed::Box;
// Used only by the assertion features.
use maybe_send_sync as _;

#[cfg(feature = "async_trait")]
#[maybe_send_sync::async_trait]
pub trait Probe {
    async fn probe();
}

#[cfg(feature = "assert_send")]
mod assert_send {
    use maybe_send_sync::{MaybeSend, MaybeSync};

    fn requires_send<T: Send + ?Sized>() {}
    fn requires_sync<T: Sync + ?Sized>() {}

    fn maybe_send_is_send<T: MaybeSend + ?Sized>() {
        requires_send::<T>();
    }

    fn maybe_sync_is_sync<T: MaybeSync + ?Sized>() {
        requires_sync::<T>();
    }

    #[cfg(feature = "async_trait")]
    fn async_trait_future_is_send<T: super::Probe>() {
        fn requires_send_value<F: Send>(_: F) {}
        requires_send_value(T::probe());
    }
}

#[cfg(feature = "assert_not_send")]
mod assert_not_send {
    #[cfg(feature = "async_trait")]
    use super::Box;
    use alloc::rc::Rc;
    use maybe_send_sync::{MaybeSend, MaybeSync};

    fn requires_maybe_send_sync<T: MaybeSend + MaybeSync + ?Sized>() {}

    fn rc_is_maybe_send_sync() {
        requires_maybe_send_sync::<Rc<()>>();
    }

    #[cfg(feature = "async_trait")]
    struct HoldsRc;

    #[cfg(feature = "async_trait")]
    #[maybe_send_sync::async_trait]
    impl super::Probe for HoldsRc {
        async fn probe() {
            let rc = Rc::new(());
            core::future::ready(()).await;
            drop(rc);
        }
    }
}
