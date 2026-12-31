use crate::attacks::*;
use crate::board::*;
use crate::consts::*;
use crate::enummap::*;
use crate::fen::*;
use crate::hash::*;
use crate::moves::*;
use crate::ringbuf::*;
use crate::stack::*;
use crate::types::*;

#[repr(align(32))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UndoState
{
        hfmv: usize,
        flmv: usize,
        ep: Option<Tile>,
        castle: enumflags2::BitFlags<CanCastle>,
        side: Side,
        mv: Mv,
        hash: u64,
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Position
{
        pub captures: EnumMap<UNIQUE_SIDES, Stack<SIDE_PIECE_COUNT, Piece>, Side>,
        pub undo: RingBuf<MAX_UNDOS, UndoState>,

        pub board: Board,
        pub ep: Option<Tile>,
        pub castle: enumflags2::BitFlags<CanCastle>,
        pub side: Side,

        pub half_cloc: usize,
        pub full_cloc: usize,

        pub hash: u64,
}

impl Position
{
        pub fn new() -> Self
        {
                Self::default()
        }

        pub fn start_pos() -> Self
        {
                Self::from_fen(DEFAULT_FEN).unwrap()
        }

        pub fn scratch_hash(&self) -> u64
        {
                let mut out = 0;

                for t in self.board.occupancy()
                {
                        if let Some(p) = self.board.get(t)
                        {
                                out ^= stm_zobrist().pieces[p.side][p.class][t.as_offset()];
                        }
                }

                if let Some(ep) = self.ep
                {
                        out ^= stm_zobrist().ep[ep.as_offset()];
                }

                out ^= stm_zobrist().side[self.side];

                for flag in self.castle
                {
                        out ^= stm_zobrist().castle[flag];
                }

                out
        }

        pub fn mvs(&mut self) -> MvSet
        {
                let mut mvs = MvSet::default();
                let mut mvgen = self.mvgen();
                mvgen.generate::<true>(&mut mvs);
                mvs
        }

        pub fn mvs_loud(&mut self) -> MvSet
        {
                let mut mvs = MvSet::default();
                let mut mvgen = self.mvgen();
                mvgen.generate::<false>(&mut mvs);

                debug_assert!(
                        mvs.iter().all(|mv| { matches!(mv.kind, Capture | EnPassant | CapturePromotion(_)) }),
                        "Quiet move found in loud mvset: {:?}",
                        mvs,
                );

                mvs
        }

        pub fn mvs_at(&mut self, tile: Tile) -> MvSet
        {
                let mvs = self.mvs();
                let mut out = MvSet::default();
                for &mv in &mvs
                {
                        if mv.from == tile
                        {
                                out.push(mv);
                        }
                }
                out
        }

        #[inline]
        pub fn make_mv(&mut self, mv: Mv)
        {
                self.push_undo(mv);

                self.update_flmv();
                self.update_side();
                self.update_en_passant(mv);
                self.update_castle_rights(mv);
                self.update_hfmv(mv);

                match mv.kind
                {
                        | Quiet => self.quiet_mv(mv),
                        | Capture => self.capture_mv(mv),
                        | EnPassant => self.en_passant_mv(mv),
                        | Castle => self.castle_mv(mv),
                        | QuietPromotion(class) => self.quiet_promo(mv, class),
                        | CapturePromotion(class) => self.capture_promo(mv, class),
                }
        }

        #[inline]
        pub fn un_mv(&mut self, mv: Mv)
        {
                let us = self.pop_undo(mv);

                match us.mv.kind
                {
                        | Quiet => self.undo_quiet_mv(mv),
                        | Capture => self.undo_capture_mv(mv),
                        | EnPassant => self.undo_en_passant_mv(mv),
                        | Castle => self.undo_caslte_mv(mv),
                        | QuietPromotion(class) => self.undo_quiet_promo(mv, class),
                        | CapturePromotion(class) => self.undo_capture_promo(mv, class),
                }
        }

        #[inline]
        fn push_undo(&mut self, mv: Mv)
        {
                self.undo.push(UndoState {
                        hfmv: self.half_cloc,
                        flmv: self.full_cloc,
                        ep: self.ep,
                        castle: self.castle,
                        side: self.side,
                        mv,
                        hash: self.hash,
                });
        }

        #[inline]
        fn pop_undo(&mut self, mv: Mv) -> UndoState
        {
                let us = self.undo.pop();
                debug_assert!(mv == us.mv);

                self.side = us.side;
                self.half_cloc = us.hfmv;
                self.full_cloc = us.flmv;
                self.half_cloc = us.hfmv;
                self.ep = us.ep;
                self.castle = us.castle;
                self.hash = us.hash;

                us
        }

        #[inline]
        pub fn in_check(&self) -> bool
        {
                let mvgen = self.mvgen();
                mvgen.in_check(self.side)
        }

        #[inline]
        pub fn is_draw(&self) -> bool
        {
                let on_stall = self.half_cloc >= 100;
                let on_rep =
                        self.undo.ring_iter().rev().take(self.half_cloc).any(|pos| pos.hash == self.hash);
                on_stall || on_rep
        }

        #[inline]
        fn quiet_mv(&mut self, mv: Mv)
        {
                let Some(piece) = self.board.get(mv.from)
                else
                {
                        log::error!("Move can't be completed, no piece here");
                        unreachable!();
                };
                self.board.remove(piece, mv.from);
                self.board.put(piece, mv.to);

                self.hash ^= stm_zobrist().pieces[!self.side][piece.class][mv.from.as_offset()];
                self.hash ^= stm_zobrist().pieces[!self.side][piece.class][mv.to.as_offset()];
        }

        #[inline]
        fn capture_mv(&mut self, mv: Mv)
        {
                let (Some(from), Some(to)) = (self.board.get(mv.from), self.board.get(mv.to))
                else
                {
                        log::error!("Move can't be completed, capture piece missing");
                        unreachable!();
                };
                self.board.remove(from, mv.from);
                self.board.remove(to, mv.to);
                self.board.put(from, mv.to);
                self.captures[to.side].push(to);

                self.hash ^= stm_zobrist().pieces[!self.side][from.class][mv.from.as_offset()];
                self.hash ^= stm_zobrist().pieces[!self.side][from.class][mv.to.as_offset()];
                self.hash ^= stm_zobrist().pieces[self.side][to.class][mv.to.as_offset()];
        }

        #[inline]
        fn en_passant_mv(&mut self, mv: Mv)
        {
                let Some(pawn) = self.board.get(mv.from)
                else
                {
                        log::error!("Move can't be completed, no piece here");
                        unreachable!();
                };
                let ep_pos = match self.side
                {
                        | Black => mv.to.shift(Dir::S),
                        | White => mv.to.shift(Dir::N),
                };
                let Some(ep_victim) = self.board.get(ep_pos)
                else
                {
                        log::error!("Move can't be completed, en passant victim missing");
                        unreachable!();
                };

                self.board.remove(ep_victim, ep_pos);
                self.board.remove(pawn, mv.from);
                self.board.put(pawn, mv.to);
                self.captures[ep_victim.side].push(ep_victim);

                self.hash ^= stm_zobrist().pieces[!self.side][pawn.class][mv.from.as_offset()];
                self.hash ^= stm_zobrist().pieces[!self.side][pawn.class][mv.to.as_offset()];
                self.hash ^= stm_zobrist().pieces[self.side][ep_victim.class][ep_pos.as_offset()];
        }

        #[inline]
        fn castle_mv(&mut self, mv: Mv)
        {
                let Some(king) = self.board.get(mv.from)
                else
                {
                        log::error!("Move can't be completed, no piece here");
                        unreachable!();
                };
                let (rook_from, rook_to) = match mv.to.col()
                {
                        | 6 => (mv.to.shift(Dir::E), mv.to.shift(Dir::W)),
                        | 2 => (mv.to.shift(Dir::W).shift(Dir::W), mv.to.shift(Dir::E)),
                        | _ =>
                        {
                                log::error!("This castling location is invalid");
                                unreachable!();
                        }
                };
                let Some(rook) = self.board.get(rook_from)
                else
                {
                        log::error!("Move can't be completed, castling rook missing");
                        unreachable!();
                };

                self.board.remove(king, mv.from);
                self.board.remove(rook, rook_from);
                self.board.put(king, mv.to);
                self.board.put(rook, rook_to);

                self.hash ^= stm_zobrist().pieces[!self.side][king.class][mv.from.as_offset()];
                self.hash ^= stm_zobrist().pieces[!self.side][king.class][mv.to.as_offset()];
                self.hash ^= stm_zobrist().pieces[!self.side][rook.class][rook_from.as_offset()];
                self.hash ^= stm_zobrist().pieces[!self.side][rook.class][rook_to.as_offset()];
        }

        #[inline]
        fn quiet_promo(&mut self, mv: Mv, class: Class)
        {
                let Some(pawn) = self.board.get(mv.from)
                else
                {
                        log::error!("Move can't be completed, no piece here");
                        unreachable!();
                };
                self.board.remove(pawn, mv.from);
                self.board.put(Piece::new(pawn.side, class), mv.to);

                self.hash ^= stm_zobrist().pieces[!self.side][pawn.class][mv.from.as_offset()];
                self.hash ^= stm_zobrist().pieces[!self.side][class][mv.to.as_offset()];
        }

        #[inline]
        fn capture_promo(&mut self, mv: Mv, class: Class)
        {
                let (Some(pawn), Some(victim)) = (self.board.get(mv.from), self.board.get(mv.to))
                else
                {
                        log::error!("Move can't be completed, capture piece missing");
                        unreachable!();
                };
                self.board.remove(pawn, mv.from);
                self.board.remove(victim, mv.to);
                self.board.put(Piece::new(pawn.side, class), mv.to);
                self.captures[victim.side].push(victim);

                self.hash ^= stm_zobrist().pieces[!self.side][pawn.class][mv.from.as_offset()];
                self.hash ^= stm_zobrist().pieces[!self.side][class][mv.to.as_offset()];
                self.hash ^= stm_zobrist().pieces[self.side][victim.class][mv.to.as_offset()];
        }

        #[inline]
        fn undo_quiet_mv(&mut self, mv: Mv)
        {
                let Some(piece) = self.board.get(mv.to)
                else
                {
                        log::error!("Undo can't be completed, no piece here");
                        unreachable!();
                };
                self.board.remove(piece, mv.to);
                self.board.put(piece, mv.from);
        }

        #[inline]
        fn undo_capture_mv(&mut self, mv: Mv)
        {
                let Some(piece) = self.board.get(mv.to)
                else
                {
                        log::error!("Undo can't be completed, capture piece missing");
                        unreachable!();
                };
                let victim = self.captures[!self.side].pop();
                self.board.remove(piece, mv.to);
                self.board.put(piece, mv.from);
                self.board.put(victim, mv.to);
        }

        #[inline]
        fn undo_en_passant_mv(&mut self, mv: Mv)
        {
                let Some(pawn) = self.board.get(mv.to)
                else
                {
                        log::error!("Undo can't be completed, no piece here");
                        unreachable!();
                };
                let ep_pos = match self.side
                {
                        | Black => mv.to.shift(Dir::N),
                        | White => mv.to.shift(Dir::S),
                };
                let ep_victim = self.captures[!self.side].pop();

                self.board.remove(pawn, mv.to);
                self.board.put(pawn, mv.from);
                self.board.put(ep_victim, ep_pos);
        }

        #[inline]
        fn undo_caslte_mv(&mut self, mv: Mv)
        {
                let Some(king) = self.board.get(mv.to)
                else
                {
                        log::error!("Undo can't be completed, no piece here");
                        unreachable!();
                };
                let (rook_from, rook_to) = match mv.to.col()
                {
                        | 6 => (mv.to.shift(Dir::E), mv.to.shift(Dir::W)),
                        | 2 => (mv.to.shift(Dir::W).shift(Dir::W), mv.to.shift(Dir::E)),
                        | _ =>
                        {
                                log::error!("This castling location is invalid");
                                unreachable!();
                        }
                };
                let Some(rook) = self.board.get(rook_to)
                else
                {
                        log::error!("Undo can't be completed, castling rook missing");
                        unreachable!();
                };

                self.board.remove(king, mv.to);
                self.board.remove(rook, rook_to);
                self.board.put(king, mv.from);
                self.board.put(rook, rook_from);
        }

        #[inline]
        fn undo_quiet_promo(&mut self, mv: Mv, _: Class)
        {
                let Some(promo) = self.board.get(mv.to)
                else
                {
                        log::error!("Undo can't be completed, no piece here");
                        unreachable!();
                };
                self.board.remove(promo, mv.to);
                self.board.put(Piece::new(promo.side, Pawn), mv.from);
        }

        #[inline]
        fn undo_capture_promo(&mut self, mv: Mv, _: Class)
        {
                let Some(promo) = self.board.get(mv.to)
                else
                {
                        log::error!("Undo can't be completed, no piece here");
                        unreachable!();
                };
                let victim = self.captures[!self.side].pop();
                self.board.remove(promo, mv.to);
                self.board.put(Piece::new(promo.side, Pawn), mv.from);
                self.board.put(victim, mv.to);
        }

        #[inline]
        fn update_side(&mut self)
        {
                self.hash ^= stm_zobrist().side[self.side];

                self.side = !self.side;

                self.hash ^= stm_zobrist().side[self.side];
        }

        #[inline]
        fn update_en_passant(&mut self, mv: Mv)
        {
                if let Some(ep) = self.ep
                {
                        self.hash ^= stm_zobrist().ep[ep.as_offset()];
                }

                self.ep = None;
                if self.board.get(mv.from).is_some_and(|piece| piece.class == Pawn)
                {
                        let fr = mv.from.row();
                        let tr = mv.to.row();
                        if fr.abs_diff(tr) == 2
                        {
                                self.ep = Some(rc((fr + tr) / 2, mv.from.col()));
                        }
                }

                if let Some(ep) = self.ep
                {
                        self.hash ^= stm_zobrist().ep[ep.as_offset()];
                }
        }

        #[inline]
        fn update_castle_rights(&mut self, mv: Mv)
        {
                for flag in self.castle
                {
                        self.hash ^= stm_zobrist().castle[flag];
                }

                for tile in [mv.from, mv.to]
                {
                        match tile
                        {
                                | Tile::A1 => self.castle.remove(WhiteQueen),
                                | Tile::H1 => self.castle.remove(WhiteKing),
                                | Tile::A8 => self.castle.remove(BlackQueen),
                                | Tile::H8 => self.castle.remove(BlackKing),
                                | Tile::E1 => self.castle.remove(WhiteKing | WhiteQueen),
                                | Tile::E8 => self.castle.remove(BlackKing | BlackQueen),
                                | _ =>
                                {}
                        }
                }

                for flag in self.castle
                {
                        self.hash ^= stm_zobrist().castle[flag];
                }
        }

        #[inline]
        fn update_hfmv(&mut self, mv: Mv)
        {
                let Some(piece) = self.board.get(mv.from)
                else
                {
                        log::error!("Move can't be completed, no piece here");
                        unreachable!();
                };
                if piece.class == Pawn
                {
                        self.half_cloc = 0;
                }
        }

        #[inline]
        fn update_flmv(&mut self)
        {
                if self.side == Black
                {
                        self.full_cloc += 1;
                }
        }

        #[inline]
        pub fn mvgen<'r>(&'r self) -> MvGen<'r>
        {
                MvGen {
                        cache: stm_mvcache(),
                        board: &self.board,
                        side: self.side,
                        castle: self.castle,
                        ep: self.ep,
                        masks: Default::default(),
                }
        }
}

#[cfg(test)]
mod tests
{
        use super::*;

        #[test]
        fn mv()
        {
                let mut chess = Position::start_pos();
                chess.make_mv(Mv {
                        from: Tile::A2,
                        to: Tile::A3,
                        kind: Quiet,
                });
                assert2::assert!(chess.board.get(Tile::A2) == None);
                assert2::assert!(chess.board.get(Tile::A3) == Some(Piece::new(White, Pawn)));
        }

        #[test]
        fn unmv_quiet()
        {
                let mut chess = Position::start_pos();
                let control = chess;
                let mv = Mv {
                        from: Tile::A2,
                        to: Tile::A3,
                        kind: Quiet,
                };
                chess.make_mv(mv);
                chess.un_mv(mv);
                assert2::assert!(chess == control);
        }

        #[test]
        fn unmv_capture()
        {
                let mut chess = Position::start_pos();
                let control = chess;
                let mv = Mv {
                        from: Tile::A2,
                        to: Tile::B7,
                        kind: Capture,
                };
                chess.make_mv(mv);
                chess.un_mv(mv);
                assert2::assert!(chess == control);
        }

        #[test]
        fn update_side_hash()
        {
                Zobrist::generate();
                let mut chess = Position::start_pos();
                let control = chess;
                chess.update_side();
                chess.update_side();
                assert2::assert!(chess == control);
        }
}
