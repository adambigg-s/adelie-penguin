use crate::chess::*;
use crate::types::*;

#[derive(Debug)]
pub struct Eval<'r> {
        pub pos: &'r Position,
        pub side: Side,
}

impl<'r> Eval<'r> {
        pub fn eval(&self) -> i32 {
                let mut score = 0;
                let mut bb = self.pos.board.occupancy();

                while bb > 0 {
                        let t = bb.pop_end();
                        let Some(p) = self.pos.board.pieces[t.as_offset()] else {
                                unreachable!("The occ bitboard is synced with pieces board");
                        };

                        let wt = self.wt(p);
                        let pen = self.pen(p) * self.dist(t);
                        let total = wt - pen;

                        match p.side {
                                Black => score -= total,
                                White => score += total,
                        };
                }

                match self.side {
                        Black => -score,
                        White => score,
                }
        }

        fn wt(&self, p: Piece) -> i32 {
                match p.class {
                        Pawn => 1000,
                        Knight => 2000,
                        Bishop => 3000,
                        Rook => 3500,
                        Queen => 9000,
                        King => 0,
                }
        }

        fn pen(&self, p: Piece) -> i32 {
                match p.class {
                        Pawn => 10,
                        Knight => 60,
                        Bishop => 40,
                        Rook => 20,
                        Queen => 40,
                        King => 0,
                }
        }

        fn dist(&self, t: Tile) -> i32 {
                const CENTER: nalgebra::Vector2<i8> = nalgebra::Vector2::new(4, 4);
                let pos = nalgebra::Vector2::new(t.col() as i8, t.row() as i8);
                (CENTER - pos).max() as i32
        }
}
