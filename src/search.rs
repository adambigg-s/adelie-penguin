use std::sync;
use std::sync::atomic;
use std::time;

use crate::chess::*;
use crate::engine::*;
use crate::eval::*;
use crate::moves::*;

pub const INF: i32 = 1e9 as i32;

#[repr(u8)]
#[enumflags2::bitflags]
#[allow(unused_qualifications)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SearchFlags {
        Check,
        Checkmate,
        Stalemate,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Response {
        pub bestmove: Option<Mv>,
        pub flags: enumflags2::BitFlags<SearchFlags>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SearchParams {
        pub max_depth: u32,
        pub min_depth: u32,
        pub max_time: u128,
        pub min_time: u128,
}

#[derive(Debug, Default, Clone)]
pub struct Search {
        pub pos: Position,
        pub params: SearchParams,
        pub shared: sync::Arc<Shared>,
}

impl Search {
        pub fn go(&mut self) -> Option<Mv> {
                let mut best = None;
                let mut alpha = -INF;
                let start = time::Instant::now();

                for depth in 1..=self.params.max_depth {
                        for &mv in &*self.pos.mvs() {
                                self.pos.make_mv(mv);
                                let eval = -self.minimax(depth, -INF, -alpha);
                                self.pos.un_mv(mv);

                                if eval >= alpha {
                                        alpha = eval;
                                        best = Some(mv);
                                }

                                if self.shared.stop.load(atomic::Ordering::Relaxed) {
                                        break;
                                }
                                if start.elapsed().as_millis() > self.params.max_time {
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
