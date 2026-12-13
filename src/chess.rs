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
                match mv.kind {
                        Quiet => self.quiet_move(mv),
                        Capture => todo!(),
                        EnPassant => todo!(),
                        Castle => todo!(),
                }
        }

        fn quiet_move(&mut self, mv: Mv) {
                let Some(piece) = self.board.get(mv.from) else {
                        return;
                };
                self.board.remove(piece, mv.from);
                self.board.put(piece, mv.to);
        }

        pub fn un_mv(&mut self, mv: Mv) {
                todo!()
        }

        pub fn mvs(&self) -> MvSet {
                let mut out = MvSet::default();

                let side = self.board.side;
                // for class in CLASSES {
                //         MvGen { board: &self.board, cache: &self.mvcache }.generate(
                //                 Piece::new(side, class),
                //                 self.board.bb(side, class),
                //                 &mut out,
                //         );
                // }
                for class in CLASSES {
                        MvGen { board: &self.board, cache: &self.mvcache }.generate2(
                                Piece::new(side, class),
                                self.board.bb(side, class),
                                &mut out,
                        );
                }

                out
        }

        pub fn mvs_at(&self, tile: Tile) -> MvSet {
                let mut out = MvSet::default();

                if let Some(piece) = self.board.get(tile)
                        && piece.side == self.board.side
                {
                        MvGen { board: &self.board, cache: &self.mvcache }.generate2(
                                piece,
                                self.board.bb(piece.side, piece.class),
                                &mut out,
                        );
                }

                out
        }
}

#[cfg(test)]
mod tests {
        use super::*;

        #[test]
        fn mv_does_something() {
                todo!()
        }

        #[test]
        fn un_mv_undoes_mv() {
                todo!()
        }
}
