use std::mem;
use std::time;

use crate::consts::*;
use crate::moves::*;

static mut TTABLE: mem::MaybeUninit<TTable> = mem::MaybeUninit::zeroed();

pub fn stm_ttable() -> &'static mut TTable
{
        unsafe { TTABLE.assume_init_mut() }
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
        pub eval: i32,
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

        pub fn get(&mut self, hash: u64) -> Option<Entry>
        {
                let canddiate = self.inner[self.index(hash)];
                if canddiate.hash == hash
                {
                        return Some(canddiate);
                }
                None
        }

        pub fn set(&mut self, hash: u64, entry: Entry)
        {
                self.inner[self.index(hash)] = entry;
        }

        pub fn utilization(&self, tc: u8) -> f64
        {
                self.inner.iter().take(1000).filter(|en| en.tc == tc).count() as f64 / 1000.0
        }

        pub fn tc(&self) -> u8
        {
                self.tc
        }

        pub fn inc_tc(&mut self) -> u8
        {
                self.tc = self.tc.wrapping_add(1);
                self.tc
        }

        fn index(&self, hash: u64) -> usize
        {
                hash as usize & Self::HASH_MASK
        }
}

impl TTable
{
        pub fn generate()
        {
                let start = time::Instant::now();
                stm_ttable().inner.iter_mut().for_each(|ele| *ele = Entry::default());
                log::debug!("TTable::init took {} us", start.elapsed().as_micros());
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
