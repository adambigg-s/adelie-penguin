use crate::board::*;
use crate::consts::*;
use crate::enummap::*;
use crate::fen::*;
use crate::moves::*;
use crate::stack::*;
use crate::types::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UndoState {
        hfmv: usize,
        flmv: usize,
        ep: Option<Tile>,
        castle: enumflags2::BitFlags<CanCastle>,
        side: Side,
        mv: Mv,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Chess {
        pub mvcache: MvCache,

        pub board: Board,
        pub vboard: [Option<Piece>; 64],
        pub captures: EnumMap<UNIQUE_SIDES, Stack<SIDE_PIECE_COUNT, Piece>, Side>,
        pub ep: Option<Tile>,
        pub castle: enumflags2::BitFlags<CanCastle>,
        pub side: Side,

        pub undo: Vec<UndoState>,

        pub half_cloc: usize,
        pub full_cloc: usize,
}

impl Default for Chess {
        fn default() -> Self {
                Self {
                        board: Default::default(),
                        half_cloc: HFMV_START,
                        full_cloc: FLMV_START,
                        undo: Default::default(),
                        mvcache: Default::default(),
                        vboard: [None; 64],
                        captures: Default::default(),
                        ep: Default::default(),
                        castle: enumflags2::BitFlags::default(),
                        side: Default::default(),
                }
        }
}

impl Chess {
        pub fn new() -> Self {
                Self::default()
        }

        pub fn start_pos() -> Self {
                Self::from_fen(DEFAULT_FEN).unwrap()
        }

        pub fn make_mv(&mut self, mv: Mv) {
                self.undo.push(UndoState {
                        hfmv: self.half_cloc,
                        flmv: self.full_cloc,
                        ep: self.ep,
                        castle: self.castle,
                        side: self.side,
                        mv,
                });

                self.side = !self.side;
                self.half_cloc += 1;
                if self.side == White {
                        self.full_cloc += 1;
                }

                self.ep = None;
                self.update_en_passant(mv);
                self.update_castle_rights(mv);

                match mv.kind {
                        Quiet => self.quiet_mv(mv),
                        Capture => self.capture_mv(mv),
                        EnPassant => self.en_passant_mv(mv),
                        Castle => self.castle_mv(mv),
                        QuietPromotion(class) => self.quiet_promo(mv, class),
                        CapturePromotion(class) => self.capture_promo(mv, class),
                }
        }

        pub fn un_mv(&mut self, mv: Mv) {
                if let Some(us) = self.undo.pop() {
                        debug_assert!(mv == us.mv);

                        self.side = us.side;
                        self.half_cloc = us.hfmv;
                        self.full_cloc = us.flmv;
                        self.half_cloc = us.hfmv;
                        self.ep = us.ep;
                        self.castle = us.castle;

                        match us.mv.kind {
                                Quiet => self.undo_quiet_mv(mv),
                                Capture => self.undo_capture_mv(mv),
                                EnPassant => self.undo_en_passant_mv(mv),
                                Castle => self.undo_caslte_mv(mv),
                                QuietPromotion(class) => self.undo_quiet_promo(mv, class),
                                CapturePromotion(class) => self.undo_capture_promo(mv, class),
                        }
                }
        }

        pub fn mvs(&mut self) -> MvSet {
                let mut mvs = MvSet::default();
                self.mvgen().generate(&mut mvs);
                self.filter_legal(mvs)
        }

        pub fn mvs_at(&mut self, tile: Tile) -> MvSet {
                let mvs = self.mvs();
                let mut out = MvSet::default();
                for &mv in &*mvs {
                        if mv.from == tile {
                                out.push(mv);
                        }
                }
                out
        }

        fn filter_legal(&mut self, mvs: MvSet) -> MvSet {
                let mut out = MvSet::default();
                for &mv in &*mvs {
                        self.make_mv(mv);
                        if !self.in_check(!self.side) {
                                out.push(mv);
                        }
                        self.un_mv(mv);
                }
                out
        }

        fn in_check(&self, side: Side) -> bool {
                let king_sq = self.board.king_sq(side);
                self.mvgen().is_attacked(!side, king_sq)
        }

        fn quiet_mv(&mut self, mv: Mv) {
                let Some(piece) = self.board.get(mv.from) else {
                        log::error!("Move can't be completed, no piece here");
                        return;
                };
                self.board.remove(piece, mv.from);
                self.board.put(piece, mv.to);
        }

        fn capture_mv(&mut self, mv: Mv) {
                let (Some(from), Some(to)) = (self.board.get(mv.from), self.board.get(mv.to)) else {
                        log::error!("Move can't be completed, capture piece missing");
                        return;
                };
                self.board.remove(from, mv.from);
                self.board.remove(to, mv.to);
                self.board.put(from, mv.to);
                self.captures[to.side].push(to);
        }

        fn en_passant_mv(&mut self, mv: Mv) {
                let Some(pawn) = self.board.get(mv.from) else {
                        log::error!("Move can't be completed, no piece here");
                        return;
                };
                let ep_pos = match self.side {
                        Black => mv.to.shift(Dir::S),
                        White => mv.to.shift(Dir::N),
                };
                let Some(ep_victim) = self.board.get(ep_pos) else {
                        log::error!("Move can't be completed, en passant victim missing");
                        return;
                };

                self.board.remove(ep_victim, ep_pos);
                self.board.remove(pawn, mv.from);
                self.board.put(pawn, mv.to);
                self.captures[ep_victim.side].push(ep_victim);
        }

        fn castle_mv(&mut self, mv: Mv) {
                let Some(king) = self.board.get(mv.from) else {
                        log::error!("Move can't be completed, no piece here");
                        return;
                };
                let (rook_from, rook_to) = match mv.to.col() {
                        6 => (mv.to.shift(Dir::E), mv.to.shift(Dir::W)),
                        2 => (mv.to.shift(Dir::W).shift(Dir::W), mv.to.shift(Dir::E)),
                        _ => {
                                log::error!("This castling location is invalid");
                                return;
                        }
                };
                let Some(rook) = self.board.get(rook_from) else {
                        log::error!("Move can't be completed, castling rook missing");
                        return;
                };

                self.board.remove(king, mv.from);
                self.board.remove(rook, rook_from);
                self.board.put(king, mv.to);
                self.board.put(rook, rook_to);
        }

        fn quiet_promo(&mut self, mv: Mv, class: Class) {
                let Some(pawn) = self.board.get(mv.from) else {
                        log::error!("Move can't be completed, no piece here");
                        return;
                };
                self.board.remove(pawn, mv.from);
                self.board.put(Piece::new(pawn.side, class), mv.to);
        }

        fn capture_promo(&mut self, mv: Mv, class: Class) {
                let (Some(pawn), Some(victim)) = (self.board.get(mv.from), self.board.get(mv.to)) else {
                        log::error!("Move can't be completed, capture piece missing");
                        return;
                };
                self.board.remove(pawn, mv.from);
                self.board.remove(victim, mv.to);
                self.board.put(Piece::new(pawn.side, class), mv.to);
                self.captures[victim.side].push(victim);
        }

        fn undo_quiet_mv(&mut self, mv: Mv) {
                let Some(piece) = self.board.get(mv.to) else {
                        log::error!("Undo can't be completed, no piece here");
                        return;
                };
                self.board.remove(piece, mv.to);
                self.board.put(piece, mv.from);
        }

        fn undo_capture_mv(&mut self, mv: Mv) {
                let Some(piece) = self.board.get(mv.to) else {
                        log::error!("Undo can't be completed, capture piece missing");
                        return;
                };
                let victim = self.captures[!self.side].pop();
                self.board.remove(piece, mv.to);
                self.board.put(piece, mv.from);
                self.board.put(victim, mv.to);
        }

        fn undo_en_passant_mv(&mut self, mv: Mv) {
                let Some(pawn) = self.board.get(mv.to) else {
                        log::error!("Undo can't be completed, no piece here");
                        return;
                };
                let ep_pos = match self.side {
                        Black => mv.to.shift(Dir::N),
                        White => mv.to.shift(Dir::S),
                };
                let ep_victim = self.captures[!self.side].pop();

                self.board.remove(pawn, mv.to);
                self.board.put(pawn, mv.from);
                self.board.put(ep_victim, ep_pos);
        }

        fn undo_caslte_mv(&mut self, mv: Mv) {
                let Some(king) = self.board.get(mv.to) else {
                        log::error!("Undo can't be completed, no piece here");
                        return;
                };
                let (rook_from, rook_to) = match mv.to.col() {
                        6 => (mv.to.shift(Dir::E), mv.to.shift(Dir::W)),
                        2 => (mv.to.shift(Dir::W).shift(Dir::W), mv.to.shift(Dir::E)),
                        _ => {
                                log::error!("This castling location is invalid");
                                return;
                        }
                };
                let Some(rook) = self.board.get(rook_to) else {
                        log::error!("Undo can't be completed, castling rook missing");
                        return;
                };

                self.board.remove(king, mv.to);
                self.board.remove(rook, rook_to);
                self.board.put(king, mv.from);
                self.board.put(rook, rook_from);
        }

        fn undo_quiet_promo(&mut self, mv: Mv, _: Class) {
                let Some(promo) = self.board.get(mv.to) else {
                        log::error!("Undo can't be completed, no piece here");
                        return;
                };
                self.board.remove(promo, mv.to);
                self.board.put(Piece::new(promo.side, Pawn), mv.from);
        }

        fn undo_capture_promo(&mut self, mv: Mv, _: Class) {
                let Some(promo) = self.board.get(mv.to) else {
                        log::error!("Undo can't be completed, no piece here");
                        return;
                };
                let victim = self.captures[!self.side].pop();
                self.board.remove(promo, mv.to);
                self.board.put(Piece::new(promo.side, Pawn), mv.from);
                self.board.put(victim, mv.to);
        }

        fn update_en_passant(&mut self, mv: Mv) {
                if self.board.get(mv.from).is_some_and(|piece| piece.class == Pawn) {
                        let fr = mv.from.row();
                        let tr = mv.to.row();
                        if fr.abs_diff(tr) == 2 {
                                self.ep = Some(rc((fr + tr) / 2, mv.from.col()));
                        }
                }
        }

        fn update_castle_rights(&mut self, mv: Mv) {
                for tile in [mv.from, mv.to] {
                        match tile {
                                Tile::A1 => self.castle.remove(WhiteQueen),
                                Tile::H1 => self.castle.remove(WhiteKing),
                                Tile::A8 => self.castle.remove(BlackQueen),
                                Tile::H8 => self.castle.remove(BlackKing),
                                Tile::E1 => self.castle.remove(WhiteKing | WhiteQueen),
                                Tile::E8 => self.castle.remove(BlackKing | BlackQueen),
                                _ => {}
                        }
                }
        }

        fn mvgen<'r>(&'r self) -> MvGen<'r> {
                MvGen {
                        board: &self.board,
                        cache: &self.mvcache,
                        side: self.side,
                        castle: self.castle,
                        ep: self.ep,
                }
        }
}

#[cfg(test)]
mod tests {
        use super::*;

        #[test]
        fn mv() {
                let mut chess = Chess::start_pos();
                chess.make_mv(Mv { from: Tile::A2, to: Tile::A3, kind: Quiet });
                assert2::assert!(chess.board.get(Tile::A2) == None);
                assert2::assert!(chess.board.get(Tile::A3) == Some(Piece::new(White, Pawn)));
        }

        #[test]
        fn unmv_quiet() {
                let mut chess = Chess::start_pos();
                let control = chess.clone();
                let mv = Mv { from: Tile::A2, to: Tile::A3, kind: Quiet };
                chess.make_mv(mv);
                chess.un_mv(mv);
                assert2::assert!(chess == control);
        }

        #[test]
        fn unmv_capture() {
                let mut chess = Chess::start_pos();
                let control = chess.clone();
                let mv = Mv { from: Tile::A2, to: Tile::B7, kind: Capture };
                chess.make_mv(mv);
                chess.un_mv(mv);
                assert2::assert!(chess == control);
        }
}
