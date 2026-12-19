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
                        let wt = match p.class {
                                Pawn => 100,
                                Knight => 200,
                                Bishop => 300,
                                Rook => 350,
                                Queen => 900,
                                King => 2000,
                        };
                        match p.side {
                                Black => eval -= wt,
                                White => eval += wt,
                        };
                }

                match self.side {
                        Black => -eval,
                        White => eval,
                }
        }
}
