// Cow (https://doc.rust-lang.org/std/borrow/enum.Cow.html)
// A clone-on-write smart pointer.
//
// Is an enum that could be Borrowed or Owned. When is Borrowed, it contains a pointer to a type T
// while when is Owned, it contains the type T itself.
//
// useful in String ops when you have to read most of the time but sometimes you need to modify it.

// fn escape<'a>(s: &'a str) -> Cow<'a, str> {
//     // ' => \'
//     // " => \"
//     // foo => foo
//     if already_escaped(s) {
//         Cow::Borrow(s)
//     } else {
//         let mut string = s.to_string();
//         // do something to string (add \)
//         Cow::Owned(string);
//     }
// }
