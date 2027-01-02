use std::fmt;

use crate::chess::*;
use crate::types::*;

impl fmt::Display for Position
{
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result
        {
                for i in 0 ..= 8u8
                {
                        for j in 0 ..= 8u8
                        {
                                let mut pstr = String::new();

                                if i != 8 && j != 8
                                {
                                        if (i + j).is_multiple_of(2)
                                        {
                                                pstr.push_str("\x1b[40m");
                                        }
                                        else
                                        {
                                                pstr.push_str("\x1b[105m");
                                        }

                                        match self.board.pieces[rc(i, j).as_offset()]
                                        {
                                                | Some(p) => pstr.push_str(&(p.to_string() + " ")),
                                                | None => pstr.push_str("  "),
                                        }

                                        pstr.push_str("\x1b[0m");
                                }

                                write!(fmt, "{}", pstr)?;

                                if j == 8 && i != 8
                                {
                                        let rank = 8 - i;
                                        write!(fmt, " {}", rank)?;
                                }

                                if i == 8 && j != 8
                                {
                                        let file = (j + b'a') as char;
                                        write!(fmt, " {}", file)?;
                                }
                        }

                        writeln!(fmt)?;
                }

                Ok(())
        }
}
