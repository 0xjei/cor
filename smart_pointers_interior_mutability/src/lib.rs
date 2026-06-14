// Smart Pointers & Interior Mutability
//
// - std::cell (https://doc.rust-lang.org/stable/std/cell/)
//   Shareable Mutable Containers
//   you share a reference and you can mutate! This is different from aliasing & mutability concepts at compiler level.
//   sometimes they are too strict and is required to permit mutability in a controlled manner.
//   this is referred to interior mutability.
//   You can use:
//   - Cell (https://doc.rust-lang.org/stable/std/cell/struct.Cell.html)
//     you can manipulate (change, copy, etc) the data inside the Cell but you cannot get a pointer to it!
//     this makes sense since nobody will have a pointer to it and becomes safe to mutate!
//     Cell does not implement Sync. You cannot give away your reference to a different thread.
//     everything is enforced at compile time.
//   - RefCell (https://doc.rust-lang.org/stable/std/cell/struct.RefCell.html)
//   - Mutex (https://doc.rust-lang.org/std/sync/struct.Mutex.html)

pub mod cell;
pub mod cow;
pub mod rc;
pub mod refcell;
