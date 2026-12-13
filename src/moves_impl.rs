use std::fmt;

use crate::moves::*;

impl fmt::Display for Mv {
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
                write!(fmt, "{}{}", self.to, self.from)
        }
}

impl fmt::Display for MvSet {
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
                for mv in &**self {
                        writeln!(fmt, "{}", mv)?;
                }
                Ok(())
        }
}
