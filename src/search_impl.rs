use std::fmt;

use crate::search::*;

impl fmt::Display for Telem
{
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result
        {
                write!(
                        fmt,
                        "Search to {} depth {} seldepth w/ {} nodes {} qnodes in {} ms",
                        self.depth,
                        self.sdepth,
                        self.nodes,
                        self.qnodes,
                        match (self.start, self.stop)
                        {
                                | (Some(s), Some(e)) => format!("{}", e.duration_since(s).as_millis()),
                                | _ => "<undef>".to_string(),
                        }
                )
        }
}
