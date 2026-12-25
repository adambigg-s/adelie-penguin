use std::fmt;

use crate::chess::*;
use crate::types::*;

impl fmt::Display for Position
{
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result
        {
                for i in 0 .. 8
                {
                        for j in 0 .. 8
                        {
                                write!(
                                        fmt,
                                        "{}",
                                        match self.board.pieces[rc(i, j).as_offset()]
                                        {
                                                | Some(piece) => format!("{} ", piece),
                                                | None => "  ".to_string(),
                                        }
                                )?;
                        }
                        writeln!(fmt)?;
                }
                Ok(())
        }
}
