use std::sync;
use std::sync::atomic;
use std::time;

use crate::chess::*;
use crate::consts::*;
use crate::engine::*;
use crate::eval::*;
use crate::move_ordering::*;
use crate::moves::*;
use crate::ttable::*;

pub const INF: i32 = 1e9 as i32;
pub const CM: i32 = -INF + 1;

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
        pub start: Option<time::Instant>,
        pub stop: Option<time::Instant>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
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
        pub fn go(&mut self) -> Response
        {
                let start = self.setup_search();

                // let mut moves = self.ordered_moves(None);
                let mut mvs = self.pos.mvs();
                let mut best_move = mvs.first().copied();

                'outer: for depth in 1 ..= self.params.max_depth
                {
                        // self.order_moves(&mut moves, best_move);

                        let beta = INF;
                        let mut alpha = -INF;
                        let mut iter_best = None;

                        for mv in LazyOrdering::new(&mut mvs, &self.pos, best_move)
                        // for &mv in &moves
                        {
                                if mv.kind == Quiet && depth == self.params.max_depth
                                {
                                        continue;
                                }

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
                        self.telem.stop = Some(time::Instant::now());

                        log::debug!(
                                "Search to {} depth {} seldepth w/ {} nodes {} qnodes in {} ms",
                                self.telem.depth,
                                self.telem.sdepth,
                                self.telem.nodes,
                                self.telem.qnodes,
                                start.elapsed().as_millis()
                        );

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

                let alpha_base = alpha;
                let mut tt_move = None;
                if let Some(tte) = stm_ttable().get(self.pos.hash)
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

                let mut best = -INF;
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
                                return CM + ply as i32;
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

                let mut mvs = self.pos.mvs_loud();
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

        // pub fn go(&mut self) -> Response
        //         {
        //                 let start = self.setup_search();

        //                 let mut moves = self.ordered_moves(None);
        //                 let mut best_move = moves.first().copied();

        //                 'outer: for depth in 1 ..= self.params.max_depth
        //                 {
        //                         self.order_moves(&mut moves, best_move);

        //                         let beta = INF;
        //                         let mut alpha = -INF;
        //                         let mut iter_best = None;

        //                         for &mv in &moves
        //                         {
        //                                 self.pos.make_mv(mv);
        //                                 let score = -self.minimax(depth - 1, 1, -beta, -alpha);
        //                                 self.pos.un_mv(mv);

        //                                 if self.stopped
        //                                 {
        //                                         log::debug!("Stop requested: {} curr best", score);
        //                                         break 'outer;
        //                                 }

        //                                 if score > alpha
        //                                 {
        //                                         alpha = score;
        //                                         iter_best = Some(mv);
        //                                 }
        //                         }

        //                         if let Some(mv) = iter_best
        //                         {
        //                                 best_move = Some(mv);
        //                         }

        //                         self.telem.depth = depth;
        //                         self.telem.stop = Some(time::Instant::now());

        //                         log::debug!(
        //                                 "Search to {} depth {} seldepth w/ {} nodes {} qnodes in {} ms",
        //                                 self.telem.depth,
        //                                 self.telem.sdepth,
        //                                 self.telem.nodes,
        //                                 self.telem.qnodes,
        //                                 start.elapsed().as_millis()
        //                         );

        //                         debug_assert!(alpha != i32::MAX);
        //                 }

        //                 if self.params.tt
        //                 {
        //                         log::debug!(
        //                                 "Hash table util after search: {}% Total: {}% TC: {} TICK: {}",
        //                                 (stm_ttable().hashfull(self.params.tc) * 100.0) as u32,
        //                                 (stm_ttable().hashfull_any() * 100.0) as u32,
        //                                 stm_ttable().tc(),
        //                                 self.params.tc
        //                         );
        //                         log::debug!(
        //                                 "Search concluded to {} depth {} seldepth w/ {}% TT hits",
        //                                 self.telem.depth,
        //                                 self.telem.sdepth,
        //                                 (self.telem.tt_hits as f32 / self.telem.tt_smps as f32 * 100.0) as u32
        //                         );
        //                 }

        //                 Response {
        //                         bestmove: best_move,
        //                         flags: enumflags2::BitFlags::default(),
        //                         telem: self.telem,
        //                 }
        //         }

        //         fn minimax(&mut self, depth: u32, ply: u32, mut alpha: i32, beta: i32) -> i32
        //         {
        //                 self.telem.nodes += 1;
        //                 self.telem.sdepth = self.telem.sdepth.max(ply);

        //                 if self.should_stop()
        //                 {
        //                         self.stopped = true;
        //                 }

        //                 if self.stopped
        //                 {
        //                         return i32::MAX;
        //                 }

        //                 let alpha_base = alpha;
        //                 let mut tt_move = None;
        //                 if let Some(tte) = stm_ttable().get(self.pos.hash)
        //                         && self.params.tt
        //                 {
        //                         self.telem.tt_smps += 1;

        //                         tt_move = tte.best;
        //                         if tte.depth >= depth && ply > 0
        //                         {
        //                                 let score = tte.score;
        //                                 if match tte.cutoff
        //                                 {
        //                                         | Cutoff::Exact => true,
        //                                         | Cutoff::Lower => score >= beta,
        //                                         | Cutoff::Upper => score <= alpha,
        //                                 }
        //                                 {
        //                                         self.telem.tt_hits += 1;
        //                                         return score;
        //                                 }
        //                         }
        //                 }

        //                 let moves = self.ordered_moves(tt_move);

        //                 if depth == 0
        //                 {
        //                         return self.quiescence_go(depth, ply, alpha, beta);
        //                 }

        //                 let mut best = -INF;
        //                 let mut best_move = None;

        //                 for &mv in &moves
        //                 {
        //                         self.pos.make_mv(mv);
        //                         let score = -self.minimax(depth - 1, ply + 1, -beta, -alpha);
        //                         self.pos.un_mv(mv);

        //                         if score > best
        //                         {
        //                                 best = score;
        //                                 best_move = Some(mv);
        //                                 if score > alpha
        //                                 {
        //                                         alpha = score;
        //                                 }
        //                         }
        //                         if score >= beta
        //                         {
        //                                 break;
        //                         }
        //                 }

        //                 if moves.is_empty()
        //                 {
        //                         // log::debug!("Move list is empty: {:?}", self.telem);
        //                         // log::debug!("\n{}", self.pos);
        //                         // log::debug!(
        //                         //         "{}",
        //                         //         self.pos.to_fen().unwrap_or("Couldn't convert pos to fen".to_string())
        //                         // );
        //                         if self.pos.in_check()
        //                         {
        //                                 return CM + ply as i32;
        //                         }
        //                         else
        //                         {
        //                                 return 0;
        //                         }
        //                 }

        //                 let cutoff = if best <= alpha_base
        //                 {
        //                         Cutoff::Upper
        //                 }
        //                 else if best >= beta
        //                 {
        //                         Cutoff::Lower
        //                 }
        //                 else
        //                 {
        //                         Cutoff::Exact
        //                 };

        //                 if !self.stopped && self.params.tt
        //                 {
        //                         stm_ttable().set(
        //                                 self.pos.hash,
        //                                 Entry {
        //                                         hash: self.pos.hash,
        //                                         score: best,
        //                                         depth,
        //                                         best: best_move,
        //                                         cutoff,
        //                                         tc: self.params.tc,
        //                                 },
        //                         );
        //                 }

        //                 best
        //         }

        //         fn quiescence_go(&mut self, _depth: u32, _ply: u32, mut alpha: i32, beta: i32) -> i32
        //         {
        //                 self.telem.nodes += 1;
        //                 self.telem.qnodes += 1;
        //                 self.telem.sdepth = self.telem.sdepth.max(_ply);

        //                 let mut best = Eval {
        //                         pos: &self.pos,
        //                         mvgen: &self.pos.mvgen(),
        //                         side: self.pos.side,
        //                 }
        //                 .eval();

        //                 if self.should_stop()
        //                 {
        //                         self.stopped = true;
        //                 }

        //                 if self.stopped
        //                 {
        //                         return i32::MAX;
        //                 }

        //                 if best >= beta
        //                 {
        //                         return best;
        //                 }
        //                 if best > alpha
        //                 {
        //                         alpha = best;
        //                 }

        //                 let mut mvs = self.pos.mvs_loud();
        //                 self.order_moves(&mut mvs, None);

        //                 for &mv in &mvs
        //                 {
        //                         self.pos.make_mv(mv);
        //                         let score = -self.quiescence_go(_depth, _ply + 1, -beta, -alpha);
        //                         self.pos.un_mv(mv);

        //                         if score >= beta
        //                         {
        //                                 return score;
        //                         }
        //                         if score > best
        //                         {
        //                                 best = score;
        //                         }
        //                         if score > alpha
        //                         {
        //                                 alpha = score;
        //                         }
        //                 }

        //                 best
        //         }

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

        // fn ordered_moves(&mut self, always_first: Option<Mv>) -> MvSet
        // {
        //         let mut mvs = self.pos.mvs();
        //         self.order_moves(&mut mvs, always_first);
        //         mvs
        // }

        // // https://chessprogramming.org/MVV-LVA
        // fn order_moves(&self, mvs: &mut MvSet, always_first: Option<Mv>)
        // {
        //         mvs.sort_unstable_by_key(|&mv| {
        //                 if Some(mv) == always_first
        //                 {
        //                         return cmp::Reverse(i32::MAX);
        //                 }

        //                 let a = self.pos.board.pieces[mv.from.as_offset()];
        //                 let v = self.pos.board.pieces[mv.to.as_offset()];

        //                 cmp::Reverse(match (a, v)
        //                 {
        //                         | (Some(a), Some(v)) =>
        //                         {
        //                                 10 * v.class as usize as i32 - a.class as usize as i32
        //                         }
        //                         | _ => 0,
        //                 })
        //         });
        // }
}

// #[cfg(test)]
// mod tests
// {
//         use super::*;
//         use crate::fen::*;
//         use crate::types::*;

//         #[test]
//         fn mvv_lva() -> anyhow::Result<()>
//         {
//                 MvCache::generate();
//                 let pos = Position::from_fen("8/8/4q3/3P1Q2/8/8/8/K7 w KQkq - 0 1")?;
//                 let mut search = Search {
//                         pos,
//                         ..Default::default()
//                 };
//                 let mut mvs = search.pos.mvs();
//                 search.order_moves(&mut mvs, None);
//                 assert2::assert!(
//                         mvs[0] == Mv {
//                                 from: Tile::D5,
//                                 to: Tile::E6,
//                                 kind: Capture
//                         }
//                 );
//                 assert2::assert!(
//                         mvs[1] == Mv {
//                                 from: Tile::F5,
//                                 to: Tile::E6,
//                                 kind: Capture
//                         }
//                 );
//                 assert2::assert!(mvs.into_iter().skip(2).all(|mv| mv.kind == Quiet));
//                 Ok(())
//         }

//         #[test]
//         fn mvv_lva_always_first() -> anyhow::Result<()>
//         {
//                 MvCache::generate();
//                 let pos = Position::from_fen("8/8/4q3/3P1Q2/8/8/8/K7 w KQkq - 0 1")?;
//                 let mut search = Search {
//                         pos,
//                         ..Default::default()
//                 };
//                 let mut mvs = search.pos.mvs();
//                 let kq = Mv {
//                         from: Tile::A1,
//                         to: Tile::A2,
//                         kind: Quiet,
//                 };
//                 search.order_moves(&mut mvs, Some(kq));
//                 assert2::assert!(mvs[0] == kq);
//                 assert2::assert!(
//                         mvs[1] == Mv {
//                                 from: Tile::D5,
//                                 to: Tile::E6,
//                                 kind: Capture
//                         }
//                 );
//                 assert2::assert!(
//                         mvs[2] == Mv {
//                                 from: Tile::F5,
//                                 to: Tile::E6,
//                                 kind: Capture
//                         }
//                 );
//                 assert2::assert!(mvs.into_iter().skip(3).all(|mv| mv.kind == Quiet));
//                 Ok(())
//         }
// }
