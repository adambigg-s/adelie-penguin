use crate::chess::*;
use crate::eval::Eval;
use crate::moves::Mv;

pub const INF: i32 = 1e9 as i32;

#[derive(Debug, Default, Clone, Copy)]
pub struct Search {
        pub pos: Position,
        pub depth: u32,
}

impl Search {
        pub fn go(&mut self) -> Option<Mv> {
                let mut best = None;
                let mut alpha = -INF;

                for &mv in &*self.pos.mvs() {
                        self.pos.make_mv(mv);
                        let eval = -self.minimax(self.depth, -INF, -alpha);
                        self.pos.un_mv(mv);

                        if eval >= alpha {
                                alpha = eval;
                                best = Some(mv);
                        }
                }

                best
        }

        fn minimax(&mut self, depth: u32, mut alpha: i32, beta: i32) -> i32 {
                if depth == 0 {
                        return Eval { pos: &self.pos, side: self.pos.side }.eval();
                }

                let mut best = -INF;
                for &mv in &*self.pos.mvs() {
                        self.pos.make_mv(mv);
                        let eval = self.minimax(depth - 1, -beta, -alpha);
                        self.pos.un_mv(mv);

                        best = best.max(eval);
                        alpha = alpha.max(eval);
                        if eval >= beta {
                                break;
                        }
                }

                best
        }
}
