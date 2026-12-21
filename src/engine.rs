use std::sync;
use std::sync::atomic;
use std::sync::mpsc;

use crate::chess::*;
use crate::hash::*;
use crate::moves::*;
use crate::uci::*;

#[derive(Debug, Default)]
pub struct Engine {
        pub pos: Position,
        pub tx: Option<mpsc::Sender<UciArg>>,
        pub shared: sync::Arc<atomic::AtomicBool>,

        pub __precomp: &'static MvCache,
        pub __zobrist: &'static Zobrist,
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
}
