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
        pub pieces: EnumMap<UNIQUE_SIDES, EnumMap<UNIQUE_CLASSES, [u64; 64], Class>, Side>,
        pub castle: EnumMap<UNIQUE_CASTLES, u64, CanCastle>,
        pub side: EnumMap<UNIQUE_SIDES, u64, Side>,
        pub ep: [u64; 64],
}

impl Zobrist
{
        pub fn generate()
        {
                let start = time::Instant::now();
                let mut rng = rngs::SmallRng::seed_from_u64(ZOBRIST_SEED);

                unsafe {
                        for s in SIDES
                        {
                                for c in CLASSES
                                {
                                        for i in 0 .. 64
                                        {
                                                ZOBRIST.assume_init_mut().pieces[s][c][i] = rng.next_u64();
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

#[cfg(test)]
mod tests
{
        use super::*;
        use crate::attacks::*;
        use crate::chess::*;
        use crate::moves::*;

        #[test]
        fn hash_is_accurate() -> anyhow::Result<()>
        {
                MvCache::generate();
                Zobrist::generate();

                let mut pos = Position::start_pos();
                let control = pos;

                for _ in 0 .. 100
                {
                        let mvs = pos.mvs();
                        if mvs.is_empty()
                        {
                                continue;
                        }
                        let mv = mvs
                                .get(rand::random_range(0 .. mvs.len()))
                                .copied()
                                .ok_or_else(|| anyhow::anyhow!("No moves avaliable"))?;
                        pos.make_mv(mv);
                }

                assert2::assert!(pos.board != control.board);
                assert2::assert!(pos.scratch_hash() == pos.hash);

                Ok(())
        }

        #[test]
        fn hash_is_path_independent() -> anyhow::Result<()>
        {
                MvCache::generate();
                Zobrist::generate();

                let mut a = Position::start_pos();
                let mut b = Position::start_pos();

                a.make_mv(Mv::infer_kind(&a, "a2a3")?);
                a.make_mv(Mv::infer_kind(&a, "h7h5")?);
                a.make_mv(Mv::infer_kind(&a, "b1c3")?);

                b.make_mv(Mv::infer_kind(&a, "b1c3")?);
                b.make_mv(Mv::infer_kind(&a, "h7h5")?);
                b.make_mv(Mv::infer_kind(&a, "a2a3")?);

                assert2::assert!(a.hash == b.hash);

                Ok(())
        }
}
