use core::fmt;
use std::mem;
use std::ops;

#[derive(Copy)]
pub struct Stack<const N: usize, T>
{
        len: usize,
        cap: usize,
        items: [mem::MaybeUninit<T>; N],
}

impl<const N: usize, T> Stack<N, T>
{
        pub const fn new() -> Self
        {
                Self {
                        len: 0,
                        cap: N,
                        items: [const { mem::MaybeUninit::zeroed() }; N],
                }
        }

        pub const fn filled(value: T) -> Self
        where
                T: Copy,
        {
                let mut out = Self::new();
                let mut idx = 0;
                while idx < N
                {
                        out.push(value);
                        idx += 1;
                }
                out
        }

        pub const fn from_parts(len: usize, items: [T; N]) -> Self
        where
                T: Copy,
        {
                debug_assert!(len <= N);
                let mut wrapped_items = [mem::MaybeUninit::zeroed(); N];
                let mut idx = 0;
                while idx < N
                {
                        wrapped_items[idx] = mem::MaybeUninit::new(items[idx]);
                        idx += 1;
                }

                Self {
                        len,
                        cap: N,
                        items: wrapped_items,
                }
        }

        pub const fn len(&self) -> usize
        {
                self.len
        }

        pub const fn cap(&self) -> usize
        {
                self.cap
        }

        pub const fn is_empty(&self) -> bool
        {
                self.len == 0
        }

        pub const fn is_full(&self) -> bool
        {
                self.len == N
        }

        pub const fn push(&mut self, item: T)
        {
                debug_assert!(!self.is_full());
                self.items[self.len] = mem::MaybeUninit::new(item);
                self.len += 1;
        }

        pub const fn pop(&mut self) -> T
        {
                debug_assert!(!self.is_empty());
                self.len -= 1;
                unsafe { self.items[self.len].assume_init_read() }
        }

        pub const fn peek(&self) -> &T
        {
                debug_assert!(!self.is_empty());
                unsafe { self.items[self.len - 1].assume_init_ref() }
        }
}

impl<const N: usize, T> Default for Stack<N, T>
{
        fn default() -> Self
        {
                Self::new()
        }
}

impl<const N: usize, T> ops::Index<usize> for Stack<N, T>
{
        type Output = T;

        fn index(&self, index: usize) -> &Self::Output
        {
                unsafe { self.items[index].assume_init_ref() }
        }
}

impl<const N: usize, T> ops::IndexMut<usize> for Stack<N, T>
{
        fn index_mut(&mut self, index: usize) -> &mut Self::Output
        {
                unsafe { self.items[index].assume_init_mut() }
        }
}

impl<const N: usize, T> ops::Deref for Stack<N, T>
{
        type Target = [mem::MaybeUninit<T>];

        fn deref(&self) -> &Self::Target
        {
                &self.items[.. self.len]
        }
}

impl<const N: usize, T> ops::DerefMut for Stack<N, T>
{
        fn deref_mut(&mut self) -> &mut Self::Target
        {
                &mut self.items[.. self.len]
        }
}

impl<const N: usize, T> Clone for Stack<N, T>
where
        T: Copy,
{
        fn clone(&self) -> Self
        {
                *self
        }
}

impl<'s, const N: usize, T> IntoIterator for &'s Stack<N, T>
where
        T: Copy,
{
        type Item = &'s T;

        type IntoIter = StackIter<'s, N, T>;

        fn into_iter(self) -> Self::IntoIter
        {
                StackIter {
                        inner: self,
                        index: 0,
                }
        }
}

impl<const N: usize, T> FromIterator<T> for Stack<N, T>
{
        fn from_iter<I>(iter: I) -> Self
        where
                I: IntoIterator<Item = T>,
        {
                let mut out = Self::new();
                iter.into_iter().for_each(|item| out.push(item));
                out
        }
}

impl<const N: usize, T> PartialEq for Stack<N, T>
where
        T: PartialEq,
{
        fn eq(&self, other: &Self) -> bool
        {
                self.len == other.len
                        && self.cap == other.cap
                        && self.items[0 .. self.len]
                                .iter()
                                .zip(other.items[0 .. other.len].iter())
                                .all(|(a, b)| unsafe { a.assume_init_read() == b.assume_init_read() })
        }
}

pub struct StackIter<'s, const N: usize, T>
{
        inner: &'s Stack<N, T>,
        index: usize,
}

impl<'s, const N: usize, T> Iterator for StackIter<'s, N, T>
where
        T: Copy,
{
        type Item = &'s T;

        fn next(&mut self) -> Option<Self::Item>
        {
                if self.index == self.inner.len
                {
                        return None;
                }

                self.index += 1;
                Some(unsafe { self.inner.items[self.index - 1].assume_init_ref() })
        }
}

impl<const N: usize, T> fmt::Debug for Stack<N, T>
where
        T: fmt::Debug,
{
        fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result
        {
                fmt.debug_struct("Stack")
                        .field("len", &self.len)
                        .field("cap", &self.cap)
                        .field("items", &&self.items[0 .. self.len])
                        .finish()
        }
}

#[cfg(test)]
mod tests
{
        use super::*;

        #[test]
        fn stack_iter()
        {
                let mut stack = Stack::<3, i32>::new();
                stack.push(1);
                stack.push(2);
                stack.push(3);

                let mut iter = stack.into_iter();
                assert2::assert!(iter.next() == Some(&1));
                assert2::assert!(iter.next() == Some(&2));
                assert2::assert!(iter.next() == Some(&3));
                assert2::assert!(stack.is_full());
        }

        #[test]
        fn stack_from_iter()
        {
                let mut stack = Stack::<3, i32>::from_iter([1, 2, 3]);
                assert2::assert!(stack.pop() == 3);
                assert2::assert!(stack.pop() == 2);
                assert2::assert!(stack.pop() == 1);
                assert2::assert!(stack.is_empty());
        }
}
