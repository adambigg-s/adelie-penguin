use std::marker;
use std::ops;

#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumMap<const N: usize, T, I>(([T; N], marker::PhantomData<I>));

impl<const N: usize, T, I> EnumMap<N, T, I>
{
        #[inline]
        pub fn inner(&self) -> &[T; N]
        {
                &self.0.0
        }
}

impl<const N: usize, T, I> ops::Index<I> for EnumMap<N, T, I>
where
        I: Into<usize>,
{
        type Output = T;

        #[inline]
        fn index(&self, index: I) -> &Self::Output
        {
                &self.0.0[index.into()]
        }
}

impl<const N: usize, T, I> ops::IndexMut<I> for EnumMap<N, T, I>
where
        I: Into<usize>,
{
        #[inline]
        fn index_mut(&mut self, index: I) -> &mut Self::Output
        {
                &mut self.0.0[index.into()]
        }
}

impl<const N: usize, T, I> Default for EnumMap<N, T, I>
where
        T: Default + Copy,
{
        fn default() -> Self
        {
                Self(([T::default(); N], marker::PhantomData))
        }
}

#[cfg(test)]
mod tests
{
        use super::*;

        #[rustfmt::skip]
        enum TestEnum { A, B, C, }

        use TestEnum::*;

        impl From<TestEnum> for usize
        {
                fn from(value: TestEnum) -> Self
                {
                        value as usize
                }
        }

        #[test]
        fn em_get_set()
        {
                let mut em = EnumMap::<3, i32, TestEnum>::default();
                em[A] = 1;
                em[B] = 2;
                em[C] = 3;
                assert2::assert!(em[A] == 1);
                assert2::assert!(em[B] == 2);
                assert2::assert!(em[C] == 3);
        }
}
