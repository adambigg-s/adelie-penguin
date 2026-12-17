use crate::board::*;
use crate::consts::*;
use crate::fen::*;
use crate::moves::*;
use crate::types::*;

#[derive(Debug, Clone, Copy)]
pub struct Chess {
        pub board: Board,
        pub half_cloc: usize,
        pub full_cloc: usize,

        pub mvcache: MvCache,

        pub vboard: [Option<Piece>; 64],
}

impl Default for Chess {
        fn default() -> Self {
                Self {
                        board: Default::default(),
                        half_cloc: HFMV_START,
                        full_cloc: FLMV_START,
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
                self.board.side = !self.board.side;
                self.half_cloc += 1;
                if self.board.side == White {
                        self.full_cloc += 1;
                }
                match mv.kind {
                        Quiet => self.quiet_mv(mv),
                        Capture => self.capture_mv(mv),
                        EnPassant => self.en_passant_mv(mv),
                        Castle => self.castle_mv(mv),
                        QuietPromotion(class) => {}
                        CapturePromotion(class) => {}
                }
        }

        pub fn un_mv(&mut self, mv: Mv) {
                _ = mv;
                todo!()
        }

        pub fn mvs(&self) -> MvSet {
                let mut temp = MvSet::default();
                self.mvgen().generate(&mut temp);
                self.filter_legal(temp)
        }

        pub fn mvs_at(&self, tile: Tile) -> MvSet {
                let mvs = self.mvs();
                let mut out = MvSet::default();
                for &mv in &*mvs {
                        if mv.from == tile {
                                out.push(mv);
                        }
                }
                out
        }

        fn filter_legal(&self, mvs: MvSet) -> MvSet {
                let mut out = MvSet::default();
                for &mv in &*mvs {
                        let mut new_board = *self;
                        new_board.make_mv(mv);
                        if !new_board.in_check(self.board.side) {
                                out.push(mv);
                        }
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
                // let Some(piece) = self.board.get(mv.from) else {
                //         log::error!("Move can't be completed, no piece here");
                //         return;
                // };
                // self.board.remove(piece, mv.from);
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
