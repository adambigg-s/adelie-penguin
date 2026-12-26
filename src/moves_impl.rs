use std::fmt;
use std::ops;
use std::slice;
use std::str;
use std::str::FromStr;

use crate::chess::*;
use crate::consts::*;
use crate::moves::*;
use crate::stack::*;
use crate::types::*;

impl fmt::Display for MvSet
{
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result
        {
                for mv in self
                {
                        writeln!(fmt, "{}", mv)?;
                }
                Ok(())
        }
}

impl fmt::Debug for MvSet
{
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result
        {
                writeln!(fmt, "Stack <len: {}, cap: {}>", self.inner.len(), self.inner.cap())?;
                write!(fmt, "[")?;
                for ele in self
                {
                        write!(fmt, "{:?},", ele)?;
                }
                write!(fmt, "]")?;
                Ok(())
        }
}

impl ops::Deref for MvSet
{
        type Target = Stack<MAX_MOVES, Mv>;

        fn deref(&self) -> &Self::Target
        {
                &self.inner
        }
}

impl ops::DerefMut for MvSet
{
        fn deref_mut(&mut self) -> &mut Self::Target
        {
                &mut self.inner
        }
}

impl<'r> IntoIterator for &'r MvSet
{
        type Item = &'r Mv;

        type IntoIter = slice::Iter<'r, Mv>;

        fn into_iter(self) -> Self::IntoIter
        {
                self.inner.iter()
        }
}

impl From<CheckMask> for usize
{
        fn from(value: CheckMask) -> Self
        {
                value as usize
        }
}

impl fmt::Display for Mv
{
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result
        {
                write!(fmt, "{}{}", self.from, self.to)?;
                match self.kind
                {
                        | QuietPromotion(class) => write!(fmt, "{}", class)?,
                        | CapturePromotion(class) => write!(fmt, "{}", class)?,
                        | _ =>
                        {}
                }
                Ok(())
        }
}

impl FromStr for Mv
{
        type Err = anyhow::Error;

        fn from_str(str: &str) -> Result<Self, Self::Err>
        {
                let (from, to) = str.split_at(2);
                let from = Tile::from_str(from)?;
                let to = Tile::from_str(to)?;

                Ok(Mv {
                        from,
                        to,
                        kind: Quiet,
                })
        }
}

pub struct PrettyFloat
{
        pub inner: f64,
}

impl fmt::Display for PrettyFloat
{
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result
        {
                let formatted = format!("{:.2}", self.inner);
                let Some((i, f)) = formatted.split_once('.')
                else
                {
                        return write!(fmt, "{}", self.inner);
                };

                let mut pretty = String::new();
                let len = i.len();
                for (i, ch) in i.chars().enumerate()
                {
                        if i > 0 && (len - i).is_multiple_of(3)
                        {
                                pretty.push(',');
                        }
                        pretty.push(ch);
                }

                write!(fmt, "{}.{}", pretty, f)?;

                Ok(())
        }
}

impl Mv
{
        pub fn infer_kind(chess: &Position, str: &str) -> anyhow::Result<Self>
        {
                let mut base = Self::from_str(str)?;

                let f = chess.board.get(base.from);
                let t = chess.board.get(base.to);

                if f.is_some() && t.is_some()
                {
                        base.kind = Capture;
                }

                if let Some(ep) = chess.ep
                        && ep == base.to
                        && f.is_some_and(|piece| piece.class == Pawn)
                {
                        base.kind = EnPassant;
                }

                if let Some(king) = f
                        && king.class == King
                        && base.to.col().abs_diff(base.from.col()) == 2
                {
                        base.kind = Castle;
                }

                if str.len() > 4
                {
                        let promo = str
                                .as_bytes()
                                .get(4)
                                .copied()
                                .ok_or(anyhow::anyhow!("Promotion tag is missing"))?;
                        let class = Class::try_from(promo as char)?;
                        match base.kind
                        {
                                | Capture => base.kind = CapturePromotion(class),
                                | _ => base.kind = QuietPromotion(class),
                        }
                }

                Ok(base)
        }
}

#[cfg(test)]
mod tests
{
        use super::*;
        use crate::fen::FenSerializable;

        #[test]
        fn mv_display()
        {
                assert2::assert!(
                        Mv {
                                from: Tile::A1,
                                to: Tile::H8,
                                kind: Quiet
                        }
                        .to_string()
                                == "a1h8"
                );
                assert2::assert!(
                        Mv {
                                from: Tile::A1,
                                to: Tile::H8,
                                kind: Capture
                        }
                        .to_string()
                                == "a1h8"
                );
                assert2::assert!(
                        Mv {
                                from: Tile::A1,
                                to: Tile::H8,
                                kind: EnPassant
                        }
                        .to_string()
                                == "a1h8"
                );
                assert2::assert!(
                        Mv {
                                from: Tile::A1,
                                to: Tile::H8,
                                kind: Castle
                        }
                        .to_string()
                                == "a1h8"
                );
                assert2::assert!(
                        Mv {
                                from: Tile::A1,
                                to: Tile::H8,
                                kind: QuietPromotion(Queen)
                        }
                        .to_string()
                                == "a1h8q"
                );
                assert2::assert!(
                        Mv {
                                from: Tile::A1,
                                to: Tile::H8,
                                kind: CapturePromotion(Queen)
                        }
                        .to_string()
                                == "a1h8q"
                );
        }

        #[test]
        fn infer_quiet() -> anyhow::Result<()>
        {
                let mut chess = Position::start_pos();
                chess.board.remove(Piece::new(Black, Rook), Tile::H8);
                let str = "a1h8";
                assert2::assert!(
                        Mv::infer_kind(&chess, str)?
                                == Mv {
                                        from: Tile::A1,
                                        to: Tile::H8,
                                        kind: Quiet
                                }
                );
                Ok(())
        }

        #[test]
        fn infer_capture() -> anyhow::Result<()>
        {
                let chess = Position::start_pos();
                let str = "a1h8";
                assert2::assert!(
                        Mv::infer_kind(&chess, str)?
                                == Mv {
                                        from: Tile::A1,
                                        to: Tile::H8,
                                        kind: Capture
                                }
                );
                Ok(())
        }

        #[test]
        fn infer_en_passant() -> anyhow::Result<()>
        {
                let chess =
                        Position::from_fen("rnbqkbnr/1pppp1pp/p7/4Pp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3")?;
                let str = "e5f6";
                assert2::assert!(
                        Mv::infer_kind(&chess, str)?
                                == Mv {
                                        from: Tile::E5,
                                        to: Tile::F6,
                                        kind: EnPassant
                                }
                );
                Ok(())
        }

        #[test]
        fn infer_castle() -> anyhow::Result<()>
        {
                let chess = Position::start_pos();
                let str = "e1g1";
                assert2::assert!(
                        Mv::infer_kind(&chess, str)?
                                == Mv {
                                        from: Tile::E1,
                                        to: Tile::G1,
                                        kind: Castle
                                }
                );
                Ok(())
        }

        #[test]
        fn infer_capture_promo() -> anyhow::Result<()>
        {
                let chess = Position::start_pos();
                let str = "a1h8q";
                assert2::assert!(
                        Mv::infer_kind(&chess, str)?
                                == Mv {
                                        from: Tile::A1,
                                        to: Tile::H8,
                                        kind: CapturePromotion(Queen)
                                }
                );
                Ok(())
        }

        #[test]
        fn infer_quiet_promo() -> anyhow::Result<()>
        {
                let mut chess = Position::start_pos();
                chess.board.remove(Piece::new(Black, Rook), Tile::H8);
                let str = "a1h8q";
                assert2::assert!(
                        Mv::infer_kind(&chess, str)?
                                == Mv {
                                        from: Tile::A1,
                                        to: Tile::H8,
                                        kind: QuietPromotion(Queen)
                                }
                );
                Ok(())
        }

        #[test]
        fn pretty_print_pos()
        {
                let num = PrettyFloat {
                        inner: 1000f64,
                };
                assert2::assert!(num.to_string() == "1,000.00");
        }

        #[test]
        fn pretty_print_neg()
        {
                let num = PrettyFloat {
                        inner: -1000f64,
                };
                assert2::assert!(num.to_string() == "-1,000.00");
        }
}
