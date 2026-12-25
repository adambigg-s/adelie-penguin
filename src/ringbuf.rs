use std::mem;

#[derive(Debug, Copy)]
pub struct RingBuf<const N: usize, T>
{
        idx: usize,
        cap: usize,
        ucount: usize,
        items: [mem::MaybeUninit<T>; N],
}

impl<const N: usize, T> RingBuf<N, T>
{
        pub const fn new() -> Self
        {
                Self {
                        idx: 0,
                        cap: N,
                        ucount: 0,
                        items: [const { mem::MaybeUninit::zeroed() }; N],
                }
        }

        pub const fn cap(&self) -> usize
        {
                self.cap
        }

        pub fn push(&mut self, item: T)
        {
                self.items[self.idx] = mem::MaybeUninit::new(item);
                self.idx = (self.idx + 1) % self.cap;
                self.ucount = (self.ucount + 1).min(self.cap);
        }

        pub fn pop(&mut self) -> T
        {
                debug_assert!(
                        self.ucount != 0,
                        "UndoCount exceeds cap, pop() will return non-chronolgical elements"
                );
                self.idx = (self.idx + self.cap - 1) % self.cap;
                self.ucount -= 1;
                unsafe { self.items[self.idx].assume_init_read() }
        }

        pub fn ring_iter(&self) -> impl Iterator<Item = &T>
        {
                let start = (self.idx + self.cap - self.ucount) % self.cap;
                (0 .. self.ucount)
                        .map(move |shift| unsafe { self.items[(start + shift) % self.cap].assume_init_ref() })
        }
}

impl<const N: usize, T> Default for RingBuf<N, T>
{
        fn default() -> Self
        {
                Self::new()
        }
}

impl<const N: usize, T> Clone for RingBuf<N, T>
where
        T: Copy,
{
        fn clone(&self) -> Self
        {
                *self
        }
}

impl<const N: usize, T> PartialEq for RingBuf<N, T>
where
        T: PartialEq,
{
        fn eq(&self, other: &Self) -> bool
        {
                self.idx == other.idx
                        && self.cap == other.cap
                        && self.ucount == other.ucount
                        && self.ring_iter().zip(other.ring_iter()).all(|(a, b)| a == b)
        }
}

#[cfg(test)]
mod tests
{
        use super::*;

        #[test]
        #[should_panic]
        #[cfg(debug_assertions)]
        fn rb_empty_panics()
        {
                let mut rb = RingBuf::<3, i32>::new();
                rb.pop();
        }

        #[test]
        fn rb_push()
        {
                let mut rb = RingBuf::<3, i32>::new();
                rb.push(1);
                rb.push(2);
                rb.push(3);

                let mut iter = rb.ring_iter();
                assert2::assert!(iter.next() == Some(&1));
                assert2::assert!(iter.next() == Some(&2));
                assert2::assert!(iter.next() == Some(&3));
                assert2::assert!(iter.next() == None);
        }

        #[test]
        fn rb_pop()
        {
                let mut rb = RingBuf::<3, i32>::new();
                rb.push(1);
                rb.push(2);
                rb.push(3);
                assert2::assert!(rb.pop() == 3);
                assert2::assert!(rb.pop() == 2);
                assert2::assert!(rb.pop() == 1);
        }
}
