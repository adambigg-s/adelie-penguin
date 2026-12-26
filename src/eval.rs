use crate::chess::*;
use crate::moves::stm_mvcache;
use crate::types::*;

#[derive(Debug)]
pub struct Eval<'r>
{
        pub pos: &'r Position,
        pub side: Side,
}

impl<'r> Eval<'r>
{
        pub fn eval(&self) -> i32
        {
                let mut score = 0;
                let bb = self.pos.board.occupancy();

                for t in bb
                {
                        let Some(p) = self.pos.board.pieces[t.as_offset()]
                        else
                        {
                                unreachable!("The occ bitboard is synced with pieces board");
                        };

                        let wt = self.wt(p);
                        let pen = self.pen(p) * self.dist(t);
                        let total = wt - pen;

                        match p.side
                        {
                                | Black => score -= total,
                                | White => score += total,
                        };
                }

                match self.side
                {
                        | Black => -score,
                        | White => score,
                }
        }

        fn wt(&self, p: Piece) -> i32
        {
                match p.class
                {
                        | Pawn => 1000,
                        | Knight => 3200,
                        | Bishop => 3500,
                        | Rook => 5000,
                        | Queen => 9000,
                        | King => 0,
                }
        }

        fn pen(&self, p: Piece) -> i32
        {
                match p.class
                {
                        | Pawn => 25,
                        | Knight => 50,
                        | Bishop => 40,
                        | Rook => 40,
                        | Queen => 30,
                        | King => -20,
                }
        }

        fn dist(&self, t: Tile) -> i32
        {
                stm_mvcache().mnht_dist[t.as_offset()] as i32
        }
}
