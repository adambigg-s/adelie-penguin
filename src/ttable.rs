use std::mem;
use std::time;

use crate::consts::*;
use crate::moves::*;

static mut TTABLE: mem::MaybeUninit<TTable> = mem::MaybeUninit::zeroed();

pub fn stm_ttable() -> &'static mut TTable
{
        unsafe { TTABLE.assume_init_mut() }
}

#[derive(Debug, PartialEq, Eq)]
pub struct TTable
{
        inner: [Entry; Self::TABLE_ENTRIES],
}

impl TTable
{
        const TABLE_ENTRIES: usize = (TTABLE_SIZE as usize / size_of::<Entry>()).next_power_of_two();
        const HASH_MASK: usize = Self::TABLE_ENTRIES - 1;

        pub fn get(&mut self, hash: u64) -> Entry
        {
                self.inner[self.index(hash)]
        }

        pub fn set(&mut self, hash: u64, entry: Entry)
        {
                self.inner[self.index(hash)] = entry;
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

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cutoff
{
        #[default]
        Exact,
        Lower,
        Upper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry
{
        pub key: u64,
        pub eval: i32,
        pub depth: u32,
        pub best: Option<Mv>,
        pub cutoff: Cutoff,
}

impl Default for Entry
{
        fn default() -> Self
        {
                Self {
                        key: Default::default(),
                        eval: Default::default(),
                        depth: Default::default(),
                        cutoff: Default::default(),
                        // best: Mv {
                        //         from: Tile::idx(99),
                        //         to: Tile::idx(99),
                        //         kind: Quiet,
                        // },
                        best: None,
                }
        }
}
