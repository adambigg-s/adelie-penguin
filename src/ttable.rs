use std::mem;
use std::time;

use crate::consts::*;

static mut TTABLE: mem::MaybeUninit<TTable> = mem::MaybeUninit::zeroed();

pub fn stm_ttable() -> &'static mut TTable
{
        unsafe { TTABLE.assume_init_mut() }
}

#[derive(Debug, PartialEq, Eq)]
pub struct TTable
{
        inner: [Entry; (TTABLE_SIZE as usize / size_of::<Entry>()).next_power_of_two()],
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

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Entry
{
        x: u8,
}
