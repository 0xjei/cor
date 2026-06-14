// RefCell (https://doc.rust-lang.org/std/cell/struct.RefCell.html)
//
// A mutable memory location with dynamically checked borrow rules (which is different from what
// happens with all the other references that happen to be checked at compile time).
//
// Useful for Graphs / Trees that are not known at compile time.

use crate::cell::Cell;
use std::cell::UnsafeCell;

#[derive(Copy, Clone)]
enum RefState {
    Unshared,      // not shared yet
    Shared(usize), // shared (immutable)
    Exclusive,     // shared (mutable)
}

// We need to guarantee that the same rules of (im)mutable references of Rust apply:
// At any given time, you can have either one mutable reference or any number of immutable references.
// References must always be valid.
pub struct RefCell<T> {
    value: UnsafeCell<T>,
    state: Cell<RefState>,
}

// Implied by RefCell
// impl<T> !Sync for Cell<T> {}

impl<T> RefCell<T> {
    pub fn new(value: T) -> Self {
        Self {
            value: UnsafeCell::new(value),
            state: Cell::new(RefState::Unshared),
        }
    }

    // When we borrow, we give away one of this Ref and increment by one unit.
    pub fn borrow(&self) -> Option<Ref<'_, T>> {
        match self.state.get() {
            RefState::Unshared => {
                // SAFETY: no exclusive references have been given out since state would be Exclusive.
                self.state.set(RefState::Shared(1));
                Some(Ref { refcell: self })
            }
            RefState::Shared(n) => {
                // SAFETY: no exclusive references have been given out since state would be Exclusive.
                self.state.set(RefState::Shared(n + 1));
                Some(Ref { refcell: self })
            }
            RefState::Exclusive => None,
        }
    }
    pub fn borrow_mut(&self) -> Option<RefMut<'_, T>> {
        if let RefState::Unshared = self.state.get() {
            // SAFETY: no exclusive references have been given out since state would be Shared || Exclusive.
            self.state.set(RefState::Exclusive);
            Some(RefMut { refcell: self })
        } else {
            None
        }
    }
}

pub struct Ref<'refcell, T> {
    refcell: &'refcell RefCell<T>,
}

pub struct RefMut<'refcell, T> {
    refcell: &'refcell RefCell<T>,
}

// We need DeRef otherwise they can just have the Ref but not the T lol.
// DeRef is what gets called when you use the '.' on a type.
// Ref is a smart pointer here because has different semantics when you drop it.
impl<T> std::ops::Deref for RefMut<'_, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        // SAFETY
        // a Ref is only created if no exclusive references have been given out.
        // once it is given out, state is set to Shared, so no exclusive references are given out.
        // so dereferencing into a shared reference is fine.
        unsafe { &*self.refcell.value.get() }
    }
}

// When one of that borrowed Ref drops, we decrement by one unit.
impl<T> Drop for Ref<'_, T> {
    fn drop(&mut self) {
        match self.refcell.state.get() {
            RefState::Exclusive | RefState::Unshared => unreachable!(),
            RefState::Shared(1) => self.refcell.state.set(RefState::Unshared),
            RefState::Shared(n) => self.refcell.state.set(RefState::Shared(n - 1)),
        }
    }
}

// We need DeRefMut otherwise they can just have the Ref but not the T lol.
impl<T> std::ops::DerefMut for RefMut<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        // SAFETY
        // a RefMut is only created if no other references have been given out.
        // once it is given out, state is set to Exclusive, so no future references are given out.
        // so we have an exclusive lease on the inner value, so mutable deref is fine.
        unsafe { &mut *self.refcell.value.get() }
    }
}

impl<T> Drop for RefMut<'_, T> {
    fn drop(&mut self) {
        match self.refcell.state.get() {
            RefState::Shared(_) | RefState::Unshared => unreachable!(),
            RefState::Exclusive => self.refcell.state.set(RefState::Unshared),
        }
    }
}
