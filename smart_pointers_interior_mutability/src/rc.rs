// Rc (https://doc.rust-lang.org/std/rc/struct.Rc.html)
//
// Single-threaded reference-counting pointers. Rc stands for Reference Counted.
//
// Provides shared ownership of a value T (Rc<T>), allocated in the head. Invoking `clone` on Rc produces a new pointer
// to the same allocation in the heap. When the last pointer is destroyed, the value (referred as `inner value`) is dropped.
//
// Shared references in Rust disallow mutation by default, and Rc is not exception. You cannot get multiple mutable
// reference to something inside Rc. For that, use Cell or RefCell inside the Rc.
//
// Is also !Sync and !Send and not thread safe.
//
// mutable pointer *mut vs mutable reference &mut is different because the former does not give you any kind of guarantees.
//
// RWLock (https://doc.rust-lang.org/std/sync/struct.RwLock.html)
// Read-Writer Lock is a RefCell where the counters are kept using Atomics (thread safes).
// The methods are read() (borrow()) and write() (borrow_mut()). They block the current thread until the conditions are met.
//
// Arc (https://doc.rust-lang.org/std/sync/struct.Arc.html)
// A thread-safe reference-counting pointer. ‘Arc’ stands for ‘Atomically Reference Counted’.
// Exactly the same of Rc but uses the atomics for managing the reference count.
// That's why it requires Send and Sync.
//
// There's a cost to use atomics, they are much more expensive. You might prefer the Rc because they are cheap.

use crate::cell::Cell;
use std::marker::PhantomData;
use std::ptr::NonNull;

pub struct RcInner<T> {
    value: T,
    ref_count: Cell<usize>,
}

// T: ?Sized: we are opting out from the requirement of every generic type T being Sized.
// This is something that Rc implements!
pub struct Rc<T> {
    inner: NonNull<RcInner<T>>, // make heap allocation instead of stack (a pointer).
    // If we don't add PhantomData, the problem is that Rust doesn't know that `inner` has a pointer to type T.
    // and so when Rc goes away, doesn't know that there's a T to drop. This matter if T contains lifetime.
    //
    // Rust has a drop check.
    // Basically, PhantomData says when you are dropping an Rc, you should treat it as dropping RcInner<T>
    // and you need to check that. Without data, since there's only a pointer (NonNull), this will not be assumed by
    // the compiler.
    _marker: PhantomData<RcInner<T>>,
}

impl<T> Rc<T> {
    pub fn new(v: T) -> Self {
        let inner = Box::new(RcInner {
            value: v,
            ref_count: Cell::new(1),
        });

        Rc {
            // we need this instead &*inner because, otherwise
            // the Box above will be dropped.
            // SAFETY: Box does not give us a null pointer (but heap allocation!).
            inner: unsafe { NonNull::new_unchecked(Box::into_raw(inner)) },
            _marker: PhantomData,
        }
    }
}

impl<T> std::ops::Deref for Rc<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        // SAFETY: self.inner is a Box that is only dealloc only when the last Rc goes away
        // we have an Rc, therefore the Box has not been dealloc, so deref is fine.
        &unsafe { self.inner.as_ref() }.value
    }
}

impl<T> Clone for Rc<T> {
    fn clone(&self) -> Self {
        // when we are cloning, we increase the reference count but we don't clone the value.
        let inner = unsafe { self.inner.as_ref() };
        let c = inner.ref_count.get();
        inner.ref_count.set(c + 1);
        Rc {
            inner: self.inner,
            _marker: PhantomData,
        }
    }
}

impl<T> Drop for Rc<T> {
    fn drop(&mut self) {
        let inner = unsafe { self.inner.as_ref() };
        let c = inner.ref_count.get();
        if c == 1 {
            // SAFETY: we are the only Rc left, and we are being dropped.
            // therefore, after, us, there will be no Rc's, and no references to T.
            let _ = inner;
            // We cannot do the thing below because it expect a *mut _ instead of a *const _
            // let _ = Box::from_raw(self.inner);
            //
            // We are going to use variance concept in Rust.
            // We are going to use NonNull (https://doc.rust-lang.org/std/ptr/struct.NonNull.html)
            // Basically, replace the None but as a pointer. Do not use if you are not 100% sure.
            let _ = unsafe { Box::from_raw(self.inner.as_ptr()) };
        } else {
            // SAFETY: there are other Rcs, so don't drop the Box!
            inner.ref_count.set(c - 1);
        }
    }
}
