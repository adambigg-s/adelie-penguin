use std::mem;
use std::time;

use crate::enummap::*;
use crate::moves_precomp::*;
use crate::types::*;

static mut MVCACHE: mem::MaybeUninit<MvCache> = mem::MaybeUninit::zeroed();

pub fn stm_mvcache() -> &'static MvCache
{
        unsafe { MVCACHE.assume_init_ref() }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MvCache
{
        pub r: [Bitboard; 64],
        pub b: [Bitboard; 64],
        pub n: [Bitboard; 64],
        pub k: [Bitboard; 64],
        pub bp: [Bitboard; 64],
        pub wp: [Bitboard; 64],
        pub bpa: [Bitboard; 64],
        pub wpa: [Bitboard; 64],
        pub castle: EnumMap<4, Bitboard, CanCastle>,

        pub bnb: [[Bitboard; 64]; 64],
        pub between: [[Bitboard; 64]; 64],
        pub through: [[Bitboard; 64]; 64],
        pub manhat_dist: [u8; 64],
}

impl Default for &'static MvCache
{
        fn default() -> Self
        {
                MvCache::generate();
                stm_mvcache()
        }
}

impl MvCache
{
        pub fn generate()
        {
                let start = time::Instant::now();

                unsafe {
                        MVCACHE.assume_init_mut().r = rook_attack();
                        MVCACHE.assume_init_mut().b = bisohp_attack();
                        MVCACHE.assume_init_mut().n = knight_attack();
                        MVCACHE.assume_init_mut().k = king_attack();
                        MVCACHE.assume_init_mut().bp = bpawn_move();
                        MVCACHE.assume_init_mut().wp = wpawn_move();
                        MVCACHE.assume_init_mut().bpa = bpawn_attack();
                        MVCACHE.assume_init_mut().wpa = wpawn_attack();
                        MVCACHE.assume_init_mut().castle = castle_mask();
                        MVCACHE.assume_init_mut().bnb = bnb_boards();
                        MVCACHE.assume_init_mut().between = btwn_boards();
                        MVCACHE.assume_init_mut().through = thrgh_boards();
                        MVCACHE.assume_init_mut().manhat_dist = mnht_dist();
                }

                log::debug!("MvCache::gen took {} us", start.elapsed().as_micros());
        }

        #[inline]
        pub fn pawn_attack(&self, p: Piece, t: Tile) -> Bitboard
        {
                match p.side
                {
                        | Black => self.bpa[t.as_offset()],
                        | White => self.wpa[t.as_offset()],
                }
        }

        #[inline]
        pub fn jump_attack(&self, p: Piece, t: Tile) -> Bitboard
        {
                match p.class
                {
                        | King => self.k[t.as_offset()],
                        | Knight => self.n[t.as_offset()],
                        | _ => Bitboard::NULL,
                }
        }

        #[inline]
        pub fn slide_attack(&self, p: Piece, t: Tile, occ: Bitboard) -> Bitboard
        {
                match p.class
                {
                        | Pawn =>
                        {
                                match p.side
                                {
                                        | Black => self.blockers(self.bp[t.as_offset()], t, occ),
                                        | White => self.blockers(self.wp[t.as_offset()], t, occ),
                                }
                        }
                        | Rook => self.blockers(self.r[t.as_offset()], t, occ),
                        | Bishop => self.blockers(self.b[t.as_offset()], t, occ),
                        | Queen => self.blockers(self.r[t.as_offset()] | self.b[t.as_offset()], t, occ),
                        | _ => Bitboard::NULL,
                }
        }

        #[inline(always)]
        fn blockers(&self, bb: Bitboard, t: Tile, occ: Bitboard) -> Bitboard
        {
                let mut ts = bb;
                for b in bb & occ
                {
                        ts &= !self.bnb[t.as_offset()][b.as_offset()];
                }
                ts
        }
}
