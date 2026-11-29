//! `#[maybe_send_sync::async_trait]` on trait definitions and implementations, in each mode.
#![cfg(feature = "async_trait")]

use std::{
    future::Future,
    sync::Arc,
    task::{Context, Poll, Wake, Waker},
};

use maybe_send_sync::{cfg_not_send, cfg_send, MaybeSync};

#[maybe_send_sync::async_trait]
trait AsyncStorage: MaybeSync {
    async fn get(&self) -> u8;

    async fn get_plus_one(&self) -> u8 {
        self.get().await + 1
    }
}

struct Store(u8);

#[maybe_send_sync::async_trait]
impl AsyncStorage for Store {
    async fn get(&self) -> u8 {
        self.0
    }
}

/// Polls a future that never waits to completion.
fn block_on<F: Future>(future: F) -> F::Output {
    struct Noop;
    impl Wake for Noop {
        fn wake(self: Arc<Self>) {}
    }
    let waker = Waker::from(Arc::new(Noop));
    let mut future = Box::pin(future);
    match future.as_mut().poll(&mut Context::from_waker(&waker)) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future is not ready"),
    }
}

#[test]
fn trait_definitions_and_impls_agree() {
    assert_eq!(block_on(Store(1).get_plus_one()), 2);
}

cfg_send! {
    #[test]
    fn futures_are_send() {
        let store = Store(0);
        let _: std::pin::Pin<Box<dyn Future<Output = u8> + Send + '_>> = store.get();
    }
}

cfg_not_send! {
    struct RcStore(std::rc::Rc<u8>);

    #[maybe_send_sync::async_trait]
    impl AsyncStorage for RcStore {
        async fn get(&self) -> u8 {
            let value = std::rc::Rc::clone(&self.0);
            std::future::ready(()).await;
            *value
        }
    }

    #[test]
    fn not_send_impls_compile() {
        assert_eq!(block_on(RcStore(std::rc::Rc::new(3)).get()), 3);
    }
}
