use std::mem;
use std::time;

use crate::board::*;
use crate::consts::*;
use crate::enummap::*;
use crate::stack::*;
use crate::types::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MvKind
{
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
pub struct Mv
{
        pub from: Tile,
        pub to: Tile,
        pub kind: MvKind,
}

#[derive(Default, Clone, Copy)]
pub struct MvSet
{
        pub inner: Stack<MAX_MOVES, Mv>,
}

static mut MVCACHE: mem::MaybeUninit<MvCache> = mem::MaybeUninit::zeroed();

pub fn stm_mvcache() -> &'static MvCache
{
        unsafe { MVCACHE.assume_init_ref() }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MvCache
{
        pub rook: [Bitboard; 64],
        pub bishop: [Bitboard; 64],
        pub knight: [Bitboard; 64],
        pub king: [Bitboard; 64],
        pub bpawn: [Bitboard; 64],
        pub wpawn: [Bitboard; 64],

        pub castle_mask: EnumMap<4, Bitboard, CanCastle>,

        pub bnb: [[Bitboard; 64]; 64],

        pub btwn: [[Bitboard; 64]; 64],
        pub thrgh: [[Bitboard; 64]; 64],

        pub mnht_dist: [u8; 64],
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
                        MVCACHE.assume_init_mut().rook = rook_attack();
                        MVCACHE.assume_init_mut().bishop = bisohp_attack();
                        MVCACHE.assume_init_mut().knight = knight_attack();
                        MVCACHE.assume_init_mut().king = king_attack();
                        MVCACHE.assume_init_mut().bpawn = bpawn_attack();
                        MVCACHE.assume_init_mut().wpawn = wpawn_attack();
                        MVCACHE.assume_init_mut().castle_mask = castle_mask();
                        MVCACHE.assume_init_mut().bnb = bnb_boards();
                        MVCACHE.assume_init_mut().btwn = btwn_boards();
                        MVCACHE.assume_init_mut().thrgh = thrgh_boards();
                        MVCACHE.assume_init_mut().mnht_dist = mnht_dist();
                }

                log::debug!("MvCache::gen took {} us", start.elapsed().as_micros());
        }

        #[inline]
        pub fn attacks(&self, p: Piece, t: Tile) -> Bitboard
        {
                #[rustfmt::skip]
                match p.class
                {
                        | Pawn =>
                        {
                                match p.side
                                {
                                        | Black => self.bpawn[t.as_offset()],
                                        | White => self.wpawn[t.as_offset()],
                                }
                        }
                        | Knight => self.knight[t.as_offset()],
                        | Bishop => self.bishop[t.as_offset()],
                        | Rook   => self.rook[t.as_offset()],
                        | King   => self.king[t.as_offset()],
                        | Queen  => self.rook[t.as_offset()] | self.bishop[t.as_offset()],
                }
        }
}

fn shift_off_board(x: u8, y: u8, dir: Dir) -> Bitboard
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

/// https://chessprogramming.org/Blockers_and_Beyond
fn bnb_boards() -> [[Bitboard; 64]; 64]
{
        let mut out = [[Bitboard::NULL; 64]; 64];
        for i in 0 .. 64
        {
                let o = Tile::idx(i);
                let (ro, co) = o.row_col();
                for j in 0 .. 64
                {
                        let d = Tile::idx(j);
                        let (ri, ci) = d.row_col();

                        let dy = ri as i8 - ro as i8;
                        let dx = ci as i8 - co as i8;

                        if dy != 0 && dx != 0 && dy.abs() != dx.abs()
                        {
                                continue;
                        }

                        if dy == 0
                        {
                                if dx > 0
                                {
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::E);
                                }
                                else
                                {
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::W);
                                }
                        }

                        if dx == 0
                        {
                                if dy > 0
                                {
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::S);
                                }
                                else
                                {
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::N);
                                }
                        }

                        if dy.abs() == dx.abs()
                        {
                                if dy > 0 && dx > 0
                                {
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::SE);
                                }
                                if dy > 0 && dx < 0
                                {
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::SW);
                                }
                                if dy < 0 && dx > 0
                                {
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::NE);
                                }
                                if dy < 0 && dx < 0
                                {
                                        out[i as usize][j as usize] = shift_off_board(ci, ri, Dir::NW);
                                }
                        }
                }
        }
        out
}

fn btwn_boards() -> [[Bitboard; 64]; 64]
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

fn thrgh_boards() -> [[Bitboard; 64]; 64]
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

fn mnht_dist() -> [u8; 64]
{
        let mut out = [0; 64];
        for i in 0 .. 64
        {
                let t = Tile::idx(i);
                let r = t.row() as i8;
                let c = t.col() as i8;

                out[i as usize] = ((3 - r).max(r - 4) + (3 - c).max(c - 4)) as u8;
        }
        out
}

fn castle_mask() -> EnumMap<4, Bitboard, CanCastle>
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

fn bpawn_attack() -> [Bitboard; 64]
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

fn wpawn_attack() -> [Bitboard; 64]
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

fn rook_attack() -> [Bitboard; 64]
{
        let mut rook = [Bitboard::NULL; 64];
        for i in 0 .. 64
        {
                let o = Bitboard::idx(i);
                let mut bb = Bitboard::NULL;
                let (mut n, mut s, mut e, mut w) = (o, o, o, o);

                loop
                {
                        let prev = bb;

                        n = n.shift(Dir::N);
                        s = s.shift(Dir::S);
                        e = e.shift(Dir::E);
                        w = w.shift(Dir::W);

                        bb |= n | s | e | w;

                        if bb == prev
                        {
                                break;
                        }
                }

                rook[i as usize] = bb;
        }
        rook
}

fn bisohp_attack() -> [Bitboard; 64]
{
        let mut bishop = [Bitboard::NULL; 64];
        for i in 0 .. 64
        {
                let o = Bitboard::idx(i);
                let mut bb = Bitboard::NULL;
                let (mut ne, mut se, mut nw, mut sw) = (o, o, o, o);

                loop
                {
                        let prev = bb;

                        ne = ne.shift(Dir::N).shift(Dir::E);
                        se = se.shift(Dir::S).shift(Dir::E);
                        nw = nw.shift(Dir::N).shift(Dir::W);
                        sw = sw.shift(Dir::S).shift(Dir::W);

                        bb |= ne | se | nw | sw;

                        if bb == prev
                        {
                                break;
                        }
                }

                bishop[i as usize] = bb;
        }
        bishop
}

fn knight_attack() -> [Bitboard; 64]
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

fn king_attack() -> [Bitboard; 64]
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

// https://peterellisjones.com/posts/generating-legal-chess-moves-efficiently/
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CheckMask
{
        Danger,
        Check,
        Push,
        Pinned,
}

pub use CheckMask::*;

#[derive(Debug)]
pub struct MvGen<'r>
{
        pub cache: &'r MvCache,
        pub board: &'r Board,
        pub side: Side,
        pub castle: enumflags2::BitFlags<CanCastle>,
        pub ep: Option<Tile>,

        pub masks: EnumMap<4, Bitboard, CheckMask>,
}

impl<'r> MvGen<'r>
{
        pub fn generate<const Q: bool>(&mut self, mvset: &mut MvSet)
        {
                let s = self.side;
                self.fill_masks();

                if self.masks[Check].count_ones() > 1
                {
                        self.king_moves::<Q>(mvset, self.board.bb(s, King), Piece::new(s, King));
                        return;
                }

                for c in CLASSES
                {
                        let ps = self.board.bb(s, c);
                        let p = Piece::new(s, c);
                        #[rustfmt::skip]
                        match c
                        {
                                | Pawn   => self.pawn_moves::<Q>(mvset, ps, p),
                                | Knight => self.jump_moves::<Q>(mvset, ps, p),
                                | King   => self.king_moves::<Q>(mvset, ps, p),
                                | Bishop | Rook | Queen => self.slide_moves::<Q>(mvset, ps, p),
                        }
                }
        }

        pub fn pawn_moves<const Q: bool>(&self, mvset: &mut MvSet, ps: Bitboard, p: Piece)
        {
                for f in ps
                {
                        let legal = self.legal_mask(f);

                        let mut a = self.pawn_attacks(f, p) & !Bitboard::RANK1 & !Bitboard::RANK8;
                        a &= !self.board.side[p.side];
                        a &= self.board.side[!p.side] & legal;

                        for t in a
                        {
                                mvset.push(Mv {
                                        from: f,
                                        to: t,
                                        kind: Capture,
                                });
                        }

                        self.apply_promotions::<Q>(f, p, mvset);
                        if let Some(ep) = self.is_en_passant(f, p)
                                && self.is_en_passant_legal(f, ep)
                        {
                                mvset.push(Mv {
                                        from: f,
                                        to: ep,
                                        kind: EnPassant,
                                });
                        }

                        if !Q
                        {
                                continue;
                        }

                        let mut q = self.cache.attacks(p, f) & !Bitboard::RANK1 & !Bitboard::RANK8;
                        q = self.blockers(q, f);
                        q &= !self.board.occupancy() & legal;

                        for t in q
                        {
                                mvset.push(Mv {
                                        from: f,
                                        to: t,
                                        kind: Quiet,
                                });
                        }
                }
        }

        pub fn jump_moves<const Q: bool>(&self, mvset: &mut MvSet, ps: Bitboard, p: Piece)
        {
                for f in ps
                {
                        let mut a = self.cache.attacks(p, f);
                        a &= !self.board.side[p.side] & self.legal_mask(f);

                        for t in a
                        {
                                let mt = if self.board.side[!p.side] & t > 0
                                {
                                        Capture
                                }
                                else
                                {
                                        if !Q
                                        {
                                                continue;
                                        }
                                        else
                                        {
                                                Quiet
                                        }
                                };

                                mvset.push(Mv {
                                        from: f,
                                        to: t,
                                        kind: mt,
                                });
                        }
                }
        }

        pub fn king_moves<const Q: bool>(&self, mvset: &mut MvSet, ps: Bitboard, p: Piece)
        {
                for f in ps
                {
                        let a = self.cache.attacks(p, f) & !self.masks[Danger] & !self.board.side[p.side];

                        for t in a
                        {
                                let mt = if self.board.side[!p.side] & t > 0
                                {
                                        Capture
                                }
                                else
                                {
                                        if !Q
                                        {
                                                continue;
                                        }
                                        else
                                        {
                                                Quiet
                                        }
                                };

                                mvset.push(Mv {
                                        from: f,
                                        to: t,
                                        kind: mt,
                                });
                        }

                        if Q
                        {
                                self.apply_castles(f, p, mvset);
                        }
                }
        }

        pub fn slide_moves<const Q: bool>(&self, mvset: &mut MvSet, ps: Bitboard, p: Piece)
        {
                for f in ps
                {
                        let mut a = self.cache.attacks(p, f);
                        a = self.blockers(a, f);
                        a &= !self.board.side[p.side] & self.legal_mask(f);

                        for t in a
                        {
                                let mt = if self.board.side[!p.side] & t > 0
                                {
                                        Capture
                                }
                                else
                                {
                                        if !Q
                                        {
                                                continue;
                                        }
                                        else
                                        {
                                                Quiet
                                        }
                                };

                                mvset.push(Mv {
                                        from: f,
                                        to: t,
                                        kind: mt,
                                });
                        }
                }
        }

        #[inline]
        fn legal_mask(&self, f: Tile) -> Bitboard
        {
                let mut out = Bitboard::ALL;

                if self.masks[Check] > 0
                {
                        out &= self.masks[Check] | self.masks[Push];
                }

                if self.masks[Pinned] & f > 0
                {
                        let k = self.board.king_sq(self.side);
                        out &= self.cache.thrgh[k.as_offset()][f.as_offset()];
                }

                out
        }

        #[inline]
        fn blockers(&self, mut bb: Bitboard, t: Tile) -> Bitboard
        {
                let mut ts = bb;
                bb &= self.board.occupancy();
                for b in bb
                {
                        ts &= !self.cache.bnb[t.as_offset()][b.as_offset()];
                }
                ts
        }

        #[inline]
        fn blockers_ignore(&self, mut bb: Bitboard, t: Tile, i: Bitboard) -> Bitboard
        {
                let mut ts = bb;
                bb &= self.board.occupancy() & !i;
                for b in bb
                {
                        ts &= !self.cache.bnb[t.as_offset()][b.as_offset()];
                }
                ts
        }

        #[inline]
        fn pawn_attacks(&self, f: Tile, p: Piece) -> Bitboard
        {
                match p.side
                {
                        | Black =>
                        {
                                Bitboard::from_tile(f).shift(Dir::SE) | Bitboard::from_tile(f).shift(Dir::SW)
                        }

                        | White =>
                        {
                                Bitboard::from_tile(f).shift(Dir::NE) | Bitboard::from_tile(f).shift(Dir::NW)
                        }
                }
        }

        // rnbqkbnr/p1pp1ppp/1p6/3Pp3/8/8/PPP1PPPP/RNBQKBNR w KQkq e6 0 3
        #[inline]
        fn is_en_passant(&self, f: Tile, p: Piece) -> Option<Tile>
        {
                let ep = self.ep?;

                let mut a = self.pawn_attacks(f, p);
                a &= ep;

                if a > 0
                {
                        return Some(ep);
                }

                None
        }

        #[inline]
        fn is_en_passant_legal(&self, f: Tile, t: Tile) -> bool
        {
                let k = self.board.king_sq(self.side);
                let d = match self.side
                {
                        | Black => Dir::N,
                        | White => Dir::S,
                };
                let v = t.shift(d);

                if self.masks[Check] & v == 0 && self.masks[Check].count_ones() > 0
                {
                        return false;
                }

                let occ = (self.board.occupancy() & !Bitboard::from_tile(f) & !Bitboard::from_tile(v)) | t;

                for s in self.snipe_mask(k)
                {
                        if self.cache.btwn[k.as_offset()][s.as_offset()] & occ == 0
                        {
                                return false;
                        }
                }

                true
        }

        // rnbqkbnr/pp4pp/3ppp2/2p5/5P2/3P1NP1/PPP1P1BP/RNBQK2R w KQkq - 0 6
        #[inline]
        fn can_castle(&self, f: Tile, r: CanCastle, dir: Dir) -> Option<Tile>
        {
                if !self.castle.contains(r)
                {
                        return None;
                }

                if self.cache.castle_mask[r] & self.board.occupancy() > 0
                {
                        return None;
                }

                let c = f.shift(dir);
                let t = c.shift(dir);
                if self.masks[Danger] & (Bitboard::NULL | f | c | t) > 0
                {
                        return None;
                }

                Some(t)
        }

        #[inline]
        fn apply_castles(&self, f: Tile, p: Piece, mvset: &mut MvSet)
        {
                let (h, k, q) = match p.side
                {
                        | Black => (Tile::E8, BlackKing, BlackQueen),
                        | White => (Tile::E1, WhiteKing, WhiteQueen),
                };

                if f != h
                {
                        return;
                }

                if let Some(t) = self.can_castle(f, k, Dir::E)
                {
                        mvset.push(Mv {
                                from: f,
                                to: t,
                                kind: Castle,
                        });
                }
                if let Some(t) = self.can_castle(f, q, Dir::W)
                {
                        mvset.push(Mv {
                                from: f,
                                to: t,
                                kind: Castle,
                        });
                }
        }

        #[inline]
        fn apply_promotions<const Q: bool>(&self, f: Tile, p: Piece, mvset: &mut MvSet)
        {
                let legal = self.legal_mask(f);
                let (r, d) = match p.side
                {
                        | Black => (Bitboard::RANK2, Dir::S),
                        | White => (Bitboard::RANK7, Dir::N),
                };

                if r & f == 0
                {
                        return;
                }

                let mut a = self.pawn_attacks(f, p);
                a &= self.board.side[!p.side] & legal;
                for t in a
                {
                        for c in CLASSES_PROMO
                        {
                                mvset.push(Mv {
                                        from: f,
                                        to: t,
                                        kind: CapturePromotion(c),
                                });
                        }
                }

                if !Q
                {
                        return;
                }

                let t = f.shift(d);
                if self.board.occupancy() & t == 0 && legal & t > 0
                {
                        for c in CLASSES_PROMO
                        {
                                mvset.push(Mv {
                                        from: f,
                                        to: t,
                                        kind: QuietPromotion(c),
                                });
                        }
                }
        }

        #[inline]
        #[rustfmt::skip]
        fn fill_masks(&mut self)
        {
                self.masks[Danger] = self.attacked_mask();
                self.masks[Check]  = self.checked_mask();
                self.masks[Push]   = self.push_mask();
                self.masks[Pinned] = self.pinned_mask();
        }

        #[inline]
        fn attacked_mask(&self) -> Bitboard
        {
                let s = !self.side;
                let mut out = Bitboard::NULL;

                for c in CLASSES
                {
                        let ps = self.board.bb(s, c);
                        for f in ps
                        {
                                let p = Piece::new(s, c);
                                let a = match c
                                {
                                        | Pawn => self.pawn_attacks(f, p),
                                        | Knight | King => self.cache.attacks(p, f),
                                        | Bishop | Rook | Queen =>
                                        {
                                                let a = self.cache.attacks(p, f);
                                                let k = self.board.class[King] & self.board.side[!s];
                                                self.blockers_ignore(a, f, k)
                                        }
                                };
                                out |= a;
                        }
                }

                out
        }

        #[inline]
        fn checked_mask(&self) -> Bitboard
        {
                let s = !self.side;
                let t = self.board.king_sq(self.side);
                let mut out = Bitboard::NULL;

                for c in CLASSES_NONKING
                {
                        let p = Piece::new(s, c);
                        let a = match c
                        {
                                | Pawn => self.pawn_attacks(t, Piece::new(self.side, Pawn)),
                                | Knight | King => self.cache.attacks(p, t),
                                | Bishop | Rook | Queen =>
                                {
                                        let a = self.cache.attacks(p, t);
                                        self.blockers(a, t)
                                }
                        };

                        let check = a & self.board.bb(s, c);
                        if check > 0
                        {
                                out |= check;
                        }
                }

                out
        }

        #[inline]
        fn push_mask(&self) -> Bitboard
        {
                let k = self.board.king_sq(self.side);
                let mut out = Bitboard::NULL;

                for c in self.masks[Check]
                {
                        out |= self.cache.btwn[k.as_offset()][c.as_offset()];
                }
                out
        }

        #[inline]
        fn pinned_mask(&self) -> Bitboard
        {
                let k = self.board.king_sq(self.side);
                let sn = self.snipe_mask(k);
                let mut out = Bitboard::NULL;

                for s in sn
                {
                        let btwn = self.cache.btwn[s.as_offset()][k.as_offset()] & self.board.occupancy();
                        if btwn.count_ones() == 1
                        {
                                out |= btwn & self.board.side[self.side];
                        }
                }

                out
        }

        #[inline]
        fn snipe_mask(&self, f: Tile) -> Bitboard
        {
                let f = f.as_offset();
                let e = !self.side;

                let rooks = self.cache.rook[f] & self.board.bb(e, Rook);
                let bishops = self.cache.bishop[f] & self.board.bb(e, Bishop);
                let queens = (self.cache.bishop[f] | self.cache.rook[f]) & self.board.bb(e, Queen);

                rooks | bishops | queens
        }
}

#[cfg(test)]
mod tests
{
        use std::time;

        use super::*;
        use crate::bb;
        use crate::chess::*;
        use crate::fen::*;
        use crate::perft::*;

        type T = Tile;

        fn from_board(board: Board, side: Side) -> Position
        {
                Position {
                        board,
                        side,
                        ..Default::default()
                }
        }

        fn get_mvgen<'r>(chess: &'r Position) -> MvGen<'r>
        {
                MvCache::generate();
                MvGen {
                        cache: stm_mvcache(),
                        board: &chess.board,
                        side: chess.side,
                        castle: chess.castle,
                        ep: chess.ep,
                        masks: Default::default(),
                }
        }

        #[test]
        fn mvcache_is_quick()
        {
                let start = time::Instant::now();
                MvCache::generate();
                assert2::assert!(start.elapsed().as_millis() < 25);
        }

        #[test]
        fn so_e()
        {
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
        fn so_w()
        {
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
        fn so_s()
        {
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
        fn so_n()
        {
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
        fn so_ne()
        {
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
        fn so_nw()
        {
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
        fn so_se()
        {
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
        fn so_sw()
        {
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

        #[test]
        fn quiescence_gen() -> anyhow::Result<()>
        {
                let res =
                        q_perft_fen(" r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - ", 5)?;
                assert2::assert!(res.nodes > 10);
                assert2::assert!(res.nodes == res.captures);
                Ok(())
        }

        #[test]
        fn control_gen() -> anyhow::Result<()>
        {
                let res = perft_fen(" r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - ", 5)?;
                assert2::assert!(res.nodes > 100);
                assert2::assert!(res.nodes != res.captures);
                Ok(())
        }

        #[test]
        fn opp_attacks_base()
        {
                let mut board = Board::default();
                board.put(Piece::new(Black, Rook), T::A1);

                let chess = &from_board(board, White);
                let a = get_mvgen(chess).attacked_mask();

                assert2::assert!(
                        [T::A2, T::A3, T::A4, T::A5, T::A6, T::A7, T::A8,].iter().all(|&tile| a & tile > 0)
                );
                assert2::assert!(
                        [T::B1, T::C1, T::D1, T::E1, T::F1, T::G1, T::H1].iter().all(|&tile| a & tile > 0)
                );
                assert2::assert!([T::H8, T::H7, T::G8].iter().all(|&tile| a & tile == 0));
        }

        #[test]
        fn opp_attacks_ignore_king()
        {
                let mut board = Board::default();
                board.put(Piece::new(Black, Rook), T::A1);
                board.put(Piece::new(White, King), T::A4);
                board.put(Piece::new(White, King), T::D1);

                let chess = &from_board(board, White);
                let a = get_mvgen(chess).attacked_mask();

                assert2::assert!(
                        [T::A2, T::A3, T::A4, T::A5, T::A6, T::A7, T::A8,].iter().all(|&tile| a & tile > 0)
                );
                assert2::assert!(
                        [T::B1, T::C1, T::D1, T::E1, T::F1, T::G1, T::H1,].iter().all(|&tile| a & tile > 0)
                );
                assert2::assert!([T::H8, T::H7, T::G8].iter().all(|&tile| a & tile == 0));
        }

        #[test]
        fn pinned_rook() -> anyhow::Result<()>
        {
                let pos = Position::from_fen("8/8/8/8/q7/R7/8/K7 w - - 0 1")?;
                let mut mvset = MvSet::default();
                get_mvgen(&pos).generate::<true>(&mut mvset);
                let rook_quiet = mvset
                        .iter()
                        .filter(|mv| unsafe {
                                let mv = mv.assume_init_read();
                                pos.board.get(mv.from).is_some_and(|f| f.class == Rook && mv.kind == Quiet)
                        })
                        .collect::<Vec<_>>();
                let rook_capture = mvset
                        .iter()
                        .filter(|mv| unsafe {
                                let mv = mv.assume_init_read();
                                pos.board.get(mv.from).is_some_and(|f| f.class == Rook && mv.kind == Capture)
                        })
                        .collect::<Vec<_>>();
                assert2::assert!(rook_quiet.len() == 1);
                assert2::assert!(rook_capture.len() == 1);
                Ok(())
        }

        #[test]
        fn pinned_bishop() -> anyhow::Result<()>
        {
                let pos = Position::from_fen("8/8/8/8/3q4/2B5/8/K7 w - - 0 1")?;
                let mut mvset = MvSet::default();
                get_mvgen(&pos).generate::<true>(&mut mvset);
                let bishop_quiet = mvset
                        .iter()
                        .filter(|mv| unsafe {
                                let mv = mv.assume_init_read();
                                pos.board.get(mv.from).is_some_and(|f| f.class == Bishop && mv.kind == Quiet)
                        })
                        .collect::<Vec<_>>();
                let bishop_capture = mvset
                        .iter()
                        .filter(|mv| unsafe {
                                let mv = mv.assume_init_read();
                                pos.board
                                        .get(mv.from)
                                        .is_some_and(|f| f.class == Bishop && mv.kind == Capture)
                        })
                        .collect::<Vec<_>>();
                assert2::assert!(bishop_quiet.len() == 1);
                assert2::assert!(bishop_capture.len() == 1);
                Ok(())
        }
}
