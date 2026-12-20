use crate::chess::*;
use crate::types::*;

#[derive(Debug)]
pub struct Eval<'r> {
        pub pos: &'r Position,
        pub side: Side,
}

impl<'r> Eval<'r> {
        pub fn eval(&self) -> i32 {
                let mut eval = 0;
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
                                Black => eval -= total,
                                White => eval += total,
                        };
                }

                match self.side {
                        Black => -eval,
                        White => eval,
                }
        }

        fn wt(&self, p: Piece) -> i32 {
                match p.class {
                        Pawn => 100,
                        Knight => 200,
                        Bishop => 300,
                        Rook => 350,
                        Queen => 900,
                        King => 2000,
                }
        }

        fn pen(&self, p: Piece) -> i32 {
                match p.class {
                        Pawn => 0,
                        Knight => 8,
                        Bishop => 10,
                        Rook => 12,
                        Queen => 16,
                        King => 0,
                }
        }

        fn dist(&self, t: Tile) -> i32 {
                const CENTER: nalgebra::Vector2<i8> = nalgebra::Vector2::new(4, 4);
                let pos = nalgebra::Vector2::new(t.col() as i8, t.row() as i8);
                (CENTER - pos).max() as i32
        }
}
