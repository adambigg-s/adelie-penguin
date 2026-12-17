use crate::board::*;
use crate::consts::*;
use crate::fen::*;
use crate::moves::*;
use crate::types::*;

#[derive(Debug, Clone, Copy)]
struct UndoState {
        hfmv: usize,
        ep: Option<Tile>,
        castle: enumflags2::BitFlags<CanCastle>,
        side: Side,
        mv: Mv,
}

#[derive(Debug /* Clone */)]
pub struct Chess {
        pub board: Board,
        pub half_cloc: usize,
        pub full_cloc: usize,

        pub mvcache: MvCache,
        undo: Vec<UndoState>,

        pub vboard: [Option<Piece>; 64],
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
                        ep: self.board.ep,
                        castle: self.board.castle,
                        side: self.board.side,
                        mv,
                });

                self.board.side = !self.board.side;
                self.half_cloc += 1;
                if self.board.side == White {
                        self.full_cloc += 1;
                }

                self.board.ep = None;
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

                        self.board.side = us.side;
                        self.half_cloc = us.hfmv;
                        if self.board.side != White {
                                self.full_cloc -= 1;
                        }
                        self.board.ep = us.ep;
                        self.board.castle = us.castle;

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
                let mut temp = MvSet::default();
                self.mvgen().generate(&mut temp);
                self.filter_legal(temp)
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
                        // let mut new_board = self.clone();
                        // new_board.make_mv(mv);
                        // if !new_board.in_check(self.board.side) {
                        //         out.push(mv);
                        // }

                        self.make_mv(mv);
                        if !self.in_check(self.board.side) {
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
        }

        fn en_passant_mv(&mut self, mv: Mv) {
                let Some(piece) = self.board.get(mv.from) else {
                        log::error!("Move can't be completed, capture piece missing");
                        return;
                };
                let ep_pos = match self.board.side {
                        Black => mv.to.shift(Dir::S),
                        White => mv.to.shift(Dir::N),
                };
                let Some(ep_victim_pos) = self.board.get(ep_pos) else {
                        log::error!("Move can't be completed, en passant victim missing");
                        return;
                };

                self.board.remove(ep_victim_pos, ep_pos);
                self.board.remove(piece, mv.from);
                self.board.put(piece, mv.to);
        }

        fn castle_mv(&mut self, mv: Mv) {
                let Some(king) = self.board.get(mv.from) else {
                        log::error!("Move can't be completed, no piece here");
                        return;
                };
                let (rf, rt) = match mv.to.col() {
                        6 => (mv.to.shift(Dir::E), mv.to.shift(Dir::W)),
                        2 => (mv.to.shift(Dir::W).shift(Dir::W), mv.to.shift(Dir::E)),
                        _ => {
                                log::error!("This castling location is invalid");
                                return;
                        }
                };
                let Some(rook) = self.board.get(rf) else {
                        log::error!("Move can't be completed, castling rook missing");
                        return;
                };

                self.board.remove(king, mv.from);
                self.board.remove(rook, rf);
                self.board.put(king, mv.to);
                self.board.put(rook, rt);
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
        }

        fn undo_quiet_mv(&self, mv: Mv) {
                todo!()
        }

        fn undo_capture_mv(&self, mv: Mv) {
                todo!()
        }

        fn undo_en_passant_mv(&self, mv: Mv) {
                todo!()
        }

        fn undo_caslte_mv(&self, mv: Mv) {
                todo!()
        }

        fn undo_quiet_promo(&self, mv: Mv, class: Class) {
                todo!()
        }

        fn undo_capture_promo(&self, mv: Mv, class: Class) {
                todo!()
        }

        fn update_en_passant(&mut self, mv: Mv) {
                if self.board.get(mv.from).is_some_and(|piece| piece.class == Pawn) {
                        let fr = mv.from.row();
                        let tr = mv.to.row();
                        if fr.abs_diff(tr) == 2 {
                                self.board.ep = Some(rc((fr + tr) / 2, mv.from.col()));
                        }
                }
        }

        fn update_castle_rights(&mut self, mv: Mv) {
                for t in [mv.from, mv.to] {
                        match t {
                                Tile::A1 => self.board.castle.remove(WhiteQueen),
                                Tile::H1 => self.board.castle.remove(WhiteKing),
                                Tile::A8 => self.board.castle.remove(BlackQueen),
                                Tile::H8 => self.board.castle.remove(BlackKing),
                                Tile::E1 => self.board.castle.remove(WhiteKing | WhiteQueen),
                                Tile::E8 => self.board.castle.remove(BlackKing | BlackQueen),
                                _ => {}
                        }
                }
        }

        fn mvgen<'r>(&'r self) -> MvGen<'r> {
                MvGen { board: &self.board, cache: &self.mvcache }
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
        #[should_panic]
        fn un_mv() {
                todo!()
        }
}
