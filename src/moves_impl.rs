use std::fmt;
use std::ops;
use std::str;
use std::str::FromStr;

use crate::board::*;
use crate::consts::*;
use crate::moves::*;
use crate::stack::*;
use crate::types::*;

impl fmt::Display for MvSet {
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
                for mv in &**self {
                        writeln!(fmt, "{}", mv)?;
                }
                Ok(())
        }
}

impl ops::Deref for MvSet {
        type Target = Stack<MAX_MOVES, Mv>;

        fn deref(&self) -> &Self::Target {
                &self.inner
        }
}

impl ops::DerefMut for MvSet {
        fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.inner
        }
}

impl fmt::Display for Mv {
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
                write!(fmt, "{}{}", self.from, self.to)
        }
}

impl FromStr for Mv {
        type Err = anyhow::Error;

        fn from_str(str: &str) -> Result<Self, Self::Err> {
                let (from, to) = str.split_at(2);
                let from = Tile::from_str(from)?;
                let to = Tile::from_str(to)?;

                // todo for castle and promotion

                Ok(Mv { from, to, kind: Quiet })
        }
}

impl Mv {
        pub fn infer_kind(_board: &Board, str: &str) -> anyhow::Result<Self> {
                let base = Self::from_str(str)?;

                // todo for castle and promotion

                Ok(base)
        }
}
