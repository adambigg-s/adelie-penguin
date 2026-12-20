use std::mem;
use std::time;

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
        QuietPromotion(Class),
        CapturePromotion(Class),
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

static mut MVCACHE: mem::MaybeUninit<MvCache> = mem::MaybeUninit::zeroed();

#[allow(static_mut_refs)]
pub fn mvcache() -> &'static MvCache {
        unsafe { MVCACHE.assume_init_ref() }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MvCache {
        pub rook: [Bitboard; 64],
        pub bishop: [Bitboard; 64],
        pub knight: [Bitboard; 64],
        pub king: [Bitboard; 64],
        pub bpawn: [Bitboard; 64],
        pub wpawn: [Bitboard; 64],
        pub castle_mask: EnumMap<4, Bitboard, CanCastle>,

        pub bnb: [[Bitboard; 64]; 64],
}

impl Default for MvCache {
        fn default() -> Self {
                Self::generate()
        }
}

impl MvCache {
        pub fn generate() -> Self {
                let start = time::Instant::now();

                let rook = rook_attack();
                let bishop = bisohp_attack();
                let knight = knight_attack();
                let king = king_attack();
                let bpawn = bpawn_attack();
                let wpawn = wpawn_attack();
                let castle_mask = castle_mask();

                let bnb = bnb_boards();

                log::debug!("MvCache::gen took {} us", start.elapsed().as_micros());

                let out = Self { rook, bishop, knight, king, wpawn, bpawn, castle_mask, bnb };
                unsafe {
                        MVCACHE = mem::MaybeUninit::new(out);
                }
                out
        }

        pub fn attacks(&self, p: Piece, t: Tile) -> Bitboard {
                match p.class {
                        Pawn => match p.side {
                                Black => self.bpawn[t.as_offset()],
                                White => self.wpawn[t.as_offset()],
                        },
                        Knight => self.knight[t.as_offset()],
                        Bishop => self.bishop[t.as_offset()],
                        Rook => self.rook[t.as_offset()],
                        King => self.king[t.as_offset()],
                        Queen => self.rook[t.as_offset()] | self.bishop[t.as_offset()],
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
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::NE);
                                }
                                if dy < 0 && dx < 0 {
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::NW);
                                }
                        }
                }
        }
        out
}

fn castle_mask() -> EnumMap<4, Bitboard, CanCastle> {
        let mut out = EnumMap::default();
        for cc in CAN_CASTLE {
                out[cc] = match cc {
                        BlackQueen => Bitboard::NULL | Tile::D8 | Tile::C8 | Tile::B8,
                        BlackKing => Bitboard::NULL | Tile::F8 | Tile::G8,
                        WhiteQueen => Bitboard::NULL | Tile::D1 | Tile::C1 | Tile::B1,
                        WhiteKing => Bitboard::NULL | Tile::F1 | Tile::G1,
                }
        }
        out
}

fn bpawn_attack() -> [Bitboard; 64] {
        let mut pawn = [Bitboard::NULL; 64];
        for i in 0..64 {
                let o = Bitboard::idx(i);
                let mut bb = Bitboard::NULL;

                bb |= o.shift(Dir::S);
                if o & Bitboard::RANK7 > 0 {
                        bb |= o.shift(Dir::S).shift(Dir::S);
                }

                pawn[i as usize] = bb;
        }
        pawn
}

fn wpawn_attack() -> [Bitboard; 64] {
        let mut pawn = [Bitboard::NULL; 64];
        for i in 0..64 {
                let o = Bitboard::idx(i);
                let mut bb = Bitboard::NULL;

                bb |= o.shift(Dir::N);
                if o & Bitboard::RANK2 > 0 {
                        bb |= o.shift(Dir::N).shift(Dir::N);
                }

                pawn[i as usize] = bb;
        }
        pawn
}

fn rook_attack() -> [Bitboard; 64] {
        let mut rook = [Bitboard::NULL; 64];
        for i in 0..64 {
                let o = Bitboard::idx(i);
                let mut bb = Bitboard::NULL;
                let (mut n, mut s, mut e, mut w) = (o, o, o, o);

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

fn bisohp_attack() -> [Bitboard; 64] {
        let mut bishop = [Bitboard::NULL; 64];
        for i in 0..64 {
                let o = Bitboard::idx(i);
                let mut bb = Bitboard::NULL;
                let (mut ne, mut se, mut nw, mut sw) = (o, o, o, o);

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

// https://peterellisjones.com/posts/generating-legal-chess-moves-efficiently/
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CheckBoard {
        OppAttack,
        Pinned,
}

#[derive(Debug)]
pub struct MvGen<'r> {
        pub cache: &'r MvCache,
        pub board: &'r Board,
        pub side: Side,
        pub castle: enumflags2::BitFlags<CanCastle>,
        pub ep: Option<Tile>,

        pub masks: EnumMap<2, Bitboard, CheckBoard>,
}

impl<'r> MvGen<'r> {
        pub fn generate(&self, mvset: &mut MvSet) {
                let s = self.side;
                for c in CLASSES {
                        let ps = self.board.bb(s, c);
                        let p = Piece::new(s, c);
                        match c {
                                Pawn => self.pawn_moves(mvset, ps, p),
                                Knight => self.jump_moves(mvset, ps, p),
                                King => self.king_moves(mvset, ps, p),
                                Bishop | Rook | Queen => self.slide_moves(mvset, ps, p),
                        }
                }
        }

        pub fn is_attacked(&self, s: Side, t: Tile) -> bool {
                for c in CLASSES {
                        let p = Piece::new(!s, c);
                        let a = match c {
                                Pawn => self.pawn_attacks(t, p),
                                Knight | King => self.cache.attacks(p, t),
                                Bishop | Rook | Queen => {
                                        let a = self.cache.attacks(p, t);
                                        self.blockers(a, t)
                                }
                        };

                        if a & self.board.bb(s, c) > 0 {
                                return true;
                        }
                }
                false
        }

        pub fn pawn_moves(&self, mvset: &mut MvSet, mut ps: Bitboard, p: Piece) {
                while ps > 0 {
                        let f = ps.pop_end();
                        let mut q = self.cache.attacks(p, f) & !Bitboard::RANK1 & !Bitboard::RANK8;
                        q = self.blockers(q, f);
                        q &= !self.board.occupancy();

                        while q > 0 {
                                let t = q.pop_end();
                                mvset.push(Mv { from: f, to: t, kind: Quiet });
                        }

                        let mut a = self.pawn_attacks(f, p) & !Bitboard::RANK1 & !Bitboard::RANK8;
                        a &= !self.board.side[p.side];
                        a &= self.board.side[!p.side];

                        while a > 0 {
                                let t = a.pop_end();
                                mvset.push(Mv { from: f, to: t, kind: Capture });
                        }

                        self.apply_promotions(f, p, mvset);
                        if let Some(ep) = self.is_en_passant(f, p) {
                                mvset.push(Mv { from: f, to: ep, kind: EnPassant });
                        }
                }
        }

        pub fn jump_moves(&self, mvset: &mut MvSet, mut ps: Bitboard, p: Piece) {
                while ps > 0 {
                        let f = ps.pop_end();
                        let mut a = self.cache.attacks(p, f);
                        a &= !self.board.side[p.side];

                        while a > 0 {
                                let t = a.pop_end();

                                let mt = match self.board.side[!p.side] & t {
                                        Bitboard::NULL => Quiet,
                                        _ => Capture,
                                };

                                mvset.push(Mv { from: f, to: t, kind: mt });
                        }
                }
        }

        pub fn king_moves(&self, mvset: &mut MvSet, mut ps: Bitboard, p: Piece) {
                while ps > 0 {
                        let f = ps.pop_end();
                        let mut a = self.cache.attacks(p, f);
                        a &= !self.board.side[p.side];

                        while a > 0 {
                                let t = a.pop_end();

                                let mt = match self.board.side[!p.side] & t {
                                        Bitboard::NULL => Quiet,
                                        _ => Capture,
                                };

                                mvset.push(Mv { from: f, to: t, kind: mt });
                        }

                        self.apply_castles(f, p, mvset);
                }
        }

        pub fn slide_moves(&self, mvset: &mut MvSet, mut ps: Bitboard, p: Piece) {
                while ps > 0 {
                        let f = ps.pop_end();
                        let mut a = self.cache.attacks(p, f);
                        a = self.blockers(a, f);
                        a &= !self.board.side[p.side];

                        while a > 0 {
                                let t = a.pop_end();

                                let mt = match self.board.side[!p.side] & t {
                                        Bitboard::NULL => Quiet,
                                        _ => Capture,
                                };

                                mvset.push(Mv { from: f, to: t, kind: mt });
                        }
                }
        }

        fn blockers(&self, mut bb: Bitboard, t: Tile) -> Bitboard {
                let mut ts = bb;
                bb &= self.board.occupancy();
                while bb > 0 {
                        let b = bb.pop_end();
                        ts &= !self.cache.bnb[t.as_offset()][b.as_offset()];
                }
                ts
        }

        fn pawn_attacks(&self, f: Tile, p: Piece) -> Bitboard {
                match p.side {
                        Black => {
                                Bitboard::from_tile(f).shift(Dir::SE) | Bitboard::from_tile(f).shift(Dir::SW)
                        }

                        White => {
                                Bitboard::from_tile(f).shift(Dir::NE) | Bitboard::from_tile(f).shift(Dir::NW)
                        }
                }
        }

        // rnbqkbnr/p1pp1ppp/1p6/3Pp3/8/8/PPP1PPPP/RNBQKBNR w KQkq e6 0 3
        fn is_en_passant(&self, f: Tile, p: Piece) -> Option<Tile> {
                let ep = self.ep?;

                let mut a = self.pawn_attacks(f, p);
                a &= ep;

                if a > 0 {
                        return Some(ep);
                }

                None
        }

        // rnbqkbnr/pp4pp/3ppp2/2p5/5P2/3P1NP1/PPP1P1BP/RNBQK2R w KQkq - 0 6
        fn can_castle(&self, f: Tile, p: Piece, r: CanCastle, dir: Dir) -> Option<Tile> {
                if !self.castle.contains(r) {
                        return None;
                }

                if self.cache.castle_mask[r] & self.board.occupancy() > 0 {
                        return None;
                }

                let mid = f.shift(dir);
                let dest = mid.shift(dir);
                if self.is_attacked(!p.side, f)
                        || self.is_attacked(!p.side, mid)
                        || self.is_attacked(!p.side, dest)
                {
                        return None;
                }

                Some(dest)
        }

        fn apply_castles(&self, f: Tile, p: Piece, mvset: &mut MvSet) {
                let (h, k, q) = match p.side {
                        Black => (Tile::E8, BlackKing, BlackQueen),
                        White => (Tile::E1, WhiteKing, WhiteQueen),
                };

                if f != h {
                        return;
                }

                if let Some(t) = self.can_castle(f, p, k, Dir::E) {
                        mvset.push(Mv { from: f, to: t, kind: Castle });
                }
                if let Some(t) = self.can_castle(f, p, q, Dir::W) {
                        mvset.push(Mv { from: f, to: t, kind: Castle });
                }
        }

        fn apply_promotions(&self, f: Tile, p: Piece, mvset: &mut MvSet) {
                let (r, d) = match p.side {
                        Black => (Bitboard::RANK2, Dir::S),
                        White => (Bitboard::RANK7, Dir::N),
                };

                if r & f == 0 {
                        return;
                }

                let t = f.shift(d);
                if self.board.occupancy() & t == 0 {
                        for c in CLASSES_PROMO {
                                mvset.push(Mv { from: f, to: t, kind: QuietPromotion(c) });
                        }
                }

                let mut a = self.pawn_attacks(f, p);
                a &= self.board.side[!p.side];
                while a > 0 {
                        let t = a.pop_end();
                        for c in CLASSES_PROMO {
                                mvset.push(Mv { from: f, to: t, kind: CapturePromotion(c) });
                        }
                }
        }
}

#[cfg(test)]
mod tests {
        use std::hint;
        use std::time;

        use super::*;
        use crate::bb;

        #[test]
        fn mvcache_is_quick() {
                let start = time::Instant::now();
                let mvs = MvCache::generate();
                hint::black_box(&mvs);
                assert2::assert!(start.elapsed().as_millis() < 25);
        }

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
