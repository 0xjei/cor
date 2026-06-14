// At the core of all of these types that provide shared mutability
// there's a special Cell type called UnsafeCell (https://doc.rust-lang.org/std/cell/struct.UnsafeCell.html)
//
// Remember that in Rust you are NEVER allowed to cast a shared reference to an exclusive reference.

use std::cell::UnsafeCell;

pub struct Cell<T> {
    value: UnsafeCell<T>,
}

// we never give away a reference, we use always Copy with Cell.
impl<T> Cell<T> {
    pub fn new(value: T) -> Self {
        Cell {
            value: UnsafeCell::new(value),
        }
    }

    pub fn set(&self, value: T) {
        // SAFETY: we know no-one else is concurrently mutating self.value (because !Sync)
        // SAFETY: we know we're not invalidating any references, because we never give any out
        unsafe { *self.value.get() = value };
    }

    pub fn get(&self) -> T
    where
        T: Copy, // idiomatic Rust way is to put guards only where needed.
    {
        // SAFETY: we know no-one else is concurrently modifying this value, since only this thread can
        // mutate (because !Sync), and it is executing this function instead.
        unsafe { *self.value.get() }
    }
}

// Implied by UnsafeCell
// impl<T> !Sync for Cell<T> {}

// #[cfg(test)]
// mod test {
//     use super::Cell;

//     // this is exactly what Cell defends you against.
//     #[test]
//     fn bad() {
//         use std::sync::Arc;
//         use std::thread;

//         let x = Arc::new(Cell::new(42));
//         let x1 = Arc::clone(&x);

//         // even if we have unsafe inside set(), having two references to change
//         // the same value, is not okay (UnsafeCell cannot be shared between threads
//         // safely - is not Sync).
//         thread::spawn(|| {
//             x1.set(43);
//         });

//         let x2 = Arc::clone(&x);

//         thread::spawn(|| {
//             x2.set(44);
//         });
//     }

//     #[test]
//     fn bad2() {
//         let x = Cell::new(vec![42]);

//         // once I call the set below, the vec is gone.
//         // it returns a Copy always, not a reference to the internal value!
//         let first = &x.get()[0];
//         x.set(vec![]);
//         eprintln!("{}", first);
//     }
// }
