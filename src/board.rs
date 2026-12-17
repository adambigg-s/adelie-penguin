use crate::consts::*;
use crate::enummap::*;
use crate::moves::*;
use crate::stack::*;
use crate::types::*;

#[derive(Debug, Default, Clone, Copy)]
pub struct Board {
        pub pieces: EnumMap<UNIQUE_CLASSES, Bitboard, Class>,
        pub occupied: EnumMap<UNIQUE_SIDES, Bitboard, Side>,

        pub ep: Option<Tile>,
        pub castle: enumflags2::BitFlags<CanCastle>,
        pub side: Side,

        pub undo: Stack<MAX_UNDOS, Mv>,
        pub capture: EnumMap<UNIQUE_SIDES, Stack<SIDE_PIECE_COUNT, Class>, Side>,
}

impl Board {
        pub fn toggle(&mut self, piece: Piece, tile: Tile) {
                self.pieces[piece.class] ^= tile;
                self.occupied[piece.side] ^= tile;
        }

        pub fn put(&mut self, piece: Piece, tile: Tile) {
                self.pieces[piece.class] |= tile;
                self.occupied[piece.side] |= tile;
        }

        pub fn remove(&mut self, piece: Piece, tile: Tile) {
                self.pieces[piece.class] &= !tile;
                self.occupied[piece.side] &= !tile;
        }

        pub fn get(&self, tile: Tile) -> Option<Piece> {
                if self.occupancy() & tile == 0 {
                        return None;
                }

                let mut piece = Piece::default();
                for side in SIDES {
                        if self.occupied[side] & tile > 0 {
                                piece.side = side;
                        }
                }
                for class in CLASSES {
                        if self.pieces[class] & tile > 0 {
                                piece.class = class;
                        }
                }

                Some(piece)
        }

        pub fn occupancy(&self) -> Bitboard {
                self.occupied[Black] | self.occupied[White]
        }

        pub fn bb(&self, side: Side, class: Class) -> Bitboard {
                self.occupied[side] & self.pieces[class]
        }

        pub fn king_sq(&self, side: Side) -> Tile {
                debug_assert!(self.pieces[King] & self.occupied[side] > 0);
                (self.pieces[King] & self.occupied[side]).pop_end()
        }
}

#[cfg(test)]
mod tests {
        use super::*;

        #[test]
        fn board_toggle_set_remove() {
                let mut board = Board::default();

                board.toggle(Piece::default(), Tile::A1);
                assert2::assert!(board.get(Tile::A1) == Some(Piece::default()));

                board.toggle(Piece::default(), Tile::A1);
                assert2::assert!(board.get(Tile::A1) == None);

                board.put(Piece::default(), Tile::A1);
                assert2::assert!(board.get(Tile::A1) == Some(Piece::default()));

                board.remove(Piece::default(), Tile::A1);
                assert2::assert!(board.get(Tile::A1) == None);
        }
}
