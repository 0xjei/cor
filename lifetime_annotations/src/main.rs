// All of the things we have implemented down below exists in the standard library.
// https://doc.rust-lang.org/std/primitive.str.html#method.split

// ----------------------------------------------------------------------------------------------

// Having multiple lifetimes is pretty rare. It happens when you don't want to tie them together.
// Lifetimes lives for as long as they do.
// If I specify 'a for a value, I want it to live till 'a.
// They are important to tell how long these pointers must live for.
// The Heap things get dropped at the end (Drop trait) so they have a "lifetime".
// #[derive(Debug)]
// pub struct StrSplit<'a> {
//    remainder: Option<&'a str>,
//    delimiter: &'a str,
// }

// #[derive(Debug)]
// pub struct StrSplit<'haystack, 'delimiter> {
//     remainder: Option<&'haystack str>,
//     delimiter: &'delimiter str,
// }

// Let's try to make it now not a str the delimiter but generic over D.
// D is a generic, not a lifetime.
// We have a generic StrSplit implementation that it works for anything that can find itself in a String.
#[derive(Debug)]
pub struct StrSplit<'haystack, D> {
    remainder: Option<&'haystack str>,
    delimiter: D,
}

// str -> [char] // stack allocated data
// &str -> &[char] // reference to stack allocated data
// String -> Vec<char> // heap allocated and dynamically change
//
// String -> &str // trivial to get a reference from String to str (cheap -- use as_ref())
// &str -> String // you need to do a Heap allocation and copy allocator over (expensive -- use memcpy() similar to clone())
//
// if I try to use String instead of &str on the delimiter above, I might get troubles since embedded devices do not have an Heap.
// this would result in making my library not compatible with them, since they cannot allocate on Heap!

impl<'haystack, D> StrSplit<'haystack, D> {
    // The haystack & delimiter references must live as long as the StrSplit reference
    // The duration is 'a (tick-ei) lifetime (they are basically types).
    pub fn new(haystack: Option<&'haystack str>, delimiter: D) -> Self {
        Self {
            remainder: haystack,
            delimiter,
        }
    }
}

// Delimiter is a trait that must be implemented for each type that D wants to support.
// This will make us able to add more types than just &str for the delimiter.
pub trait Delimiter {
    // This take a generic D and a string, it returns an option with 2 numbers
    // first is the start, the second is where it ends.
    fn find_next(&self, s: &str) -> Option<(usize, usize)>;
}

impl Delimiter for &str {
    // &self here is a reference to &str.
    fn find_next(&self, s: &str) -> Option<(usize, usize)> {
        // s.find(self) is basically finding the start of the string self (delimiter) inside the string s.
        // it returns the Option of the position where is found. If None, okay but if is Some, I want
        // to change the content.
        // s is what we are searching into with delimiter self.
        // Therefore, doing start + self.len() gives start of the delimiter plus the length of the delimiter.
        // self is the delimiter!
        s.find(self).map(|start| (start, start + self.len()))
    }
}

impl Delimiter for char {
    // &self here is a reference to char.
    fn find_next(&self, s: &str) -> Option<(usize, usize)> {
        s.char_indices()
            .find(|(_, c)| c == self)
            .map(|(start, _)| (start, start + self.len_utf8())) // because we use bytes.
    }
}

// This impl block is generic over any lifetime 'a
impl<'haystack, D> Iterator for StrSplit<'haystack, D>
where
    D: Delimiter,
{
    type Item = &'haystack str;
    fn next(&mut self) -> Option<Self::Item> {
        // without a mutable reference (ref mut) the value is going to be moved out.
        // I need a ref mut because I need to re-assign the value by modifying the existing one.
        // I do not want to clone or move it.
        // I want a reference to the thing I am matching rather than the thing that I am matching itself.
        // I cannot do &mut remainder because this will match Some(&mut T) but I want a mut ref to T not to match them.
        // ref = take a reference to ... (remainder).
        let remainder = self.remainder.as_mut()?;
        if let Some((delim_start, delim_end)) = self.delimiter.find_next(remainder) {
            let until_delimiter = &remainder[..delim_start];
            // the type of remainder is &mut &'a str but the right hand side is &'a str.
            // I cannot assign, they are not the same type.
            // That's why I use '*' to dereference.
            *remainder = &remainder[delim_end..];
            Some(until_delimiter)
        } else {
            // take is implemented on Option<T> and takes a mutable ref to the Option and gives back an Option<T>.
            self.remainder.take()
        }
    }
}

// takes a string and a character and gives back the string until the first occurence of that char.
pub fn until_char(s: &str, c: char) -> &str {
    // format!() produces a string and gets back a reference to it.
    // the lifetime would be the same of s (when 'a is in both StrSplit). We need multiple lifetimes
    // now works because they are tied just to the first lifetime (not delimiter).
    StrSplit::new(Some(s), c)
        .next()
        .expect("StrSplit always gives at least one result")
}

#[test]
fn until_char_test() {
    assert_eq!(until_char("hello world", 'o'), "hell");
}

#[test]
fn it_works() {
    let haystack = "a b c d e";
    let letters = StrSplit::new(Some(haystack), " ");
    assert!(letters.eq(vec!["a", "b", "c", "d", "e"].into_iter()));
    // a
    // b
    // c
    // d
    // e
}

#[test]
fn tail() {
    let haystack = "a b c d ";
    let letters = StrSplit::new(Some(haystack), " ");
    assert!(letters.eq(vec!["a", "b", "c", "d", ""].into_iter()));
}

fn main() {}
