// Iterators
// https://doc.rust-lang.org/std/iter/trait.Iterator.html
//
// `Iterator` is a trait. Is a type called `Item` and a different methods as `next()`.
// Intuitivelly, the associated type `Item` is the items that will be yielded by the iterator and,
// `next()` is gonna be called by the thing that drives the iterator and is gonna yield Some(Item)
// until the iterator is going to be exhausted (which at that point yield None and the iterator is exhausted!).

// de-sugaring the for loop
// for x in vec!["a", "b", "c"] {}
//
// below is almost equivalent to for under the hood
// .into_iter() gives back an iterator on something that could be iterated over (e.g., our vec of elements).
// let mut iter = vec!["a", "b", "c"].into_iter();
// while let Some(e) = iter.next() {}

// IntoIterator trait (https://doc.rust-lang.org/std/iter/trait.IntoIterator.html)
// A trait that defines how a type gets converted to an iterator.
//
// For example, for HashMap since we cannot change K values but just V.
// impl<'a, K, V, S, A: Allocator> IntoIterator for &'a mut HashMap<K, V, S, A>
// type Item = (&'a K, &'a mut V)
// type IntoIter = IterMut<'a, K, V>

// Why do we have the former and not the latter?
// You use an associated type, if you expect only one implementation of the trait for a given type.
// If you have an HashMap, there's only one iterator type (K, V), for a Vector (V), etc.
// The latter, the generic type implementation is useful when multiple implementations makes sense for any given type.
// pub trait Iterator {
//     type Item;
//     fn next(&mut self) -> Option<Self::Item>;
// }

// pub trait Iterator<Item> {
//     fn next(&mut self) -> Option<Item>;
// }

// non-iter vs iter in for loops
// let vs = [1, 2, 3];
// for v in vs {
//     // consumes vs, owned v
// }
// for v in vs.iter() {
//     // borrows vs, & to v
// }
// for v in &vs {
//     // equivalent to vs.iter()
// }

// ------------------------------------------------------------

// Today we are looking at `flatten()` (https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.flatten)
// This method is useful for iterating over an iterator of iterators (e.g., vector of vectors).
// Nested iterators need the same Type & it only recursive one-level!
// Let's try to implement it!
//
// The approach we implemented works infinitely since consumes whenever you call next() or next_back() (see inf test).

// To make flatten be called with the .flatten(), we need to use an extension trait.
pub trait IteratorExt: Iterator + Sized {
    fn our_flatten(self) -> Flatten<Self>
    where
        Self::Item: IntoIterator;
}

impl<T> IteratorExt for T
where
    T: Iterator + Sized,
{
    fn our_flatten(self) -> Flatten<Self>
    where
        Self::Item: IntoIterator,
    {
        flatten(self)
    }
}

pub fn flatten<I>(iter: I) -> Flatten<I::IntoIter>
where
    I: IntoIterator,
    I::Item: IntoIterator,
{
    Flatten::new(iter.into_iter())
}

// O because is the type of Outer iterator
pub struct Flatten<O>
where
    O: Iterator,
    O::Item: IntoIterator,
{
    outer: O,
    // we need both even if we don't have DoubleEndedIterator.
    // there's no way to specify the back_iter as optional.
    front_iter: Option<<O::Item as IntoIterator>::IntoIter>,
    back_iter: Option<<O::Item as IntoIterator>::IntoIter>,
}

impl<O> Flatten<O>
where
    O: Iterator,
    O::Item: IntoIterator,
{
    fn new(iter: O) -> Self {
        Flatten {
            outer: iter,
            front_iter: None,
            back_iter: None,
        }
    }
}

// We are saying that the outer thing (O) is an Iterator and
// the items of that iterator (O::Item) to implement IntoIterator
// so we can later iterate over them.
impl<O> Iterator for Flatten<O>
where
    O: Iterator,
    <O as Iterator>::Item: IntoIterator,
{
    type Item = <O::Item as IntoIterator>::Item;
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(ref mut front_iter) = self.front_iter {
                if let Some(i) = front_iter.next() {
                    return Some(i);
                }
                self.front_iter = None;
            }
            // if we are walking forward and the outer iter gives another element,
            // we just set the front iter and we keep going.
            if let Some(next_iter) = self.outer.next() {
                self.front_iter = Some(next_iter.into_iter());
            } else {
                // if the outer iterator, stops iterating (no more items).
                // we should look at the back_iterator and if it's None, we return None, else we continue
                // backwords.
                return self.back_iter.as_mut()?.next();
            }
        }
        // This was okay just for flatten one outer item and their inner first items.
        // Two items where just failing (e.g., test two_wide).
        //
        // let inner_item = self.outer.next()?;
        // let mut inner_iter = inner_item.into_iter();
        // inner_iter.next()
    }
}

// flatten also implements some weird traits like DoubleEndedIterator
// (https://doc.rust-lang.org/std/iter/trait.DoubleEndedIterator.html)
// it's an iterator that you can iterate from either ends (you have next() and next_back())
// you can walk basically from either side (forward or backward).
// Let's implement it! :D
//
// IntoIterator as for above introduces a bit of complexity because is basically saying that
// the items returned are expected to return an iterator. And that type of iterator should be
// DoubleEndedIterator as well (in order to call next_back() on it).
//
// IntoIter is the Iterator type for that Item. So, if the Outer thing is an Iterator whose items are vectors
// the IntoIter of vector is a Vector Iterator. And, on that type, we need DoubleEndedIterator.
//
// DoubleEndedIterator implies Iterator (so avoids us to write O: Iterator + DoubleEndedIterator)
//
// The conditions of where (x: cond) are called "bounds". The comma says these must be true.

impl<O> DoubleEndedIterator for Flatten<O>
where
    O: DoubleEndedIterator,
    O::Item: IntoIterator,
    <O::Item as IntoIterator>::IntoIter: DoubleEndedIterator,
{
    fn next_back(&mut self) -> Option<Self::Item> {
        loop {
            // ref mut is needed to avoid moving back_iter (aka consuming, taking ownership of it).
            // if I don't want to use ref mut I should do self.back_iter.as_mut().
            if let Some(ref mut back_iter) = self.back_iter {
                if let Some(i) = back_iter.next_back() {
                    return Some(i);
                }
                self.back_iter = None;
            }
            if let Some(next_back_inner) = self.outer.next_back() {
                self.back_iter = Some(next_back_inner.into_iter());
            } else {
                // the opposite of the above.
                return self.front_iter.as_mut()?.next_back();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty() {
        assert_eq!(flatten(std::iter::empty::<Vec<()>>()).count(), 0)
    }

    #[test]
    fn empty_wide() {
        assert_eq!(flatten(vec![Vec::<()>::new(), vec![], vec![]]).count(), 0)
    }

    #[test]
    fn one_item() {
        assert_eq!(flatten(std::iter::once(vec!["0"])).count(), 1)
    }

    #[test]
    fn two() {
        assert_eq!(flatten(std::iter::once(vec!["0", "1"])).count(), 2)
    }

    #[test]
    fn two_wide() {
        assert_eq!(flatten(vec![vec!["0"], vec!["1"]]).count(), 2)
    }

    // please note that rev() implements DoubleEndedIterator under the hood!
    // therefore, works only on types that implement that trait!
    #[test]
    fn reverse() {
        assert_eq!(
            flatten(std::iter::once(vec!["0", "1"]))
                .rev()
                .collect::<Vec<_>>(),
            vec!["1", "0"]
        )
    }

    #[test]
    fn reverse_wide() {
        assert_eq!(
            flatten(vec![vec!["0"], vec!["1"]])
                .rev()
                .collect::<Vec<_>>(),
            vec!["1", "0"]
        )
    }

    #[test]
    fn both_ends() {
        let mut iter = flatten(vec![vec!["a1", "a2", "a3"], vec!["b1", "b2", "b3"]]);
        assert_eq!(iter.next(), Some("a1"));
        assert_eq!(iter.next_back(), Some("b3"));
        assert_eq!(iter.next(), Some("a2"));
        assert_eq!(iter.next_back(), Some("b2"));
        assert_eq!(iter.next(), Some("a3"));
        assert_eq!(iter.next_back(), Some("b1"));
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next_back(), None);
    }

    #[test]
    fn inf() {
        let mut iter = flatten((0..).map(|i| 0..i));

        // 0 => 0..0 => empty
        // 1 => 0..1 => [0]
        // 2 => 0..2 => [0, 1]
        assert_eq!(iter.next(), Some(0));
        assert_eq!(iter.next(), Some(0));
        assert_eq!(iter.next(), Some(1));
        // next_back() not found because this infinite iterator is NOT double ended.
        // assert_eq!(iter.next_back(), Some(1));
    }

    #[test]
    fn deep() {
        // this makes you able to flatten one more level!
        assert_eq!(flatten(flatten(vec![vec![vec![0, 1]]])).count(), 2);
    }

    #[test]
    fn ext() {
        // this makes you able to flatten one more level!
        assert_eq!(vec![vec![0, 1]].into_iter().our_flatten().count(), 2);
    }
}
