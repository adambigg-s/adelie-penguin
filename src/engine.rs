use std::mem;
use std::sync;
use std::sync::atomic;
use std::sync::mpsc;

use crate::chess::*;
use crate::moves::*;
use crate::search_scheduled::*;
use crate::uci::UciArg;

#[derive(Debug, Default)]
pub struct Engine {
        pub pos: Position,
        pub transponder: Option<STransponder>,
        pub shared: sync::Arc<atomic::AtomicBool>,
        pub __precomp: MvCache,
        pub tx: Option<mpsc::Sender<UciArg>>,
        /* pub tt: TTable, */
}

impl Engine {
        pub fn new() -> Self {
                Self::default()
        }

        pub fn start_pos() -> Self {
                Self { pos: Position::start_pos(), ..Default::default() }
        }

        pub fn from_pos(pos: Position) -> Self {
                Self { pos, ..Default::default() }
        }

        pub fn attach_transponder(&mut self, ts: STransponder) {
                self.transponder = Some(ts);
        }

        pub fn clear_transponder(&mut self) -> anyhow::Result<()> {
                if let Some(mut ts) = mem::take(&mut self.transponder) {
                        ts.shutdown()?;
                }
                self.transponder = None;
                Ok(())
        }
}
