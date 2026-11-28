//! Verify that the bounds tighten and relax with the `not_send` feature.

use maybe_send_sync::{MaybeSend, MaybeSync};

const fn assert_maybe_send<T: MaybeSend + ?Sized>() {}
const fn assert_maybe_sync<T: MaybeSync + ?Sized>() {}
const fn assert_both<T: MaybeSend + MaybeSync + ?Sized>() {}

/// A type that is neither `Send` nor `Sync`.
struct NotSendSync(#[allow(dead_code)] *const u8);

#[test]
fn thread_safe_types_always_satisfy_the_bounds() {
    assert_both::<u8>();
    assert_both::<dyn Fn() + Send + Sync>();
}

/// Unsized types must satisfy the bounds identically to sized ones, matching `Send`/`Sync`,
/// which are implemented for unsized types.
#[test]
fn unsized_types_satisfy_the_bounds() {
    assert_maybe_send::<[u8]>();
    assert_maybe_sync::<str>();
}

#[cfg(feature = "not_send")]
#[test]
fn not_send_types_satisfy_the_bounds_when_relaxed() {
    assert_maybe_send::<NotSendSync>();
    assert_maybe_sync::<NotSendSync>();
    assert_maybe_send::<core::cell::RefCell<u8>>();
    assert_maybe_send::<dyn Fn()>();
}

/// Without the feature, the traits require `Send`/`Sync` (including for trait objects).
#[cfg(not(feature = "not_send"))]
#[test]
fn traits_are_send_and_sync_when_not_relaxed() {
    trait Storage: MaybeSend + MaybeSync {}
    const fn requires_send<T: Send + ?Sized>() {}
    const fn requires_sync<T: Sync + ?Sized>() {}
    // Compiles only if `MaybeSend` implies `Send`.
    const fn via_maybe_send<T: MaybeSend + ?Sized>() {
        requires_send::<T>();
    }
    const fn via_maybe_sync<T: MaybeSync + ?Sized>() {
        requires_sync::<T>();
    }
    via_maybe_send::<u8>();
    via_maybe_sync::<u8>();
    requires_send::<dyn Storage>();
    requires_sync::<dyn Storage>();
    let _ = NotSendSync(core::ptr::null());
}
