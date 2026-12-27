use std::cmp;
use std::sync;
use std::sync::atomic;
use std::time;

use crate::chess::*;
use crate::consts::*;
use crate::engine::*;
use crate::eval::*;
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
        pub nodes: u32,
        pub depth: u32,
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
        pub tick: u8,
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

                let mut moves = self.ordered_moves(None);
                let mut best_move = moves.first().copied();

                'outer: for depth in 1 ..= self.params.max_depth
                {
                        self.order_moves(&mut moves, best_move);

                        let beta = INF;
                        let mut alpha = -INF;
                        let mut iter_best = None;

                        for &mv in &moves
                        {
                                self.pos.make_mv(mv);
                                let score = -self.minimax(depth - 1, 1, -beta, -alpha);
                                self.pos.un_mv(mv);

                                if self.stopped
                                {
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

                        log::debug!(
                                "Search to {} depth w/ {} nodes after {} ms",
                                self.telem.depth,
                                self.telem.nodes,
                                start.elapsed().as_millis()
                        );
                }

                log::debug!(
                        "Hash table util after search: {:.2}%",
                        stm_ttable().utilization(self.params.tick) * 100.0
                );

                self.telem.stop = Some(time::Instant::now());

                Response {
                        bestmove: best_move,
                        flags: enumflags2::BitFlags::default(),
                        telem: self.telem,
                }
        }

        fn minimax(&mut self, depth: u32, ply: i32, mut alpha: i32, beta: i32) -> i32
        {
                self.telem.nodes += 1;

                if self.telem.nodes.is_multiple_of(SEARCH_STOP_CHECK)
                        && (self.shared.stop.load(atomic::Ordering::Relaxed)
                                || self.deadline.is_some_and(|dl| time::Instant::now() > dl))
                {
                        self.stopped = true;
                }

                if self.stopped
                {
                        return 0;
                }

                let moves = self.ordered_moves(None);

                if moves.is_empty()
                {
                        if self.pos.in_check()
                        {
                                return CM + ply;
                        }
                        else
                        {
                                return 0;
                        }
                }

                if depth == 0
                {
                        return self.quiescence_go(depth, ply, alpha, beta);
                }

                let mut best = -INF;

                for &mv in &moves
                {
                        self.pos.make_mv(mv);
                        let score = -self.minimax(depth - 1, ply + 1, -beta, -alpha);
                        self.pos.un_mv(mv);

                        if score > best
                        {
                                best = score;
                                if score > alpha
                                {
                                        alpha = score;
                                }
                        }
                        if score >= beta
                        {
                                return score;
                        }
                }

                best
        }

        // fn minimax(&mut self, depth: u32, ply: i32, mut alpha: i32, mut beta: i32) -> i32
        // {
        //         self.telem.nodes += 1;
        //         let alpha_naught = alpha;

        //         if self.telem.nodes.is_multiple_of(SEARCH_STOP_CHECK)
        //                 && (self.shared.stop.load(atomic::Ordering::Relaxed)
        //                         || self.deadline.is_some_and(|deadline| time::Instant::now() > deadline))
        //         {
        //                 self.stopped = true;
        //         }

        //         // let mut tt_move = None;
        //         // if let Some(entry) = stm_ttable().get(self.pos.hash)
        //         // {
        //         //         if entry.depth >= depth
        //         //         {
        //         //                 match entry.cutoff
        //         //                 {
        //         //                         | Cutoff::Exact =>
        //         //                         {
        //         //                                 if entry.depth >= depth
        //         //                                 {
        //         //                                         return entry.eval;
        //         //                                 }
        //         //                         }
        //         //                         | Cutoff::Lower => alpha = alpha.max(entry.eval),
        //         //                         | Cutoff::Upper => beta = beta.min(entry.eval),
        //         //                 }
        //         //         }

        //         //         if alpha >= beta
        //         //         {
        //         //                 return entry.eval;
        //         //         }
        //         //         tt_move = entry.best;
        //         // }

        //         if self.stopped
        //         {
        //                 return 0;
        //         }

        //         if depth == 0
        //         {
        //                 return self.quiescence_go(depth, ply + 1, alpha, beta);
        //         }

        //         let mut moves = self.pos.mvs();

        //         if moves.is_empty()
        //         {
        //                 return CM + ply;
        //         }

        //         // let tt_move = if entry.key == self.pos.hash { entry.best } else { None };
        //         // self.order_moves(&mut moves, tt_move);

        //         self.order_moves(&mut moves, None);

        //         let mut best_score = -INF;
        //         let mut best_move = None;

        //         for &mv in &moves
        //         {
        //                 self.pos.make_mv(mv);
        //                 let score = -self.minimax(depth - 1, ply + 1, -beta, -alpha);
        //                 self.pos.un_mv(mv);

        //                 if score > best_score
        //                 {
        //                         best_score = score;
        //                         best_move = Some(mv);
        //                 }
        //                 alpha = alpha.max(score);

        //                 if alpha >= beta
        //                 {
        //                         break;
        //                 }
        //         }

        //         // let cutoff = if best_score <= alpha_naught
        //         // {
        //         //         Cutoff::Upper
        //         // }
        //         // else if best_score >= beta
        //         // {
        //         //         Cutoff::Lower
        //         // }
        //         // else
        //         // {
        //         //         Cutoff::Exact
        //         // };

        //         // stm_ttable().set(
        //         //         self.pos.hash,
        //         //         Entry {
        //         //                 hash: self.pos.hash,
        //         //                 eval: best_score,
        //         //                 depth,
        //         //                 best: best_move,
        //         //                 cutoff,
        //         //                 tc: self.params.tick,
        //         //         },
        //         // );

        //         best_score
        // }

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

                for &mv in &mvs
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
                self.params.tick = stm_ttable().inc_tc();
                self.stopped = false;
                self.deadline =
                        Some(time::Instant::now() + time::Duration::from_micros(self.params.max_time));
                start
        }

        fn ordered_moves(&mut self, always_first: Option<Mv>) -> MvSet
        {
                let mut mvs = self.pos.mvs();
                self.order_moves(&mut mvs, always_first);
                mvs
        }

        // https://chessprogramming.org/MVV-LVA
        fn order_moves(&self, mvs: &mut MvSet, always_first: Option<Mv>)
        {
                mvs.sort_unstable_by_key(|&mv| {
                        if Some(mv) == always_first
                        {
                                return cmp::Reverse(i32::MAX);
                        }

                        let a = self.pos.board.pieces[mv.from.as_offset()];
                        let v = self.pos.board.pieces[mv.to.as_offset()];

                        cmp::Reverse(match (a, v)
                        {
                                | (Some(a), Some(v)) =>
                                {
                                        10 * v.class as usize as i32 - a.class as usize as i32
                                }
                                | _ => 0,
                        })
                });
        }
}

#[cfg(test)]
mod tests
{
        use super::*;
        use crate::fen::*;
        use crate::types::*;

        #[test]
        fn mvv_lva() -> anyhow::Result<()>
        {
                MvCache::generate();
                let pos = Position::from_fen("8/8/4q3/3P1Q2/8/8/8/K7 w KQkq - 0 1")?;
                let mut search = Search {
                        pos,
                        ..Default::default()
                };
                let mut mvs = search.pos.mvs();
                search.order_moves(&mut mvs, None);
                assert2::assert!(
                        mvs[0] == Mv {
                                from: Tile::D5,
                                to: Tile::E6,
                                kind: Capture
                        }
                );
                assert2::assert!(
                        mvs[1] == Mv {
                                from: Tile::F5,
                                to: Tile::E6,
                                kind: Capture
                        }
                );
                assert2::assert!(mvs.into_iter().skip(2).all(|mv| mv.kind == Quiet));
                Ok(())
        }

        #[test]
        fn mvv_lva_always_first() -> anyhow::Result<()>
        {
                MvCache::generate();
                let pos = Position::from_fen("8/8/4q3/3P1Q2/8/8/8/K7 w KQkq - 0 1")?;
                let mut search = Search {
                        pos,
                        ..Default::default()
                };
                let mut mvs = search.pos.mvs();
                let kq = Mv {
                        from: Tile::A1,
                        to: Tile::A2,
                        kind: Quiet,
                };
                search.order_moves(&mut mvs, Some(kq));
                assert2::assert!(mvs[0] == kq);
                assert2::assert!(
                        mvs[1] == Mv {
                                from: Tile::D5,
                                to: Tile::E6,
                                kind: Capture
                        }
                );
                assert2::assert!(
                        mvs[2] == Mv {
                                from: Tile::F5,
                                to: Tile::E6,
                                kind: Capture
                        }
                );
                assert2::assert!(mvs.into_iter().skip(3).all(|mv| mv.kind == Quiet));
                Ok(())
        }
}
