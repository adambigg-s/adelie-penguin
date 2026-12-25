use std::mem;
use std::time;

use rand::Rng;
use rand::SeedableRng;
use rand::rngs;

use crate::consts::*;
use crate::enummap::*;
use crate::types::*;

static mut ZOBRIST: mem::MaybeUninit<Zobrist> = mem::MaybeUninit::zeroed();

pub fn stm_zobrist() -> &'static Zobrist
{
        unsafe { ZOBRIST.assume_init_ref() }
}

// https://en.wikipedia.org/wiki/Zobrist_hashing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Zobrist
{
        pub pieces: EnumMap<UNIQUE_SIDES, [EnumMap<UNIQUE_CLASSES, u64, Class>; 64], Side>,
        pub castle: EnumMap<UNIQUE_CASTLES, u64, CanCastle>,
        pub side: EnumMap<UNIQUE_SIDES, u64, Side>,
        pub ep: [u64; 64],
}

impl Zobrist
{
        fn generate()
        {
                let start = time::Instant::now();
                let mut rng = rngs::SmallRng::seed_from_u64(ZOBRIST_SEED);

                unsafe {
                        for s in SIDES
                        {
                                for i in 0 .. 64
                                {
                                        for c in CLASSES
                                        {
                                                ZOBRIST.assume_init_mut().pieces[s][i][c] = rng.next_u64();
                                        }
                                }
                                ZOBRIST.assume_init_mut().side[s] = rng.next_u64();
                        }

                        for c in CAN_CASTLE
                        {
                                ZOBRIST.assume_init_mut().castle[c] = rng.next_u64();
                        }

                        for i in 0 .. 64
                        {
                                ZOBRIST.assume_init_mut().ep[i] = rng.next_u64();
                        }
                }

                log::debug!("Zobrist::gen took {} us", start.elapsed().as_micros());
        }
}

impl Default for &'static Zobrist
{
        fn default() -> Self
        {
                Zobrist::generate();
                stm_zobrist()
        }
}
