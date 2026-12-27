use crate::consts::*;
use crate::enummap::*;
use crate::types::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Board
{
        pub class: EnumMap<UNIQUE_CLASSES, Bitboard, Class>,
        pub side: EnumMap<UNIQUE_SIDES, Bitboard, Side>,
        pub pieces: [Option<Piece>; BOARD_SIZE],
}

impl Default for Board
{
        fn default() -> Self
        {
                Self {
                        class: Default::default(),
                        side: Default::default(),
                        pieces: [None; BOARD_SIZE],
                }
        }
}

impl Board
{
        #[inline]
        pub fn toggle(&mut self, piece: Piece, tile: Tile)
        {
                self.class[piece.class] ^= tile;
                self.side[piece.side] ^= tile;
                match self.pieces[tile.as_offset()]
                {
                        | Some(_) => self.pieces[tile.as_offset()] = None,
                        | None => self.pieces[tile.as_offset()] = Some(piece),
                }
        }

        #[inline]
        pub fn put(&mut self, piece: Piece, tile: Tile)
        {
                self.class[piece.class] |= tile;
                self.side[piece.side] |= tile;
                self.pieces[tile.as_offset()] = Some(piece);
        }

        #[inline]
        pub fn remove(&mut self, piece: Piece, tile: Tile)
        {
                self.class[piece.class] &= !tile;
                self.side[piece.side] &= !tile;
                self.pieces[tile.as_offset()] = None;
        }

        #[inline]
        pub fn get(&self, tile: Tile) -> Option<Piece>
        {
                self.pieces[tile.as_offset()]
        }

        #[inline]
        pub fn reconstruct(&self, tile: Tile) -> Option<Piece>
        {
                if self.occupancy() & tile == 0
                {
                        return None;
                }

                let mut piece = Piece::default();
                for side in SIDES
                {
                        if self.side[side] & tile > 0
                        {
                                piece.side = side;
                        }
                }
                for class in CLASSES
                {
                        if self.class[class] & tile > 0
                        {
                                piece.class = class;
                        }
                }

                Some(piece)
        }

        #[inline]
        pub fn occupancy(&self) -> Bitboard
        {
                self.side[Black] | self.side[White]
        }

        #[inline]
        pub fn bb(&self, side: Side, class: Class) -> Bitboard
        {
                self.side[side] & self.class[class]
        }

        #[inline]
        pub fn king_sq(&self, side: Side) -> Tile
        {
                debug_assert!(self.class[King] & self.side[side] > 0);
                (self.class[King] & self.side[side]).pop_end()
        }
}

#[cfg(test)]
mod tests
{
        use super::*;

        #[test]
        fn board_toggle_set_remove()
        {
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
