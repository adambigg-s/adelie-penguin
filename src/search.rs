use std::sync;
use std::sync::atomic;
use std::time;

use crate::chess::*;
use crate::consts::*;
use crate::engine::*;
use crate::eval::*;
use crate::moves::*;

pub const INF: i32 = 1e9 as i32;
pub const CM: i32 = INF - 1;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Response
{
        pub bestmove: Option<Mv>,
        pub flags: enumflags2::BitFlags<SearchFlags>,
        pub telem: SearchTelem,
}

#[repr(u8)]
#[enumflags2::bitflags]
#[allow(unused_qualifications)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SearchFlags
{
        Check,
        Checkmate,
        Stalemate,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SearchParams
{
        pub max_depth: u32,
        pub min_depth: u32,
        pub max_time: u64,
        pub min_time: u64,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SearchTelem
{
        pub nodes: u32,
        pub depth: u32,
        pub start: Option<time::Instant>,
        pub stop: Option<time::Instant>,
}

#[derive(Debug, Default, Clone)]
pub struct Search
{
        pub pos: Position,
        pub params: SearchParams,
        pub shared: sync::Arc<Shared>,

        pub telem: SearchTelem,
        pub deadline: Option<time::Instant>,
        pub stopped: bool,
}

impl Search
{
        pub fn go(&mut self) -> Response
        {
                let start = time::Instant::now();
                self.telem = SearchTelem {
                        nodes: 0,
                        depth: 0,
                        start: Some(start),
                        stop: None,
                };
                self.stopped = false;
                self.deadline =
                        Some(time::Instant::now() + time::Duration::from_micros(self.params.max_time));

                let mut moves = self.pos.mvs();
                self.order_moves(&mut moves, None);
                let mut best = moves.inner.first().copied().map(|v| unsafe { v.assume_init() });

                'outer: for depth in 1 ..= self.params.max_depth
                {
                        self.order_moves(&mut moves, best);

                        let mut alpha = -INF;
                        let mut depth_best = None;

                        for &mv in &*moves
                        {
                                self.pos.make_mv(mv);
                                let score = -self.minimax(depth - 1, 1, -INF, -alpha);
                                self.pos.un_mv(mv);

                                if self.stopped
                                {
                                        break 'outer;
                                }

                                if score > alpha
                                {
                                        alpha = score;
                                        depth_best = Some(mv);
                                }
                        }

                        if let Some(mv) = depth_best
                        {
                                best = Some(mv);
                        }

                        self.telem.depth = depth;

                        log::debug!(
                                "Search to {} depth w/ {} nodes after {} ms",
                                self.telem.depth,
                                self.telem.nodes,
                                start.elapsed().as_millis()
                        );
                }

                self.telem.stop = Some(time::Instant::now());

                Response {
                        bestmove: best,
                        flags: enumflags2::BitFlags::default(),
                        telem: self.telem,
                }
        }

        fn minimax(&mut self, depth: u32, ply: i32, mut alpha: i32, beta: i32) -> i32
        {
                self.telem.nodes += 1;

                if self.telem.nodes.is_multiple_of(SEARCH_STOP_CHECK)
                        && (self.shared.stop.load(atomic::Ordering::Relaxed)
                                || self.deadline.is_some_and(|deadline| time::Instant::now() > deadline))
                {
                        self.stopped = true;
                }

                if depth == 0 || self.stopped
                {
                        return self.quiescence_go(depth, ply + 1, -beta, -alpha);
                }

                if self.stopped
                {
                        return 0;
                }

                let mut moves = self.pos.mvs();

                if moves.is_empty()
                {
                        return -CM + ply;
                }

                self.order_moves(&mut moves, None);

                for &mv in &*moves
                {
                        self.pos.make_mv(mv);
                        let score = -self.minimax(depth - 1, ply + 1, -beta, -alpha);
                        self.pos.un_mv(mv);

                        if score >= beta
                        {
                                return beta;
                        }
                        if score > alpha
                        {
                                alpha = score
                        }
                }

                alpha
        }

        fn quiescence_go(&mut self, _depth: u32, _ply: i32, mut alpha: i32, beta: i32) -> i32
        {
                let mut best = Eval {
                        pos: &self.pos,
                        side: self.pos.side,
                }
                .eval();
                if best >= beta
                {
                        return best;
                }
                if best > alpha
                {
                        alpha = best;
                }

                let mut mvs = self.pos.mvs_loud();
                self.order_moves(&mut mvs, None);

                for &mv in &*mvs
                {
                        self.pos.make_mv(mv);
                        let score = -self.quiescence_go(_depth, _ply + 1, -beta, -alpha);
                        self.pos.un_mv(mv);

                        if score >= beta
                        {
                                return score;
                        }
                        if score > best
                        {
                                best = score;
                        }
                        if score > alpha
                        {
                                alpha = score;
                        }
                }

                best
        }

        // https://chessprogramming.org/MVV-LVA
        fn order_moves(&self, mvs: &mut MvSet, always_first: Option<Mv>)
        {
                mvs.sort_unstable_by_key(|&mv| {
                        let mv = unsafe { mv.assume_init() };

                        if Some(mv) == always_first
                        {
                                return i32::MIN;
                        }

                        let a = self.pos.board.pieces[mv.from.as_offset()];
                        let v = self.pos.board.pieces[mv.to.as_offset()];

                        match (a, v)
                        {
                                | (Some(a), Some(v)) =>
                                {
                                        -(10 * v.class as usize as i32 - a.class as usize as i32)
                                }
                                | _ => 0,
                        }
                });
        }
}

#[cfg(test)]
mod tests
{}
