use std::mem;

use crate::chess::*;
use crate::moves::*;
use crate::search::SearchTransponder;
use crate::types::Side;
use crate::types::Tile;

#[derive(Debug, Default)]
pub struct Engine {
        pub precomp: MvCache,
        pub pos: Position,
        pub transponder: Option<SearchTransponder>,
        /* pub tt: TTable, */
}

impl Engine {
        pub fn new() -> Self {
                Self::default()
        }

        pub fn start_pos() -> Self {
                Self { pos: Position::start_pos(), ..Default::default() }
        }

        pub fn from_pos(pos: Position) -> Self {
                Self { pos, ..Default::default() }
        }

        pub fn mvs(&mut self) -> MvSet {
                let mut mvs = MvSet::default();
                self.mvgen().generate(&mut mvs);
                self.filter_legal(mvs)
        }

        pub fn mvs_at(&mut self, tile: Tile) -> MvSet {
                let mvs = self.mvs();
                let mut out = MvSet::default();
                for &mv in &*mvs {
                        if mv.from == tile {
                                out.push(mv);
                        }
                }
                out
        }

        pub fn attach_transponder(&mut self, ts: SearchTransponder) {
                self.transponder = Some(ts);
        }

        pub fn clear_transponder(&mut self) -> anyhow::Result<()> {
                if let Some(mut ts) = mem::take(&mut self.transponder) {
                        ts.shutdown()?;
                }
                self.transponder = None;
                Ok(())
        }

        fn filter_legal(&mut self, mvs: MvSet) -> MvSet {
                let mut out = MvSet::default();
                for &mv in &*mvs {
                        self.pos.make_mv(mv);
                        if !self.in_check(!self.pos.side) {
                                out.push(mv);
                        }
                        self.pos.un_mv(mv);
                }
                out
        }

        fn in_check(&self, side: Side) -> bool {
                let king_sq = self.pos.board.king_sq(side);
                self.mvgen().is_attacked(!side, king_sq)
        }

        fn mvgen<'r>(&'r self) -> MvGen<'r> {
                MvGen {
                        cache: &self.precomp,
                        board: &self.pos.board,
                        side: self.pos.side,
                        castle: self.pos.castle,
                        ep: self.pos.ep,
                }
        }
}
