use std::sync;
use std::sync::atomic;
use std::sync::mpsc;

use crate::chess::*;
use crate::hash::*;
use crate::moves::*;
use crate::search::*;
use crate::ttable::TTable;
use crate::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineArg {
        External(String),
        Internal(Response),
}

#[derive(Debug, Default)]
pub struct Shared {
        pub stop: atomic::AtomicBool,
}

#[derive(Debug)]
pub struct Channel {
        pub tx: mpsc::Sender<EngineArg>,
        pub rx: mpsc::Receiver<EngineArg>,
}

#[derive(Debug, Default)]
pub struct Engine {
        pub pos: Position,
        pub shared: sync::Arc<Shared>,
        pub channel: Option<Channel>,
        pub options: Args,

        pub __precomp: &'static MvCache,
        pub __zobrist: &'static Zobrist,
        pub __ttable: &'static TTable,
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

        pub fn open_channel(&mut self) {
                let (tx, rx) = mpsc::channel();
                self.channel = Some(Channel { tx, rx });
        }

        pub fn get_sender(&mut self) -> mpsc::Sender<EngineArg> {
                if let Some(tspdr) = &self.channel {
                        tspdr.tx.clone()
                } else {
                        log::error!("Attempt to fetch sender before channel opened");
                        self.open_channel();
                        self.get_sender()
                }
        }

        pub fn get_recver(&mut self) -> &mpsc::Receiver<EngineArg> {
                if let Some(tspdr) = &self.channel {
                        &tspdr.rx
                } else {
                        log::error!("Attempt to fetch recver before channel opened");
                        self.open_channel();
                        self.get_recver()
                }
        }
}
