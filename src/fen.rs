use std::str::FromStr;

use crate::chess::*;
use crate::consts::*;
use crate::types::*;

pub trait FenSerializable
where
        Self: Sized,
{
        fn from_fen(fen: &str) -> anyhow::Result<Self>;

        fn to_fen(&self) -> anyhow::Result<String>;
}

impl FenSerializable for Position
{
        fn from_fen(fen: &str) -> anyhow::Result<Self>
        {
                let parse_error = || anyhow::anyhow!("Error parsing fenstr: {}", fen);

                let mut out = Self::new();

                let mut parts = fen.split_whitespace();

                let mut idx = 0;
                for chr in parts.next().ok_or_else(parse_error)?.chars()
                {
                        if chr == '/'
                        {
                                continue;
                        }
                        if chr.is_alphabetic()
                        {
                                let piece = Piece::try_from(chr)?;
                                out.board.put(piece, Tile::idx(idx));
                                idx += 1;
                                continue;
                        }
                        if chr.is_alphanumeric()
                        {
                                let didx = chr
                                        .to_digit(10)
                                        .ok_or(anyhow::anyhow!("Error parsing: {} as digit", chr))?;
                                idx += didx as u8;
                        }
                }

                for chr in parts.next().ok_or_else(parse_error)?.chars()
                {
                        out.side = match chr
                        {
                                | 'w' => White,
                                | 'b' => Black,
                                | _ => continue,
                        };
                }

                for chr in parts.next().ok_or_else(parse_error)?.chars()
                {
                        out.castle |= match chr
                        {
                                | 'q' => enumflags2::BitFlags::from_flag(BlackQueen),
                                | 'k' => enumflags2::BitFlags::from_flag(BlackKing),
                                | 'Q' => enumflags2::BitFlags::from_flag(WhiteQueen),
                                | 'K' => enumflags2::BitFlags::from_flag(WhiteKing),
                                | _ => continue,
                        }
                }

                match parts.next().ok_or_else(parse_error)?
                {
                        | "-" =>
                        {}
                        | "" =>
                        {}
                        | en_passant =>
                        {
                                out.ep = Some(Tile::from_str(en_passant)?);
                        }
                }

                if let Some(part) = parts.next()
                {
                        out.half_cloc = part.parse().unwrap_or(out.half_cloc);
                }

                if let Some(part) = parts.next()
                {
                        out.full_cloc = part.parse().unwrap_or(out.full_cloc);
                }

                out.hash = out.scratch_hash();

                Ok(out)
        }

        fn to_fen(&self) -> anyhow::Result<String>
        {
                let mut out = String::with_capacity(BOARD_SIZE * 2);

                for i in 0 .. 8
                {
                        let mut e = 0;
                        for j in 0 .. 8
                        {
                                match self.board.get(rc(i, j))
                                {
                                        | Some(piece) =>
                                        {
                                                if e != 0
                                                {
                                                        out.push_str(&e.to_string());
                                                        e = 0;
                                                }
                                                out.push(piece.try_into()?);
                                        }
                                        | None =>
                                        {
                                                e += 1;
                                                continue;
                                        }
                                }
                        }
                        if e != 0
                        {
                                out.push_str(&e.to_string());
                        }
                        if i < 7
                        {
                                out.push('/');
                        }
                }
                out.push(' ');

                match self.side
                {
                        | Black => out.push('b'),
                        | White => out.push('w'),
                }
                out.push(' ');

                let castle = self.castle.into_iter().collect::<Vec<_>>();
                for c in castle.iter().rev()
                {
                        #[rustfmt::skip]
                        match c
                        {
                                | BlackQueen => out.push('q'),
                                | BlackKing  => out.push('k'),
                                | WhiteQueen => out.push('Q'),
                                | WhiteKing  => out.push('K'),
                        }
                }
                if self.castle.is_empty()
                {
                        out.push('-');
                }
                out.push(' ');

                if let Some(ep) = self.ep
                {
                        out.push_str(&ep.to_string());
                }
                else
                {
                        out.push('-');
                }
                out.push(' ');

                out.push_str(&self.half_cloc.to_string());
                out.push(' ');

                out.push_str(&self.full_cloc.to_string());
                out.push(' ');

                out = out.trim().to_string();

                Ok(out)
        }
}

#[cfg(test)]
mod tests
{
        use super::*;

        const FEN_TEST_1: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        const FEN_TEST_2: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
        const FEN_TEST_3: &str = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
        const FEN_TEST_4: &str = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
        const FEN_TEST_5: &str = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";

        #[test]
        fn fen_parse_1() -> anyhow::Result<()>
        {
                assert2::assert!(Position::from_fen(FEN_TEST_1)?.to_fen()? == FEN_TEST_1);
                Ok(())
        }

        #[test]
        fn fen_parse_2() -> anyhow::Result<()>
        {
                assert2::assert!(Position::from_fen(FEN_TEST_2)?.to_fen()? == FEN_TEST_2);
                Ok(())
        }

        #[test]
        fn fen_parse_3() -> anyhow::Result<()>
        {
                assert2::assert!(Position::from_fen(FEN_TEST_3)?.to_fen()? == FEN_TEST_3);
                Ok(())
        }

        #[test]
        fn fen_parse_4() -> anyhow::Result<()>
        {
                assert2::assert!(Position::from_fen(FEN_TEST_4)?.to_fen()? == FEN_TEST_4);
                Ok(())
        }

        #[test]
        fn fen_parse_5() -> anyhow::Result<()>
        {
                assert2::assert!(Position::from_fen(FEN_TEST_5)?.to_fen()? == FEN_TEST_5);
                Ok(())
        }
}
