use std::fmt;

use crate::moves::Mv;
use crate::search::*;

impl fmt::Display for Telem
{
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result
        {
                let elapsed = if let (Some(s), Some(e)) = (self.start, self.stop)
                {
                        e.duration_since(s).as_secs_f32()
                }
                else
                {
                        f32::INFINITY
                };
                let pv = if let Some(mv) = self.best { mv } else { Mv::NULL };

                write!(fmt, "info ")?;
                write!(fmt, "depth {} ", self.depth)?;
                write!(fmt, "seldepth {} ", self.sdepth)?;
                write!(fmt, "score cp {} ", self.alpha)?;
                write!(fmt, "nodes {} ", self.nodes)?;
                write!(fmt, "nps {:.0} ", self.nodes as f32 / elapsed)?;
                write!(fmt, "hashfull {} ", self.hashfull)?;
                write!(fmt, "time {:.0} ", elapsed * 1000.0)?;
                write!(fmt, "pv {} ", pv)?;

                Ok(())
        }
}
