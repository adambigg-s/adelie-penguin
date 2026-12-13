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

        pub fn un_mv(&mut self, mv: Mv) {
                _ = mv;
                todo!()
        }

        pub fn mvs(&self) -> MvSet {
                let mut out = MvSet::default();

                MvGen { board: &self.board, cache: &self.mvcache }.generate(&mut out);

                out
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

        fn quiet_move(&mut self, mv: Mv) {
                let Some(piece) = self.board.get(mv.from) else {
                        log::error!("Move can't be completed, no piece here");
                        return;
                };
                self.board.put(piece, mv.to);
                self.board.remove(piece, mv.from);
        }

        // pub fn mvs(&self) -> MvSet {
        //         let mut out = MvSet::default();

        //         let side = self.board.side;
        //         // for class in CLASSES {
        //         //         MvGen { board: &self.board, cache: &self.mvcache }.generate(
        //         //                 Piece::new(side, class),
        //         //                 self.board.bb(side, class),
        //         //                 &mut out,
        //         //         );
        //         // }
        //         for class in CLASSES {
        //                 MvGen { board: &self.board, cache: &self.mvcache }.generate2(
        //                         Piece::new(side, class),
        //                         self.board.bb(side, class),
        //                         &mut out,
        //                 );
        //         }

        //         out
        // }
}

#[cfg(test)]
mod tests {
        use super::*;

        #[test]
        fn mv_does_something() {
                let mut chess = Chess::start_pos();
                chess.make_mv(Mv { from: Tile::A2, to: Tile::A3, kind: Quiet });
                assert2::assert!(chess.board.get(Tile::A2) == None);
                assert2::assert!(chess.board.get(Tile::A3) == Some(Piece::new(White, Pawn)));
        }

        #[test]
        fn un_mv_undoes_mv() {
                todo!()
        }
}
