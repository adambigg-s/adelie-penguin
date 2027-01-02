use std::sync;
use std::sync::atomic;
use std::sync::mpsc;
use std::time;

use crate::chess::*;
use crate::consts::*;
use crate::engine::*;
use crate::eval::*;
use crate::move_ordering::*;
use crate::moves::*;
use crate::ttable::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Response
{
        pub bestmove: Option<Mv>,
        pub flags: enumflags2::BitFlags<SearchFlags>,
        pub telem: Telem,
}

#[repr(u8)]
#[enumflags2::bitflags]
#[allow(unused_qualifications)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SearchFlags
{
        Info,
        Check,
        Checkmate,
        Stalemate,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Telem
{
        pub depth: u32,
        pub sdepth: u32,
        pub nodes: u32,
        pub qnodes: u32,
        pub tt_smps: u32,
        pub tt_hits: u32,
        pub hashfull: u32,
        pub alpha: i32,
        pub best: Option<Mv>,
        pub start: Option<time::Instant>,
        pub stop: Option<time::Instant>,
}

#[derive(derive_setters::Setters, Debug, Default, Clone, Copy, PartialEq, Eq)]
#[setters(prefix = "with_")]
pub struct Params
{
        pub max_depth: u32,
        pub min_depth: u32,
        pub max_time: u64,
        pub min_time: u64,
        pub tc: u8,
        pub tt: bool,
}

#[derive(Debug, Default, Clone)]
pub struct Search
{
        pub pos: Position,
        pub params: Params,
        pub shared: sync::Arc<Shared>,

        pub telem: Telem,
        pub deadline: Option<time::Instant>,
        pub stopped: bool,
}

impl Search
{
        pub fn go(&mut self, tx: mpsc::Sender<EngineArg>) -> Response
        {
                let start = self.setup_search();

                // let mut moves = self.ordered_moves(None);
                let mut mvs = self.pos.mvs();
                let mut best_move = mvs.first().copied();

                'outer: for depth in 1 ..= self.params.max_depth
                {
                        // self.order_moves(&mut moves, best_move);

                        let beta = SEARCH_INF;
                        let mut alpha = -SEARCH_INF;
                        let mut iter_best = None;

                        for mv in LazyOrdering::new(&mut mvs, &self.pos, best_move)
                        // for &mv in &moves
                        {
                                self.pos.make_mv(mv);
                                let score = -self.minimax(depth - 1, 1, -beta, -alpha);
                                self.pos.un_mv(mv);

                                if self.stopped
                                {
                                        log::debug!("Stop requested: {} curr best", score);
                                        break 'outer;
                                }

                                if score > alpha
                                {
                                        alpha = score;
                                        iter_best = Some(mv);
                                }
                        }

                        if let Some(mv) = iter_best
                        {
                                best_move = Some(mv);
                        }

                        self.telem.depth = depth;
                        self.telem.alpha = alpha;
                        self.telem.best = best_move;
                        self.telem.hashfull = (stm_ttable().hashfull_any() * 100.0).round() as u32;
                        self.telem.stop = Some(time::Instant::now());

                        log::debug!(
                                "Search to {} depth {} seldepth w/ {} nodes {} qnodes in {} ms",
                                self.telem.depth,
                                self.telem.sdepth,
                                self.telem.nodes,
                                self.telem.qnodes,
                                start.elapsed().as_millis()
                        );

                        _ = tx.send(EngineArg::Internal(Response {
                                bestmove: None,
                                flags: enumflags2::BitFlags::from_flag(SearchFlags::Info),
                                telem: self.telem,
                        }));

                        debug_assert!(alpha != i32::MAX);
                }

                if self.params.tt
                {
                        log::debug!(
                                "Hash table util after search: {}% Total: {}% TC: {} TICK: {}",
                                (stm_ttable().hashfull(self.params.tc) * 100.0) as u32,
                                (stm_ttable().hashfull_any() * 100.0) as u32,
                                stm_ttable().tc(),
                                self.params.tc
                        );
                        log::debug!(
                                "Search concluded to {} depth {} seldepth w/ {}% TT hits",
                                self.telem.depth,
                                self.telem.sdepth,
                                (self.telem.tt_hits as f32 / self.telem.tt_smps as f32 * 100.0) as u32
                        );
                }

                Response {
                        bestmove: best_move,
                        flags: enumflags2::BitFlags::default(),
                        telem: self.telem,
                }
        }

        fn minimax(&mut self, depth: u32, ply: u32, mut alpha: i32, beta: i32) -> i32
        {
                self.telem.nodes += 1;
                self.telem.sdepth = self.telem.sdepth.max(ply);

                if self.should_stop()
                {
                        self.stopped = true;
                }

                if self.stopped
                {
                        return i32::MAX;
                }

                if self.pos.is_draw()
                {
                        return 0;
                }

                let alpha_base = alpha;
                let mut tt_move = None;
                if let Some(tte) = stm_ttable().get(self.pos.hash, ply)
                        && self.params.tt
                {
                        self.telem.tt_smps += 1;
                        tt_move = tte.best;
                        if tte.depth >= depth && ply > 0
                        {
                                let score = tte.score;
                                if match tte.cutoff
                                {
                                        | Cutoff::Exact => true,
                                        | Cutoff::Lower => score >= beta,
                                        | Cutoff::Upper => score <= alpha,
                                }
                                {
                                        self.telem.tt_hits += 1;
                                        return score;
                                }
                        }
                }

                // let mut mvs = self.ordered_moves(tt_move);

                if depth == 0
                {
                        return self.quiescence_go(depth, ply, alpha, beta);
                }

                let mut best = -SEARCH_INF;
                let mut best_move = None;
                let mut mvs = self.pos.mvs();

                for mv in LazyOrdering::new(&mut mvs, &self.pos, tt_move)
                // for &mv in &moves
                {
                        self.pos.make_mv(mv);
                        let score = -self.minimax(depth - 1, ply + 1, -beta, -alpha);
                        self.pos.un_mv(mv);

                        if score > best
                        {
                                best = score;
                                best_move = Some(mv);
                                if score > alpha
                                {
                                        alpha = score;
                                }
                        }
                        if score >= beta
                        {
                                break;
                        }
                }

                if mvs.is_empty()
                {
                        // log::debug!("Move list is empty: {:?}", self.telem);
                        // log::debug!("\n{}", self.pos);
                        // log::debug!(
                        //         "{}",
                        //         self.pos.to_fen().unwrap_or("Couldn't convert pos to fen".to_string())
                        // );
                        if self.pos.in_check()
                        {
                                return SEARCH_CMED + ply as i32;
                        }
                        else
                        {
                                return 0;
                        }
                }

                let cutoff = if best <= alpha_base
                {
                        Cutoff::Upper
                }
                else if best >= beta
                {
                        Cutoff::Lower
                }
                else
                {
                        Cutoff::Exact
                };

                if !self.stopped && self.params.tt
                {
                        stm_ttable().set(
                                self.pos.hash,
                                ply,
                                Entry {
                                        hash: self.pos.hash,
                                        score: best,
                                        depth,
                                        best: best_move,
                                        cutoff,
                                        tc: self.params.tc,
                                },
                        );
                }

                best
        }

        fn quiescence_go(&mut self, _depth: u32, _ply: u32, mut alpha: i32, beta: i32) -> i32
        {
                self.telem.nodes += 1;
                self.telem.qnodes += 1;
                self.telem.sdepth = self.telem.sdepth.max(_ply);

                let mut best = Eval {
                        pos: &self.pos,
                        mvgen: &mut self.pos.mvgen(),
                        side: self.pos.side,
                }
                .eval();

                if self.should_stop()
                {
                        self.stopped = true;
                }

                if self.stopped
                {
                        return i32::MAX;
                }

                if best >= beta
                {
                        return best;
                }
                if best > alpha
                {
                        alpha = best;
                }

                let mut mvs = if self.pos.in_check() { self.pos.mvs() } else { self.pos.mvs_loud() };
                // self.order_moves(&mut mvs, None);

                for mv in LazyOrdering::new(&mut mvs, &self.pos, None)
                // for &mv in &mvs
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

        fn setup_search(&mut self) -> time::Instant
        {
                let start = time::Instant::now();
                self.telem = Telem {
                        start: Some(start),
                        ..Default::default()
                };
                self.params.tc = stm_ttable().inc_tc();
                self.stopped = false;
                self.deadline =
                        Some(time::Instant::now() + time::Duration::from_micros(self.params.max_time));
                start
        }

        fn should_stop(&self) -> bool
        {
                self.telem.nodes.is_multiple_of(SEARCH_STOP_CHECK)
                        && (self.shared.stop.load(atomic::Ordering::Relaxed)
                                || self.deadline.is_some_and(|dl| time::Instant::now() > dl))
        }
}
