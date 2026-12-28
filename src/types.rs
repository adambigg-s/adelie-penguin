use std::cmp;
use std::ops;

use crate::bb;

const _: () = {
        /*
        blank bitboard pattern
        */
        assert!(bb!(
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        )
        .0 == Bitboard::NULL.0);

        /*
        bit indexing order
        */
        assert!("
        0  1  2  3  4  5  6  7
        8  9  10 11 12 13 14 15
        16 17 18 19 20 21 22 23
        24 25 26 27 28 29 30 31
        32 33 34 35 36 37 38 39
        40 41 42 43 44 45 46 47
        48 49 50 51 52 53 54 55
        56 57 58 59 60 61 62 63
        "
        .is_ascii());

        /*
        rank-file ordering
        */
        assert!("
        8 .  .  .  .  .  .  .  .
        7 .  .  .  .  .  .  .  .
        6 .  .  .  .  .  .  .  .
        5 .  .  .  .  .  .  .  .
        4 .  .  .  .  .  .  .  .
        3 .  .  .  .  .  .  .  .
        2 .  .  .  .  .  .  .  .
        1 .  .  .  .  .  .  .  .
        . a  b  c  d  e  f  g  h
        "
        .is_ascii());
};

type Index = u8;
type Board = u64;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side
{
        #[default]
        Black,
        White,
}

pub use Side::*;

impl ops::Not for Side
{
        type Output = Side;

        fn not(self) -> Self::Output
        {
                match self
                {
                        | Black => White,
                        | White => Black,
                }
        }
}

pub const SIDES: [Side; 2] = [Black, White];

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class
{
        #[default]
        Pawn,
        Knight,
        Bishop,
        Rook,
        Queen,
        King,
}

pub use Class::*;

pub const CLASSES: [Class; 6] = [Pawn, Knight, Bishop, Rook, Queen, King];
pub const CLASSES_NONKING: [Class; 5] = [Pawn, Knight, Bishop, Rook, Queen];
pub const CLASSES_NONPAWN: [Class; 5] = [Knight, Bishop, Rook, Queen, King];
pub const CLASSES_PROMO: [Class; 4] = [Knight, Bishop, Rook, Queen];

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Piece
{
        pub side: Side,
        pub class: Class,
}

impl Piece
{
        pub fn new(side: Side, class: Class) -> Self
        {
                Self {
                        side,
                        class,
                }
        }
}

#[repr(u8)]
#[enumflags2::bitflags]
#[allow(unused_qualifications)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CanCastle
{
        BlackQueen,
        BlackKing,
        WhiteQueen,
        WhiteKing,
}

pub use CanCastle::*;

pub const CAN_CASTLE: [CanCastle; 4] = [BlackQueen, BlackKing, WhiteQueen, WhiteKing];
pub const WHITE_CASLTE: [CanCastle; 2] = [BlackQueen, BlackKing];
pub const BLACK_CASTLE: [CanCastle; 2] = [WhiteQueen, WhiteKing];

#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dir { N, S, E, W, NW, NE, SE, SW, }

pub const DIRS: [Dir; 8] = [Dir::N, Dir::S, Dir::E, Dir::W, Dir::NW, Dir::NE, Dir::SE, Dir::SW];

impl ops::Neg for Dir
{
        type Output = Self;

        fn neg(self) -> Self::Output
        {
                match self
                {
                        | Dir::N => Dir::S,
                        | Dir::S => Dir::N,
                        | Dir::E => Dir::W,
                        | Dir::W => Dir::E,
                        | Dir::NW => Dir::SE,
                        | Dir::NE => Dir::SW,
                        | Dir::SE => Dir::NW,
                        | Dir::SW => Dir::NE,
                }
        }
}

impl Dir
{
        pub const fn construct(dx: i8, dy: i8) -> Option<Self>
        {
                if dy != 0 && dx != 0 && dy.abs() != dx.abs()
                {
                        return None;
                }
                #[rustfmt::skip]
                Some(match (dx.signum(), dy.signum())
                {
                        | (0, 1)   => Dir::S,
                        | (0, -1)  => Dir::N,
                        | (1, 0)   => Dir::E,
                        | (-1, 0)  => Dir::W,
                        | (1, 1)   => Dir::SE,
                        | (1, -1)  => Dir::NE,
                        | (-1, 1)  => Dir::SW,
                        | (-1, -1) => Dir::NW,
                        | _ => return None,
                })
        }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bit(Board);

impl Bit
{
        pub const BIT: Bit = Bit(1_u64);
}

impl Bit
{
        pub const fn as_bitboard(self) -> Bitboard
        {
                Bitboard(self.0)
        }
}

impl ops::Not for Bit
{
        type Output = Self;

        fn not(self) -> Self::Output
        {
                Self(!self.0)
        }
}

impl ops::Shl<Tile> for Bit
{
        type Output = Self;

        fn shl(self, rhs: Tile) -> Self::Output
        {
                Self(self.0 << rhs.0)
        }
}

impl ops::Shr<Tile> for Bit
{
        type Output = Self;

        fn shr(self, rhs: Tile) -> Self::Output
        {
                Self(self.0 >> rhs.0)
        }
}

impl ops::Deref for Bit
{
        type Target = Board;

        fn deref(&self) -> &Self::Target
        {
                &self.0
        }
}

impl ops::DerefMut for Bit
{
        fn deref_mut(&mut self) -> &mut Self::Target
        {
                &mut self.0
        }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tile(Index);

#[inline]
pub const fn rf(file: char, rank: u8) -> Tile
{
        let r = 8 - rank;
        let c = file as u8 - b'a';
        Tile(r << 3 | c)
}

#[inline]
pub const fn rc(row: u8, col: u8) -> Tile
{
        let r = row;
        let f = col;
        Tile(r << 3 | f)
}

impl Tile
{
        #[inline]
        pub const fn idx(idx: u8) -> Self
        {
                Self(idx)
        }

        #[inline]
        pub const fn as_bit(self) -> Bit
        {
                Bit(1_u64 << self.0)
        }

        #[inline]
        pub const fn as_offset(self) -> usize
        {
                self.0 as usize
        }

        #[inline]
        pub const fn rank_file(self) -> (u8, char)
        {
                let r = 8 - (self.0 >> 3);
                let f = (self.0 % 8 + b'a') as char;
                (r, f)
        }

        #[inline]
        pub const fn row_col(self) -> (u8, u8)
        {
                let r = self.0 >> 3;
                let c = self.0 % 8;
                (r, c)
        }

        #[inline]
        pub const fn row(self) -> u8
        {
                self.0 >> 3
        }

        #[inline]
        pub const fn col(self) -> u8
        {
                self.0 % 8
        }

        #[inline]
        pub const fn row_bits(self) -> u8
        {
                self.0 & 0b111 << 3
        }

        #[inline]
        pub const fn col_bits(self) -> u8
        {
                self.0 & 0b111
        }

        #[inline]
        pub const fn dir(self, other: Self) -> Option<Dir>
        {
                let dx = other.col() as i8 - self.col() as i8;
                let dy = other.row() as i8 - self.row() as i8;
                Dir::construct(dx, dy)
        }

        #[inline]
        pub const fn dist(self, other: Self) -> u8
        {
                let a = self.row().abs_diff(other.row());
                let b = self.col().abs_diff(other.col());
                if a > b { a } else { b }
        }

        #[inline]
        pub fn cast(self, other: Self) -> Bitboard
        {
                let mut out = Bitboard::NULL;
                let mut o = Bitboard::from_tile(self);
                if let Some(dir) = self.dir(other)
                {
                        for _ in 1 .. self.dist(other)
                        {
                                o = o.shift(dir);
                                out |= o;
                        }
                }
                out
        }

        #[inline]
        pub fn shift(self, dir: Dir) -> Self
        {
                let mut bb = Bitboard::from_tile(self).shift(dir);
                debug_assert!(bb.nonzero());
                bb.pop_end()
        }
}

#[rustfmt::skip]
impl Tile
{
        pub const COL_BITS: u8 = 0b111;
        pub const ROW_BITS: u8 = 0b111 << 3;

        pub const A1: Tile = rf('a', 1); pub const A2: Tile = rf('a', 2);
        pub const A3: Tile = rf('a', 3); pub const A4: Tile = rf('a', 4);
        pub const A5: Tile = rf('a', 5); pub const A6: Tile = rf('a', 6);
        pub const A7: Tile = rf('a', 7); pub const A8: Tile = rf('a', 8);

        pub const B1: Tile = rf('b', 1); pub const B2: Tile = rf('b', 2);
        pub const B3: Tile = rf('b', 3); pub const B4: Tile = rf('b', 4);
        pub const B5: Tile = rf('b', 5); pub const B6: Tile = rf('b', 6);
        pub const B7: Tile = rf('b', 7); pub const B8: Tile = rf('b', 8);

        pub const C1: Tile = rf('c', 1); pub const C2: Tile = rf('c', 2);
        pub const C3: Tile = rf('c', 3); pub const C4: Tile = rf('c', 4);
        pub const C5: Tile = rf('c', 5); pub const C6: Tile = rf('c', 6);
        pub const C7: Tile = rf('c', 7); pub const C8: Tile = rf('c', 8);

        pub const D1: Tile = rf('d', 1); pub const D2: Tile = rf('d', 2);
        pub const D3: Tile = rf('d', 3); pub const D4: Tile = rf('d', 4);
        pub const D5: Tile = rf('d', 5); pub const D6: Tile = rf('d', 6);
        pub const D7: Tile = rf('d', 7); pub const D8: Tile = rf('d', 8);

        pub const E1: Tile = rf('e', 1); pub const E2: Tile = rf('e', 2);
        pub const E3: Tile = rf('e', 3); pub const E4: Tile = rf('e', 4);
        pub const E5: Tile = rf('e', 5); pub const E6: Tile = rf('e', 6);
        pub const E7: Tile = rf('e', 7); pub const E8: Tile = rf('e', 8);

        pub const F1: Tile = rf('f', 1); pub const F2: Tile = rf('f', 2);
        pub const F3: Tile = rf('f', 3); pub const F4: Tile = rf('f', 4);
        pub const F5: Tile = rf('f', 5); pub const F6: Tile = rf('f', 6);
        pub const F7: Tile = rf('f', 7); pub const F8: Tile = rf('f', 8);

        pub const G1: Tile = rf('g', 1); pub const G2: Tile = rf('g', 2);
        pub const G3: Tile = rf('g', 3); pub const G4: Tile = rf('g', 4);
        pub const G5: Tile = rf('g', 5); pub const G6: Tile = rf('g', 6);
        pub const G7: Tile = rf('g', 7); pub const G8: Tile = rf('g', 8);

        pub const H1: Tile = rf('h', 1); pub const H2: Tile = rf('h', 2);
        pub const H3: Tile = rf('h', 3); pub const H4: Tile = rf('h', 4);
        pub const H5: Tile = rf('h', 5); pub const H6: Tile = rf('h', 6);
        pub const H7: Tile = rf('h', 7); pub const H8: Tile = rf('h', 8);
}

impl ops::Not for Tile
{
        type Output = Bitboard;

        fn not(self) -> Self::Output
        {
                !Bitboard::from_tile(self)
        }
}

impl ops::BitAnd<u8> for Tile
{
        type Output = Self;

        fn bitand(self, rhs: u8) -> Self::Output
        {
                Self(self.0 & rhs)
        }
}

impl ops::BitOr<u8> for Tile
{
        type Output = Self;

        fn bitor(self, rhs: u8) -> Self::Output
        {
                Self(self.0 | rhs)
        }
}

impl ops::BitXor<u8> for Tile
{
        type Output = Self;

        fn bitxor(self, rhs: u8) -> Self::Output
        {
                Self(self.0 ^ rhs)
        }
}

impl ops::Deref for Tile
{
        type Target = u8;

        fn deref(&self) -> &Self::Target
        {
                &self.0
        }
}

impl ops::DerefMut for Tile
{
        fn deref_mut(&mut self) -> &mut Self::Target
        {
                &mut self.0
        }
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub struct Bitboard(Board);

#[macro_export]
macro_rules! bb {
    ($($bits:expr)*) => {
            _bb([$($bits),*])
    };
}

pub const fn _bb(bits: [u8; 64]) -> Bitboard
{
        let mut board = 0_u64;
        let mut i = 64;
        while i > 0
        {
                i -= 1;
                board |= (bits[i] as u64) << i;
        }
        Bitboard(board)
}

#[allow(clippy::identity_op)]
impl Bitboard
{
        pub const NULL: Self = bb!(
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        );
        pub const ALL: Self = bb!(
        1 1 1 1 1 1 1 1
        1 1 1 1 1 1 1 1
        1 1 1 1 1 1 1 1
        1 1 1 1 1 1 1 1
        1 1 1 1 1 1 1 1
        1 1 1 1 1 1 1 1
        1 1 1 1 1 1 1 1
        1 1 1 1 1 1 1 1
        );

        pub const FILEA: Self = bb!(
        1 0 0 0 0 0 0 0
        1 0 0 0 0 0 0 0
        1 0 0 0 0 0 0 0
        1 0 0 0 0 0 0 0
        1 0 0 0 0 0 0 0
        1 0 0 0 0 0 0 0
        1 0 0 0 0 0 0 0
        1 0 0 0 0 0 0 0
        );
        pub const FILEB: Self = Self(Self::FILEA.0 << 1);
        pub const FILEC: Self = Self(Self::FILEA.0 << 2);
        pub const FILED: Self = Self(Self::FILEA.0 << 3);
        pub const FILEE: Self = Self(Self::FILEA.0 << 4);
        pub const FILEF: Self = Self(Self::FILEA.0 << 5);
        pub const FILEG: Self = Self(Self::FILEA.0 << 6);
        pub const FILEH: Self = Self(Self::FILEA.0 << 7);

        pub const RANK1: Self = bb!(
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        1 1 1 1 1 1 1 1
        );
        pub const RANK2: Self = Self(Self::RANK1.0 >> (8 * 1));
        pub const RANK3: Self = Self(Self::RANK1.0 >> (8 * 2));
        pub const RANK4: Self = Self(Self::RANK1.0 >> (8 * 3));
        pub const RANK5: Self = Self(Self::RANK1.0 >> (8 * 4));
        pub const RANK6: Self = Self(Self::RANK1.0 >> (8 * 5));
        pub const RANK7: Self = Self(Self::RANK1.0 >> (8 * 6));
        pub const RANK8: Self = Self(Self::RANK1.0 >> (8 * 7));

        pub const DIAGPLUS: Self = bb!(
        0 0 0 0 0 0 0 1
        0 0 0 0 0 0 1 0
        0 0 0 0 0 1 0 0
        0 0 0 0 1 0 0 0
        0 0 0 1 0 0 0 0
        0 0 1 0 0 0 0 0
        0 1 0 0 0 0 0 0
        1 0 0 0 0 0 0 0
        );
        pub const DIAGMINUS: Self = bb!(
        1 0 0 0 0 0 0 0
        0 1 0 0 0 0 0 0
        0 0 1 0 0 0 0 0
        0 0 0 1 0 0 0 0
        0 0 0 0 1 0 0 0
        0 0 0 0 0 1 0 0
        0 0 0 0 0 0 1 0
        0 0 0 0 0 0 0 1
        );
}

impl Bitboard
{
        #[inline]
        pub const fn idx(idx: u8) -> Self
        {
                Self(1_u64 << idx)
        }

        #[inline]
        pub const fn literal(lit: u64) -> Self
        {
                Self(lit)
        }

        #[inline]
        pub const fn from_bit(bit: Bit) -> Self
        {
                Self(bit.0)
        }

        #[inline]
        pub const fn from_tile(tile: Tile) -> Self
        {
                Self(1_u64 << tile.0)
        }

        #[inline]
        pub const fn rf(file: char, rank: u8) -> Self
        {
                Self(1_u64 << rf(file, rank).0)
        }

        #[inline]
        pub const fn rc(row: u8, col: u8) -> Self
        {
                Self(1_u64 << rc(row, col).0)
        }

        #[inline]
        pub const fn zero(self) -> bool
        {
                self.0 == 0
        }

        #[inline]
        pub const fn nonzero(self) -> bool
        {
                !self.zero()
        }

        #[inline]
        pub fn shift(self, dir: Dir) -> Self
        {
                #[rustfmt::skip]
                match dir
                {
                        | Dir::N  => self >> 8_u64,
                        | Dir::S  => self << 8_u64,
                        | Dir::E  => (self & !Self::FILEH) << 1_u64,
                        | Dir::W  => (self & !Self::FILEA) >> 1_u64,
                        | Dir::NW => (self & !Self::FILEA) >> (9_u64),
                        | Dir::NE => (self & !Self::FILEH) >> (7_u64),
                        | Dir::SE => (self & !Self::FILEH) << (9_u64),
                        | Dir::SW => (self & !Self::FILEA) << (7_u64),
                }
        }

        #[inline]
        pub const fn count(self) -> u8
        {
                self.0.count_ones() as u8
        }

        #[inline]
        pub const fn msb(self) -> u8
        {
                self.0.leading_zeros() as u8
        }

        #[inline]
        pub const fn lsb(self) -> u8
        {
                self.0.trailing_zeros() as u8
        }

        #[inline]
        pub const fn pop_end(&mut self) -> Tile
        {
                let b = self.0.trailing_zeros();
                self.0 &= self.0 - 1;
                Tile::idx(b as u8)
        }

        #[inline]
        pub const fn pop_front(&mut self) -> Tile
        {
                let b = self.0.leading_zeros();
                self.0 ^= 1_u64 >> b;
                Tile::idx(b as u8)
        }
}

pub const RANKS: [Bitboard; 8] = [
        Bitboard::RANK1,
        Bitboard::RANK2,
        Bitboard::RANK3,
        Bitboard::RANK4,
        Bitboard::RANK5,
        Bitboard::RANK6,
        Bitboard::RANK7,
        Bitboard::RANK8,
];

pub const FILES: [Bitboard; 8] = [
        Bitboard::FILEA,
        Bitboard::FILEB,
        Bitboard::FILEC,
        Bitboard::FILED,
        Bitboard::FILEE,
        Bitboard::FILEF,
        Bitboard::FILEG,
        Bitboard::FILEH,
];

impl ops::Not for Bitboard
{
        type Output = Self;

        fn not(self) -> Self::Output
        {
                Self(!self.0)
        }
}

impl ops::Add<Self> for Bitboard
{
        type Output = Self;

        fn add(self, rhs: Self) -> Self::Output
        {
                Self(self.0 + rhs.0)
        }
}

impl ops::Sub<Self> for Bitboard
{
        type Output = Self;

        fn sub(self, rhs: Self) -> Self::Output
        {
                Self(self.0 - rhs.0)
        }
}

impl ops::BitAnd<Self> for Bitboard
{
        type Output = Self;

        fn bitand(self, rhs: Self) -> Self::Output
        {
                Self(self.0 & rhs.0)
        }
}

impl ops::BitAndAssign<Self> for Bitboard
{
        fn bitand_assign(&mut self, rhs: Self)
        {
                self.0 &= rhs.0
        }
}

impl ops::BitOr<Self> for Bitboard
{
        type Output = Self;

        fn bitor(self, rhs: Self) -> Self::Output
        {
                Self(self.0 | rhs.0)
        }
}

impl ops::BitOrAssign<Self> for Bitboard
{
        fn bitor_assign(&mut self, rhs: Self)
        {
                self.0 |= rhs.0
        }
}

impl ops::BitXor<Self> for Bitboard
{
        type Output = Self;

        fn bitxor(self, rhs: Self) -> Self::Output
        {
                Self(self.0 ^ rhs.0)
        }
}

impl ops::BitXorAssign<Self> for Bitboard
{
        fn bitxor_assign(&mut self, rhs: Self)
        {
                self.0 ^= rhs.0
        }
}

impl ops::BitAnd<Tile> for Bitboard
{
        type Output = Self;

        fn bitand(self, rhs: Tile) -> Self::Output
        {
                Self(self.0 & *rhs.as_bit())
        }
}

impl ops::BitAndAssign<Tile> for Bitboard
{
        fn bitand_assign(&mut self, rhs: Tile)
        {
                self.0 &= *rhs.as_bit()
        }
}

impl ops::BitOr<Tile> for Bitboard
{
        type Output = Self;

        fn bitor(self, rhs: Tile) -> Self::Output
        {
                Self(self.0 | *rhs.as_bit())
        }
}

impl ops::BitOrAssign<Tile> for Bitboard
{
        fn bitor_assign(&mut self, rhs: Tile)
        {
                self.0 |= *rhs.as_bit()
        }
}

impl ops::BitXor<Tile> for Bitboard
{
        type Output = Self;

        fn bitxor(self, rhs: Tile) -> Self::Output
        {
                Self(self.0 ^ *rhs.as_bit())
        }
}

impl ops::BitXorAssign<Tile> for Bitboard
{
        fn bitxor_assign(&mut self, rhs: Tile)
        {
                self.0 ^= *rhs.as_bit()
        }
}

impl ops::Shl<u64> for Bitboard
{
        type Output = Self;

        fn shl(self, rhs: u64) -> Self::Output
        {
                Self(self.0 << rhs)
        }
}

impl ops::Shr<u64> for Bitboard
{
        type Output = Self;

        fn shr(self, rhs: u64) -> Self::Output
        {
                Self(self.0 >> rhs)
        }
}

impl ops::BitAnd<u64> for Bitboard
{
        type Output = Self;

        fn bitand(self, rhs: u64) -> Self::Output
        {
                Self(self.0 & rhs)
        }
}

impl ops::BitAndAssign<u64> for Bitboard
{
        fn bitand_assign(&mut self, rhs: u64)
        {
                self.0 &= rhs
        }
}

impl ops::BitOr<u64> for Bitboard
{
        type Output = Self;

        fn bitor(self, rhs: u64) -> Self::Output
        {
                Self(self.0 | rhs)
        }
}

impl ops::BitOrAssign<u64> for Bitboard
{
        fn bitor_assign(&mut self, rhs: u64)
        {
                self.0 |= rhs
        }
}

impl ops::BitXor<u64> for Bitboard
{
        type Output = Self;

        fn bitxor(self, rhs: u64) -> Self::Output
        {
                Self(self.0 ^ rhs)
        }
}

impl ops::BitXorAssign<u64> for Bitboard
{
        fn bitxor_assign(&mut self, rhs: u64)
        {
                self.0 ^= rhs
        }
}

impl ops::Deref for Bitboard
{
        type Target = Board;

        fn deref(&self) -> &Self::Target
        {
                &self.0
        }
}

impl ops::DerefMut for Bitboard
{
        fn deref_mut(&mut self) -> &mut Self::Target
        {
                &mut self.0
        }
}

impl PartialEq<Board> for Bitboard
{
        fn eq(&self, other: &Board) -> bool
        {
                &self.0 == other
        }
}

impl PartialOrd<Board> for Bitboard
{
        fn partial_cmp(&self, other: &Board) -> Option<cmp::Ordering>
        {
                self.0.partial_cmp(other)
        }
}

impl PartialEq<Bit> for Bitboard
{
        fn eq(&self, other: &Bit) -> bool
        {
                self.0 == other.0
        }
}

impl PartialOrd<Bit> for Bitboard
{
        fn partial_cmp(&self, other: &Bit) -> Option<cmp::Ordering>
        {
                self.0.partial_cmp(&other.0)
        }
}

impl PartialEq<Tile> for Bitboard
{
        fn eq(&self, other: &Tile) -> bool
        {
                self.0 == *other.as_bit()
        }
}

impl PartialOrd<Tile> for Bitboard
{
        fn partial_cmp(&self, other: &Tile) -> Option<cmp::Ordering>
        {
                self.0.partial_cmp(&other.as_bit())
        }
}

impl From<Bit> for Bitboard
{
        fn from(value: Bit) -> Self
        {
                Self(*value)
        }
}

impl From<Tile> for Bitboard
{
        fn from(value: Tile) -> Self
        {
                Self(*value.as_bit())
        }
}

impl Iterator for Bitboard
{
        type Item = Tile;

        #[inline(always)]
        fn next(&mut self) -> Option<Self::Item>
        {
                if self == &0
                {
                        return None;
                }
                Some(self.pop_end())
        }
}

#[cfg(test)]
mod tests
{
        use std::iter;

        use super::*;

        #[test]
        fn tile_index()
        {
                assert2::assert!(rf('a', 1) == rc(7, 0));
                assert2::assert!(rf('a', 8) == rc(0, 0));
                assert2::assert!(rf('h', 1) == rc(7, 7));
                assert2::assert!(rf('h', 8) == rc(0, 7));
        }

        #[test]
        fn tile_flip()
        {
                assert2::assert!(Tile::A1 ^ Tile::ROW_BITS == Tile::A8);
                assert2::assert!(Tile::D3 ^ Tile::ROW_BITS == Tile::D6);
                assert2::assert!(Tile::A1 ^ Tile::COL_BITS == Tile::H1);
                assert2::assert!(Tile::D3 ^ Tile::COL_BITS == Tile::E3);
        }

        #[test]
        fn bb_pretty_printing()
        {
                assert2::assert!(format!("{}", Bitboard::rf('a', 8)).trim().starts_with('1'));
                assert2::assert!(format!("{}", Bitboard::rf('h', 1)).trim().ends_with('1'));
        }

        #[test]
        fn bb_bit_count()
        {
                assert2::assert!(Bitboard::NULL.count() == 0);
                assert2::assert!(Bitboard::ALL.count() == 64);
        }

        #[test]
        fn bb_msb()
        {
                assert2::assert!(Bitboard::from_tile(Tile::A8).msb() == 63);
                assert2::assert!(Bitboard::from_tile(Tile::H1).msb() == 0);
        }

        #[test]
        fn bb_lsb()
        {
                assert2::assert!(Bitboard::from_tile(Tile::A8).lsb() == 0);
                assert2::assert!(Bitboard::from_tile(Tile::H1).lsb() == 63);
        }

        #[test]
        fn bb_pop_end()
        {
                let mut bb = Bitboard::literal(0xff);
                let bits = iter::from_fn(|| (bb > 0).then(|| bb.pop_end())).collect::<Vec<_>>();
                assert2::assert!(bits.len() == 8);
                assert2::assert!(bb == Bitboard::NULL);
        }

        #[test]
        fn bb_sanity()
        {
                assert2::assert!(Bitboard::NULL.0 == 0);
                assert2::assert!(Bitboard::NULL.zero());
                assert2::assert!(Bitboard::ALL.0 == !0);
                assert2::assert!(Bitboard::ALL.nonzero());
        }

        #[test]
        fn count_ones()
        {
                assert2::assert!(Bitboard::from_tile(Tile::A8).count_ones() == 1);
                assert2::assert!(Bitboard::from_tile(Tile::H1).count_ones() == 1);
                assert2::assert!(Bitboard::from_tile(Tile::A1).count_ones() == 1);
                assert2::assert!(Bitboard::from_tile(Tile::H8).count_ones() == 1);
        }

        #[test]
        fn tile_rf()
        {
                let bb = bb!(
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                1 0 0 0 0 0 0 0
                );
                assert2::assert!(bb == Tile::A1);
                let bb = bb!(
                1 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                );
                assert2::assert!(bb == Tile::A8);
                let bb = bb!(
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 1
                );
                assert2::assert!(bb == Tile::H1);
                let bb = bb!(
                0 0 0 0 0 0 0 1
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                0 0 0 0 0 0 0 0
                );
                assert2::assert!(bb == Tile::H8);
        }

        #[test]
        fn bb_shift_north()
        {
                assert2::assert!(
                        bb!(
                        1 0 0 0 0 0 0 1
                        0 0 0 0 0 0 0 0
                        0 0 0 0 1 0 0 0
                        0 0 1 1 1 0 0 0
                        0 0 0 1 1 1 0 0
                        0 0 0 1 0 0 0 0
                        0 0 0 0 0 0 0 0
                        1 0 0 0 0 0 0 1
                        )
                        .shift(Dir::N)
                                == bb!(
                                0 0 0 0 0 0 0 0
                                0 0 0 0 1 0 0 0
                                0 0 1 1 1 0 0 0
                                0 0 0 1 1 1 0 0
                                0 0 0 1 0 0 0 0
                                0 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 1
                                0 0 0 0 0 0 0 0
                                )
                );
        }

        #[test]
        fn bb_shift_south()
        {
                assert2::assert!(
                        bb!(
                        1 0 0 0 0 0 0 1
                        0 0 0 0 0 0 0 0
                        0 0 0 0 1 0 0 0
                        0 0 1 1 1 0 0 0
                        0 0 0 1 1 1 0 0
                        0 0 0 1 0 0 0 0
                        0 0 0 0 0 0 0 0
                        1 0 0 0 0 0 0 1
                        )
                        .shift(Dir::S)
                                == bb!(
                                0 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 1
                                0 0 0 0 0 0 0 0
                                0 0 0 0 1 0 0 0
                                0 0 1 1 1 0 0 0
                                0 0 0 1 1 1 0 0
                                0 0 0 1 0 0 0 0
                                0 0 0 0 0 0 0 0
                                )
                );
        }

        #[test]
        fn bb_shift_east()
        {
                assert2::assert!(
                        bb!(
                        1 0 0 0 0 0 0 1
                        0 0 0 0 0 0 0 0
                        0 0 0 0 1 0 0 0
                        0 0 1 1 1 0 0 0
                        0 0 0 1 1 1 0 0
                        0 0 0 1 0 0 0 0
                        0 0 0 0 0 0 0 0
                        1 0 0 0 0 0 0 1
                        )
                        .shift(Dir::E)
                                == bb!(
                                0 1 0 0 0 0 0 0
                                0 0 0 0 0 0 0 0
                                0 0 0 0 0 1 0 0
                                0 0 0 1 1 1 0 0
                                0 0 0 0 1 1 1 0
                                0 0 0 0 1 0 0 0
                                0 0 0 0 0 0 0 0
                                0 1 0 0 0 0 0 0
                                )
                );
        }

        #[test]
        fn bb_shift_west()
        {
                assert2::assert!(
                        bb!(
                        1 0 0 0 0 0 0 1
                        0 0 0 0 0 0 0 0
                        0 0 0 0 1 0 0 0
                        0 0 1 1 1 0 0 0
                        0 0 0 1 1 1 0 0
                        0 0 0 1 0 0 0 0
                        0 0 0 0 0 0 0 0
                        1 0 0 0 0 0 0 1
                        )
                        .shift(Dir::W)
                                == bb!(
                                0 0 0 0 0 0 1 0
                                0 0 0 0 0 0 0 0
                                0 0 0 1 0 0 0 0
                                0 1 1 1 0 0 0 0
                                0 0 1 1 1 0 0 0
                                0 0 1 0 0 0 0 0
                                0 0 0 0 0 0 0 0
                                0 0 0 0 0 0 1 0
                                )
                );
        }

        #[test]
        fn bb_shift_nw()
        {
                assert2::assert!(
                        bb!(
                        1 0 0 0 0 0 0 1
                        0 0 0 0 0 0 0 0
                        0 0 0 0 1 0 0 0
                        0 0 1 1 1 0 0 0
                        0 0 0 1 1 1 0 0
                        0 0 0 1 0 0 0 0
                        0 0 0 0 0 0 0 0
                        1 0 0 0 0 0 0 1
                        )
                        .shift(Dir::N)
                        .shift(Dir::W)
                                == bb!(
                                1 0 0 0 0 0 0 1
                                0 0 0 0 0 0 0 0
                                0 0 0 0 1 0 0 0
                                0 0 1 1 1 0 0 0
                                0 0 0 1 1 1 0 0
                                0 0 0 1 0 0 0 0
                                0 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 1
                                )
                                .shift(Dir::NW)
                );
        }

        #[test]
        fn bb_shift_ne()
        {
                assert2::assert!(
                        bb!(
                        1 0 0 0 0 0 0 1
                        0 0 0 0 0 0 0 0
                        0 0 0 0 1 0 0 0
                        0 0 1 1 1 0 0 0
                        0 0 0 1 1 1 0 0
                        0 0 0 1 0 0 0 0
                        0 0 0 0 0 0 0 0
                        1 0 0 0 0 0 0 1
                        )
                        .shift(Dir::N)
                        .shift(Dir::E)
                                == bb!(
                                1 0 0 0 0 0 0 1
                                0 0 0 0 0 0 0 0
                                0 0 0 0 1 0 0 0
                                0 0 1 1 1 0 0 0
                                0 0 0 1 1 1 0 0
                                0 0 0 1 0 0 0 0
                                0 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 1
                                )
                                .shift(Dir::NE)
                );
        }

        #[test]
        fn bb_shift_se()
        {
                assert2::assert!(
                        bb!(
                        1 0 0 0 0 0 0 1
                        0 0 0 0 0 0 0 0
                        0 0 0 0 1 0 0 0
                        0 0 1 1 1 0 0 0
                        0 0 0 1 1 1 0 0
                        0 0 0 1 0 0 0 0
                        0 0 0 0 0 0 0 0
                        1 0 0 0 0 0 0 1
                        )
                        .shift(Dir::S)
                        .shift(Dir::E)
                                == bb!(
                                1 0 0 0 0 0 0 1
                                0 0 0 0 0 0 0 0
                                0 0 0 0 1 0 0 0
                                0 0 1 1 1 0 0 0
                                0 0 0 1 1 1 0 0
                                0 0 0 1 0 0 0 0
                                0 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 1
                                )
                                .shift(Dir::SE)
                );
        }

        #[test]
        fn bb_shift_sw()
        {
                assert2::assert!(
                        bb!(
                        1 0 0 0 0 0 0 1
                        0 0 0 0 0 0 0 0
                        0 0 0 0 1 0 0 0
                        0 0 1 1 1 0 0 0
                        0 0 0 1 1 1 0 0
                        0 0 0 1 0 0 0 0
                        0 0 0 0 0 0 0 0
                        1 0 0 0 0 0 0 1
                        )
                        .shift(Dir::S)
                        .shift(Dir::W)
                                == bb!(
                                1 0 0 0 0 0 0 1
                                0 0 0 0 0 0 0 0
                                0 0 0 0 1 0 0 0
                                0 0 1 1 1 0 0 0
                                0 0 0 1 1 1 0 0
                                0 0 0 1 0 0 0 0
                                0 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 1
                                )
                                .shift(Dir::SW)
                );
        }
}
