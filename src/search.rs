use std::sync::atomic;
use std::sync::{self};
use std::time;

use crate::chess::*;
use crate::eval::Eval;
use crate::moves::Mv;

pub const INF: i32 = 1e9 as i32;

#[derive(Debug, Default, Clone)]
pub struct Search {
        pub pos: Position,
        pub depth: u32,
        pub time_limit: u128,
        pub stop: sync::Arc<atomic::AtomicBool>,
}

impl Search {
        pub fn go(&mut self) -> Option<Mv> {
                let mut best = None;
                let mut alpha = -INF;
                let start = time::Instant::now();

                for depth in 1..=self.depth {
                        for &mv in &*self.pos.mvs() {
                                self.pos.make_mv(mv);
                                let eval = -self.minimax(depth, -INF, -alpha);
                                self.pos.un_mv(mv);

                                if eval >= alpha {
                                        alpha = eval;
                                        best = Some(mv);
                                }

                                if self.stop.load(atomic::Ordering::Relaxed) {
                                        break;
                                }
                                if start.elapsed().as_millis() > self.time_limit {
                                        break;
                                }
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
                        let eval = -self.minimax(depth - 1, -beta, -alpha);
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
