use std::fmt;
use std::str;

use anyhow::anyhow;

use crate::types::*;

impl From<Side> for usize
{
        fn from(value: Side) -> Self
        {
                value as usize
        }
}

impl From<Class> for usize
{
        fn from(value: Class) -> Self
        {
                value as usize
        }
}

impl From<CanCastle> for usize
{
        fn from(value: CanCastle) -> Self
        {
                match value
                {
                        | BlackQueen => 0,
                        | BlackKing => 1,
                        | WhiteQueen => 2,
                        | WhiteKing => 3,
                }
        }
}

impl TryFrom<char> for Class
{
        type Error = anyhow::Error;

        fn try_from(value: char) -> Result<Self, Self::Error>
        {
                Ok(match value.to_ascii_lowercase()
                {
                        | 'p' => Pawn,
                        | 'r' => Rook,
                        | 'b' => Bishop,
                        | 'n' => Knight,
                        | 'q' => Queen,
                        | 'k' => King,
                        | _ => return Err(anyhow!("Error parsing {} as Class", value)),
                })
        }
}

impl fmt::Display for Class
{
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result
        {
                write!(
                        fmt,
                        "{}",
                        match self
                        {
                                | Pawn => "p",
                                | Knight => "n",
                                | Bishop => "b",
                                | Rook => "r",
                                | Queen => "q",
                                | King => "k",
                        }
                )
        }
}

impl TryFrom<char> for Piece
{
        type Error = anyhow::Error;

        fn try_from(value: char) -> Result<Self, Self::Error>
        {
                Ok(Piece {
                        side: match value.is_lowercase()
                        {
                                | true => Black,
                                | false => White,
                        },
                        class: Class::try_from(value)?,
                })
        }
}

impl TryFrom<Piece> for char
{
        type Error = anyhow::Error;

        fn try_from(value: Piece) -> Result<Self, Self::Error>
        {
                let mut chr = match value.class
                {
                        | Pawn => 'p',
                        | Knight => 'n',
                        | Bishop => 'b',
                        | Rook => 'r',
                        | Queen => 'q',
                        | King => 'k',
                };
                match value.side
                {
                        | Black => chr = chr.to_ascii_lowercase(),
                        | White => chr = chr.to_ascii_uppercase(),
                }
                Ok(chr)
        }
}

impl fmt::Display for Piece
{
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result
        {
                write!(
                        fmt,
                        "{}",
                        match self.side
                        {
                                | Black =>
                                        match self.class
                                        {
                                                | Pawn => "\u{265F}",
                                                | Rook => "\u{265C}",
                                                | Bishop => "\u{265D}",
                                                | Knight => "\u{265E}",
                                                | Queen => "\u{265B}",
                                                | King => "\u{265A}",
                                        },
                                | White =>
                                        match self.class
                                        {
                                                | Pawn => "\u{2659}",
                                                | Rook => "\u{2656}",
                                                | Bishop => "\u{2657}",
                                                | Knight => "\u{2658}",
                                                | Queen => "\u{2655}",
                                                | King => "\u{2654}",
                                        },
                        }
                )
        }
}

impl str::FromStr for Tile
{
        type Err = anyhow::Error;

        fn from_str(str: &str) -> Result<Self, Self::Err>
        {
                let bytes = str.as_bytes();
                let r = bytes[1] - b'0';
                let f = bytes[0] as char;
                Ok(rf(f, r))
        }
}

impl fmt::Display for Tile
{
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result
        {
                let (r, f) = self.rank_file();
                write!(fmt, "{}{}", f, r)
        }
}

impl fmt::Debug for Bitboard
{
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result
        {
                write!(fmt, "\n{}", self)
        }
}

impl fmt::Display for Bitboard
{
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result
        {
                for row in 0 .. 8
                {
                        for col in 0 .. 8
                        {
                                if col > 0
                                {
                                        write!(fmt, " ")?;
                                }
                                write!(fmt, "{}", if (*self & rc(row, col)).nonzero() { '1' } else { '0' })?;
                        }
                        writeln!(fmt)?;
                }
                Ok(())
        }
}

#[cfg(test)]
mod tests
{
        use std::str::FromStr;

        use super::*;

        #[test]
        fn tile_from_str() -> anyhow::Result<()>
        {
                assert2::assert!(Tile::from_str("a1")? == Tile::A1);
                assert2::assert!(Tile::from_str("a8")? == Tile::A8);
                assert2::assert!(Tile::from_str("h1")? == Tile::H1);
                assert2::assert!(Tile::from_str("h8")? == Tile::H8);
                Ok(())
        }
}
