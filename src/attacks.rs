use std::mem;
use std::time;

use crate::attacks_precomp::*;
use crate::enummap::*;
use crate::types::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LineMask
{
        pub lo: Bitboard,
        pub hi: Bitboard,
        pub ext: Bitboard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LineDir
{
        Rank,
        File,
        PosDiag,
        NegDiag,
}

pub use LineDir::*;

pub const LINE_DIRS: [LineDir; 4] = [Rank, File, PosDiag, NegDiag];

impl LineDir
{
        pub fn lo_hi(self) -> (Dir, Dir)
        {
                match self
                {
                        | Rank => (Dir::W, Dir::E),
                        | File => (Dir::N, Dir::S),
                        | PosDiag => (Dir::NW, Dir::SE),
                        | NegDiag => (Dir::NE, Dir::SW),
                }
        }
}

impl From<LineDir> for usize
{
        fn from(value: LineDir) -> Self
        {
                value as usize
        }
}

static mut MVCACHE: mem::MaybeUninit<MvCache> = mem::MaybeUninit::zeroed();

pub fn stm_mvcache() -> &'static MvCache
{
        unsafe { MVCACHE.assume_init_ref() }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MvCache
{
        pub odiff: [EnumMap<4, LineMask, LineDir>; 64],
        pub castle: EnumMap<4, Bitboard, CanCastle>,
        pub n: [Bitboard; 64],
        pub k: [Bitboard; 64],
        pub bp: [Bitboard; 64],
        pub wp: [Bitboard; 64],
        pub bpa: [Bitboard; 64],
        pub wpa: [Bitboard; 64],
        pub between: [[Bitboard; 64]; 64],
        pub through: [[Bitboard; 64]; 64],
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
                        MVCACHE.assume_init_mut().odiff = odiff_masks();
                        MVCACHE.assume_init_mut().castle = castle_mask();
                        MVCACHE.assume_init_mut().n = knight_attack();
                        MVCACHE.assume_init_mut().k = king_attack();
                        MVCACHE.assume_init_mut().bp = bpawn_move();
                        MVCACHE.assume_init_mut().wp = wpawn_move();
                        MVCACHE.assume_init_mut().bpa = bpawn_attack();
                        MVCACHE.assume_init_mut().wpa = wpawn_attack();
                        MVCACHE.assume_init_mut().between = btwn_boards();
                        MVCACHE.assume_init_mut().through = thrgh_boards();
                }

                log::info!("MvCache::gen took {} us", start.elapsed().as_micros());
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
                                        | Black =>
                                        {
                                                self.line_attack(occ, &self.odiff[t.as_offset()][File])
                                                        & self.bp[t.as_offset()]
                                        }
                                        | White =>
                                        {
                                                self.line_attack(occ, &self.odiff[t.as_offset()][File])
                                                        & self.wp[t.as_offset()]
                                        }
                                }
                        }
                        | Rook =>
                        {
                                self.line_attack(occ, &self.odiff[t.as_offset()][Rank])
                                        | self.line_attack(occ, &self.odiff[t.as_offset()][File])
                        }
                        | Bishop =>
                        {
                                self.line_attack(occ, &self.odiff[t.as_offset()][PosDiag])
                                        | self.line_attack(occ, &self.odiff[t.as_offset()][NegDiag])
                        }
                        | Queen =>
                        {
                                self.line_attack(occ, &self.odiff[t.as_offset()][Rank])
                                        | self.line_attack(occ, &self.odiff[t.as_offset()][File])
                                        | self.line_attack(occ, &self.odiff[t.as_offset()][PosDiag])
                                        | self.line_attack(occ, &self.odiff[t.as_offset()][NegDiag])
                        }

                        | _ => Bitboard::NULL,
                }
        }

        #[inline(always)]
        fn line_attack(&self, occ: Bitboard, mask: &LineMask) -> Bitboard
        {
                let lo = mask.lo & occ;
                let hi = mask.hi & occ;

                let msb = 1_u64 << 63 >> (lo | 1).leading_zeros();
                let odiff = *hi ^ (hi.wrapping_sub(msb));

                mask.ext & odiff
        }
}
