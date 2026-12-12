use std::str::from_boxed_utf8_unchecked;

use crate::board::*;
use crate::consts::*;
use crate::enummap::*;
use crate::stack::*;
use crate::types::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MvKind {
        #[default]
        Quiet,
        Capture,
        EnPassant,
        Castle,
}

pub use MvKind::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mv {
        pub from: Tile,
        pub to: Tile,
        pub kind: MvKind,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct MvSet {
        pub inner: Stack<MAX_MOVES, Mv>,
}

#[derive(Debug, Clone, Copy)]
pub struct MvCache {
        pub rook: [Bitboard; 64],
        pub bishop: [Bitboard; 64],
        pub knight: [Bitboard; 64],
        pub king: [Bitboard; 64],

        pub bnb: [[Bitboard; 64]; 64],
}

impl Default for MvCache {
        fn default() -> Self {
                Self::generate()
        }
}

impl MvCache {
        pub fn generate() -> Self {
                let rook = rook_attack();
                let bishop = bisohp_attack();
                let knight = knight_attack();
                let king = king_attack();

                let bnb = bnb_boards();

                Self { rook, bishop, knight, king, bnb }
        }

        pub fn attacks(&self, p: Piece, t: Tile) -> Bitboard {
                match p.class {
                        Pawn => Bitboard::NULL, // todo
                        Knight => self.knight[t.as_offset()],
                        Bishop => self.bishop[t.as_offset()],
                        Rook => self.rook[t.as_offset()],
                        Queen => self.rook[t.as_offset()] | self.bishop[t.as_offset()],
                        King => self.king[t.as_offset()],
                }
        }
}

fn shift_off_board(x: u8, y: u8, dir: Dir) -> Bitboard {
        let mut s = Bitboard::rc(y, x);
        let mut bb = Bitboard::NULL;
        loop {
                let prev = bb;

                s = s.shift(dir);
                bb |= s;

                if bb == prev {
                        break;
                }
        }
        bb
}

/// https://chessprogramming.org/Blockers_and_Beyond
fn bnb_boards() -> [[Bitboard; 64]; 64] {
        let mut out = [[Bitboard::NULL; 64]; 64];
        for i in 0..64 {
                let o = Tile::idx(i);
                let (ro, co) = o.row_col();
                for j in 0..64 {
                        let d = Tile::idx(j);
                        let (ri, ci) = d.row_col();

                        let dy = ri as i8 - ro as i8;
                        let dx = ci as i8 - co as i8;

                        if dy != 0 && dx != 0 && dy.abs() != dx.abs() {
                                continue;
                        }

                        if dy == 0 {
                                if dx > 0 {
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::E);
                                } else {
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::W);
                                }
                        }

                        if dx == 0 {
                                if dy > 0 {
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::S);
                                } else {
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::N);
                                }
                        }

                        if dy.abs() == dx.abs() {
                                if dy > 0 && dx > 0 {
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::SE);
                                }
                                if dy > 0 && dx < 0 {
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::SW);
                                }
                                if dy < 0 && dx > 0 {
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::NW);
                                }
                                if dy < 0 && dx < 0 {
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::NE);
                                }
                        }
                }
        }
        out
}

fn king_attack() -> [Bitboard; 64] {
        let mut king = [Bitboard::NULL; 64];
        for i in 0..64 {
                let o = Bitboard::idx(i);
                let mut bb = Bitboard::NULL;

                for d in DIRS {
                        bb |= o.shift(d);
                }

                king[i as usize] = bb;
        }
        king
}

fn knight_attack() -> [Bitboard; 64] {
        let mut knight = [Bitboard::NULL; 64];
        for i in 0..64 {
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

fn bisohp_attack() -> [Bitboard; 64] {
        let mut bishop = [Bitboard::NULL; 64];
        for i in 0..64 {
                let orig = Bitboard::idx(i);
                let mut bb = Bitboard::NULL;
                let (mut ne, mut se, mut nw, mut sw) = (orig, orig, orig, orig);

                loop {
                        let prev = bb;

                        ne = ne.shift(Dir::N).shift(Dir::E);
                        se = se.shift(Dir::S).shift(Dir::E);
                        nw = nw.shift(Dir::N).shift(Dir::W);
                        sw = sw.shift(Dir::S).shift(Dir::W);

                        bb |= ne | se | nw | sw;

                        if bb == prev {
                                break;
                        }
                }

                bishop[i as usize] = bb;
        }
        bishop
}

fn rook_attack() -> [Bitboard; 64] {
        let mut rook = [Bitboard::NULL; 64];
        for i in 0..64 {
                let orig = Bitboard::idx(i);
                let mut bb = Bitboard::NULL;
                let (mut n, mut s, mut e, mut w) = (orig, orig, orig, orig);

                loop {
                        let prev = bb;

                        n = n.shift(Dir::N);
                        s = s.shift(Dir::S);
                        e = e.shift(Dir::E);
                        w = w.shift(Dir::W);

                        bb |= n | s | e | w;

                        if bb == prev {
                                break;
                        }
                }

                rook[i as usize] = bb;
        }
        rook
}

pub struct MvGen<'r> {
        pub board: &'r Board,
        pub cache: &'r MvCache,
}

impl<'r> MvGen<'r> {
        pub fn generate(&mut self, piece: Piece, mut bb: Bitboard, mvset: &mut MvSet) {
                while bb > 0 {
                        let lsb = bb.lsb();
                        let tile = Tile::idx(lsb);

                        match piece.class {
                                Pawn => return,
                                Knight => self.gen_knight(piece.side, tile, mvset),
                                Bishop => self.gen_bishop(piece.side, tile, mvset),
                                Rook => self.gen_rook(piece.side, tile, mvset),
                                Queen => self.gen_queen(piece.side, tile, mvset),
                                King => self.gen_king(piece.side, tile, mvset),
                        }

                        bb ^= tile;
                }
        }

        pub fn generate2(&self, piece: Piece, mut from: Bitboard, mvset: &mut MvSet) {
                while from > 0 {
                        let f = Tile::idx(from.lsb());

                        let mut attacks = self.cache.attacks(piece, f);

                        attacks = match piece.class {
                                Bishop => self.blockers(attacks, f),
                                Rook => self.blockers(attacks, f),
                                Queen => self.blockers(attacks, f),
                                _ => attacks,
                        };

                        attacks &= !self.board.occupied[piece.side];

                        while attacks > 0 {
                                let to = Tile::idx(attacks.lsb());
                                mvset.inner.push(Mv { from: f, to, kind: Quiet });

                                attacks ^= to;
                        }

                        from ^= f;
                }
        }

        fn blockers(&self, mut attack: Bitboard, tile: Tile) -> Bitboard {
                let mut k = attack;
                let mut bnb = k;
                bnb &= !Bitboard::RANK1 & !Bitboard::RANK8 & !Bitboard::FILEA & !Bitboard::FILEH;
                let mut b = self.board.occupancy() & bnb;
                while b > 0 {
                        let p = b.lsb();
                        k &= !self.cache.bnb[tile.as_offset()][p as usize];
                        b &= b - Bitboard::literal(1);
                }
                k
        }

        fn gen_knight(&self, side: Side, tile: Tile, out: &mut MvSet) {
                let mut k = self.cache.knight[tile.as_offset()] & !self.board.occupied[side];

                while k > 0 {
                        let b = k.lsb();
                        let p = Tile::idx(b);
                        out.inner.push(Mv { from: tile, to: p, kind: Quiet });

                        k ^= p;
                }
        }

        fn gen_king(&self, side: Side, tile: Tile, out: &mut MvSet) {
                let mut k = self.cache.king[tile.as_offset()] & !self.board.occupied[side];

                while k > 0 {
                        let b = k.lsb();
                        let p = Tile::idx(b);
                        out.inner.push(Mv { from: tile, to: p, kind: Quiet });

                        k ^= p;
                }
        }

        fn gen_rook(&self, side: Side, tile: Tile, out: &mut MvSet) {
                let mut k = self.cache.rook[tile.as_offset()];

                let mut bnb = k;
                bnb &= !Bitboard::RANK1 & !Bitboard::RANK8 & !Bitboard::FILEA & !Bitboard::FILEH;
                let mut b = self.board.occupancy() & bnb;
                while b > 0 {
                        let p = b.lsb();
                        k &= !self.cache.bnb[tile.as_offset()][p as usize];

                        b &= b - Bitboard::literal(1);
                }

                k &= !self.board.occupied[side];

                while k > 0 {
                        let b = k.lsb();
                        let p = Tile::idx(b);
                        out.inner.push(Mv { from: tile, to: p, kind: Quiet });

                        k ^= p;
                }
        }

        fn gen_bishop(&self, side: Side, tile: Tile, out: &mut MvSet) {
                let mut k = self.cache.bishop[tile.as_offset()];

                let mut bnb = k;
                bnb &= !Bitboard::RANK1 & !Bitboard::RANK8 & !Bitboard::FILEA & !Bitboard::FILEH;
                let mut b = self.board.occupancy() & bnb;
                while b > 0 {
                        let p = b.lsb();
                        k &= !self.cache.bnb[tile.as_offset()][p as usize];

                        b &= b - Bitboard::literal(1);
                }

                k &= !self.board.occupied[side];

                while k > 0 {
                        let b = k.lsb();
                        let p = Tile::idx(b);
                        out.inner.push(Mv { from: tile, to: p, kind: Quiet });

                        k ^= p;
                }
        }

        fn gen_queen(&self, side: Side, tile: Tile, out: &mut MvSet) {
                let mut k = self.cache.rook[tile.as_offset()] | self.cache.bishop[tile.as_offset()];

                let mut bnb = k;
                bnb &= !Bitboard::RANK1 & !Bitboard::RANK8 & !Bitboard::FILEA & !Bitboard::FILEH;
                let mut b = self.board.occupancy() & bnb;
                while b > 0 {
                        let p = b.lsb();
                        k &= !self.cache.bnb[tile.as_offset()][p as usize];

                        b &= b - Bitboard::literal(1);
                }

                k &= !self.board.occupied[side];

                while k > 0 {
                        let b = k.lsb();
                        let p = Tile::idx(b);
                        out.inner.push(Mv { from: tile, to: p, kind: Quiet });

                        k ^= p;
                }
        }
}

#[cfg(test)]
mod tests {
        use super::*;
        use crate::bb;

        #[test]
        fn so_e() {
                assert2::assert!(
                        shift_off_board(0, 0, Dir::E)
                                == bb!(
                                0 1 1 1 1 1 1 1
                                0 0 0 0 0 0 0 0
                                0 0 0 0 0 0 0 0
                                0 0 0 0 0 0 0 0
                                0 0 0 0 0 0 0 0
                                0 0 0 0 0 0 0 0
                                0 0 0 0 0 0 0 0
                                0 0 0 0 0 0 0 0
                                )
                );
        }

        #[test]
        fn so_w() {
                assert2::assert!(
                        shift_off_board(7, 0, Dir::W)
                                == bb!(
                                1 1 1 1 1 1 1 0
                                0 0 0 0 0 0 0 0
                                0 0 0 0 0 0 0 0
                                0 0 0 0 0 0 0 0
                                0 0 0 0 0 0 0 0
                                0 0 0 0 0 0 0 0
                                0 0 0 0 0 0 0 0
                                0 0 0 0 0 0 0 0
                                )
                );
        }

        #[test]
        fn so_s() {
                assert2::assert!(
                        shift_off_board(0, 0, Dir::S)
                                == bb!(
                                0 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 0
                                )
                );
        }

        #[test]
        fn so_n() {
                assert2::assert!(
                        shift_off_board(0, 7, Dir::N)
                                == bb!(
                                1 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 0
                                1 0 0 0 0 0 0 0
                                0 0 0 0 0 0 0 0
                                )
                );
        }

        #[test]
        fn so_ne() {
                assert2::assert!(
                        shift_off_board(0, 7, Dir::NE)
                                == bb!(
                                0 0 0 0 0 0 0 1
                                0 0 0 0 0 0 1 0
                                0 0 0 0 0 1 0 0
                                0 0 0 0 1 0 0 0
                                0 0 0 1 0 0 0 0
                                0 0 1 0 0 0 0 0
                                0 1 0 0 0 0 0 0
                                0 0 0 0 0 0 0 0
                                )
                );
        }

        #[test]
        fn so_nw() {
                assert2::assert!(
                        shift_off_board(7, 7, Dir::NW)
                                == bb!(
                                1 0 0 0 0 0 0 0
                                0 1 0 0 0 0 0 0
                                0 0 1 0 0 0 0 0
                                0 0 0 1 0 0 0 0
                                0 0 0 0 1 0 0 0
                                0 0 0 0 0 1 0 0
                                0 0 0 0 0 0 1 0
                                0 0 0 0 0 0 0 0
                                )
                );
        }

        #[test]
        fn so_se() {
                assert2::assert!(
                        shift_off_board(0, 0, Dir::SE)
                                == bb!(
                                0 0 0 0 0 0 0 0
                                0 1 0 0 0 0 0 0
                                0 0 1 0 0 0 0 0
                                0 0 0 1 0 0 0 0
                                0 0 0 0 1 0 0 0
                                0 0 0 0 0 1 0 0
                                0 0 0 0 0 0 1 0
                                0 0 0 0 0 0 0 1
                                )
                );
        }

        #[test]
        fn so_sw() {
                assert2::assert!(
                        shift_off_board(7, 0, Dir::SW)
                                == bb!(
                                0 0 0 0 0 0 0 0
                                0 0 0 0 0 0 1 0
                                0 0 0 0 0 1 0 0
                                0 0 0 0 1 0 0 0
                                0 0 0 1 0 0 0 0
                                0 0 1 0 0 0 0 0
                                0 1 0 0 0 0 0 0
                                1 0 0 0 0 0 0 0
                                )
                );
        }
}
