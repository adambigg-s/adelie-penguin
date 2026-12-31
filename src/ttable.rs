use std::cell;
use std::mem;
use std::time;

use crate::consts::*;
use crate::moves::*;

static mut TTABLE: mem::MaybeUninit<cell::UnsafeCell<TTable>> = mem::MaybeUninit::zeroed();

pub fn stm_ttable() -> &'static mut TTable
{
        unsafe { TTABLE.assume_init_mut().get_mut() }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cutoff
{
        #[default]
        Exact,
        Lower,
        Upper,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Entry
{
        pub hash: u64,
        pub score: i32,
        pub depth: u32,
        pub best: Option<Mv>,
        pub cutoff: Cutoff,
        pub tc: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub struct TTable
{
        inner: [Entry; Self::TABLE_ENTRIES],
        tc: u8,
}

impl TTable
{
        const TABLE_ENTRIES: usize = (TTABLE_SIZE as usize / size_of::<Entry>()).next_power_of_two();
        const HASH_MASK: usize = Self::TABLE_ENTRIES - 1;
        const HASHFULL_SAMPLES: usize = if Self::TABLE_ENTRIES > 1000 { 1000 } else { Self::TABLE_ENTRIES };

        #[inline]
        pub fn get(&mut self, hash: u64) -> Option<Entry>
        {
                let canddiate = self.inner[self.index(hash)];
                if canddiate.hash == hash
                {
                        return Some(canddiate);
                }
                None
        }

        #[inline]
        pub fn set(&mut self, hash: u64, entry: Entry)
        {
                let replace = self.inner[self.index(hash)];
                if replace.tc != entry.tc
                {
                        self.inner[self.index(hash)] = entry;
                }
                if replace.depth <= entry.depth
                {
                        self.inner[self.index(hash)] = entry;
                }
        }

        #[inline]
        pub fn hashfull(&self, tc: u8) -> f32
        {
                self.inner.iter().take(Self::HASHFULL_SAMPLES).filter(|en| en.tc == tc).count() as f32
                        / Self::HASHFULL_SAMPLES as f32
        }

        #[inline]
        pub fn hashfull_any(&self) -> f32
        {
                self.inner.iter().take(Self::HASHFULL_SAMPLES).filter(|en| en.hash != 0).count() as f32
                        / Self::HASHFULL_SAMPLES as f32
        }

        #[inline]
        pub fn tc(&self) -> u8
        {
                self.tc
        }

        #[inline]
        pub fn inc_tc(&mut self) -> u8
        {
                self.tc = self.tc.wrapping_add(1);
                self.tc
        }

        #[inline(always)]
        fn index(&self, hash: u64) -> usize
        {
                hash as usize & Self::HASH_MASK
        }

        #[inline(always)]
        fn score_to_tt(&self, score: i32, ply: u32) -> i32
        {
                todo!()
        }

        #[inline(always)]
        fn score_from_tt(&self, score: i32, ply: u32) -> i32
        {
                todo!()
        }
}

impl TTable
{
        pub fn generate()
        {
                let start = time::Instant::now();
                stm_ttable().inner.iter_mut().for_each(|ele| *ele = Entry::default());
                log::debug!("TTable::gen took {} us", start.elapsed().as_micros());
        }
}

impl Default for &'static TTable
{
        fn default() -> Self
        {
                TTable::generate();
                stm_ttable()
        }
}

#[cfg(test)]
mod tests
{
        use super::*;

        #[test]
        fn entry_mask()
        {
                let table = stm_ttable();
                let max_index = table.index(u64::MAX);
                assert2::assert!(max_index == TTable::TABLE_ENTRIES - 1);
        }

        #[test]
        fn tt_get_set()
        {
                TTable::generate();
                let hash = rand::random();
                let entry = Entry {
                        hash,
                        ..Default::default()
                };
                stm_ttable().set(hash, entry);
                assert2::assert!(stm_ttable().get(hash) == Some(entry));
                assert2::assert!(stm_ttable().get(hash + 1) != Some(entry))
        }
}
