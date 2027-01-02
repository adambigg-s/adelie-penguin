use crate::attacks::*;
use crate::enummap::*;
use crate::types::*;

pub fn shift_off_board(x: u8, y: u8, dir: Dir) -> Bitboard
{
        let mut s = Bitboard::rc(y, x);
        let mut bb = Bitboard::NULL;

        loop
        {
                let prev = bb;

                s = s.shift(dir);
                bb |= s;

                if bb == prev
                {
                        break;
                }
        }

        bb
}

// https://chessprogramming.org/Obstruction_Difference
pub fn odiff_masks() -> [EnumMap<4, LineMask, LineDir>; 64]
{
        let mut out = [EnumMap::default(); 64];

        for i in 0 .. 64
        {
                let o = Tile::idx(i);
                let (ro, co) = o.row_col();

                for dir in LINE_DIRS
                {
                        let (lo, hi) = dir.lo_hi();
                        let lo = shift_off_board(co, ro, lo);
                        let hi = shift_off_board(co, ro, hi);
                        let ext = lo | hi;

                        out[i as usize][dir] = LineMask {
                                lo,
                                hi,
                                ext,
                        };
                }
        }

        out
}

pub fn btwn_boards() -> [[Bitboard; 64]; 64]
{
        let mut out = [[Bitboard::NULL; 64]; 64];

        for i in 0 .. 64
        {
                let o = Tile::idx(i);
                for j in 0 .. 64
                {
                        let d = Tile::idx(j);
                        out[i as usize][j as usize] = o.cast(d);
                }
        }

        out
}

pub fn thrgh_boards() -> [[Bitboard; 64]; 64]
{
        let mut out = [[Bitboard::NULL; 64]; 64];

        for i in 0 .. 64
        {
                let o = Tile::idx(i);
                let (ro, co) = o.row_col();
                for j in 0 .. 64
                {
                        let d = Tile::idx(j);

                        if o == d
                        {
                                continue;
                        }

                        let Some(dir) = o.dir(d)
                        else
                        {
                                continue;
                        };

                        out[i as usize][j as usize] =
                                shift_off_board(co, ro, dir) | shift_off_board(co, ro, -dir) | o;
                }
        }

        out
}

pub fn castle_mask() -> EnumMap<4, Bitboard, CanCastle>
{
        let mut out = EnumMap::default();

        for cc in CAN_CASTLE
        {
                #[rustfmt::skip]
                out[cc] = match cc
                {
                        | BlackQueen => Bitboard::NULL | Tile::D8 | Tile::C8 | Tile::B8,
                        | BlackKing => Bitboard::NULL | Tile::F8 | Tile::G8,
                        | WhiteQueen => Bitboard::NULL | Tile::D1 | Tile::C1 | Tile::B1,
                        | WhiteKing => Bitboard::NULL | Tile::F1 | Tile::G1,
                }
        }

        out
}

pub fn bpawn_move() -> [Bitboard; 64]
{
        let mut pawn = [Bitboard::NULL; 64];

        for i in 0 .. 64
        {
                let o = Bitboard::idx(i);
                let mut bb = Bitboard::NULL;

                bb |= o.shift(Dir::S);
                if o & Bitboard::RANK7 > 0
                {
                        bb |= o.shift(Dir::S).shift(Dir::S);
                }

                pawn[i as usize] = bb;
        }

        pawn
}

pub fn wpawn_move() -> [Bitboard; 64]
{
        let mut pawn = [Bitboard::NULL; 64];

        for i in 0 .. 64
        {
                let o = Bitboard::idx(i);
                let mut bb = Bitboard::NULL;

                bb |= o.shift(Dir::N);
                if o & Bitboard::RANK2 > 0
                {
                        bb |= o.shift(Dir::N).shift(Dir::N);
                }

                pawn[i as usize] = bb;
        }

        pawn
}

pub fn bpawn_attack() -> [Bitboard; 64]
{
        let mut pawn = [Bitboard::NULL; 64];

        for i in 0 .. 64
        {
                let o = Bitboard::idx(i);
                let mut bb = Bitboard::NULL;

                bb |= o.shift(Dir::SE) | o.shift(Dir::SW);

                pawn[i as usize] = bb;
        }

        pawn
}

pub fn wpawn_attack() -> [Bitboard; 64]
{
        let mut pawn = [Bitboard::NULL; 64];

        for i in 0 .. 64
        {
                let o = Bitboard::idx(i);
                let mut bb = Bitboard::NULL;

                bb |= o.shift(Dir::NE) | o.shift(Dir::NW);

                pawn[i as usize] = bb;
        }

        pawn
}

pub fn knight_attack() -> [Bitboard; 64]
{
        let mut knight = [Bitboard::NULL; 64];

        for i in 0 .. 64
        {
                let o = Bitboard::idx(i);
                let mut bb = Bitboard::NULL;

                bb |= o.shift(Dir::NE).shift(Dir::N);
                bb |= o.shift(Dir::NE).shift(Dir::E);
                bb |= o.shift(Dir::NW).shift(Dir::N);
                bb |= o.shift(Dir::NW).shift(Dir::W);
                bb |= o.shift(Dir::SE).shift(Dir::S);
                bb |= o.shift(Dir::SE).shift(Dir::E);
                bb |= o.shift(Dir::SW).shift(Dir::S);
                bb |= o.shift(Dir::SW).shift(Dir::W);

                knight[i as usize] = bb;
        }

        knight
}

pub fn king_attack() -> [Bitboard; 64]
{
        let mut king = [Bitboard::NULL; 64];

        for i in 0 .. 64
        {
                let o = Bitboard::idx(i);
                let mut bb = Bitboard::NULL;

                for d in DIRS
                {
                        bb |= o.shift(d);
                }

                king[i as usize] = bb;
        }

        king
}
