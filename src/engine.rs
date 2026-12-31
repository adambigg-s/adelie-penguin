use std::sync;
use std::sync::atomic;
use std::sync::mpsc;

use crate::attacks::*;
use crate::chess::*;
use crate::eval::*;
use crate::hash::*;
use crate::search::*;
use crate::ttable::*;
use crate::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineArg
{
        External(String),
        Internal(Response),
}

#[derive(Debug, Default)]
pub struct Shared
{
        pub stop: atomic::AtomicBool,
}

#[derive(Debug)]
pub struct Channel
{
        pub tx: mpsc::Sender<EngineArg>,
        pub rx: mpsc::Receiver<EngineArg>,
}

#[derive(Debug, Default)]
pub struct Engine
{
        pub pos: Position,
        pub shared: sync::Arc<Shared>,
        pub channel: Option<Channel>,
        pub options: Args,

        pub __precomp: &'static MvCache,
        pub __zobrist: &'static Zobrist,
        pub __ttable: &'static TTable,
        pub __pttable: &'static PTTable,
}

impl Engine
{
        pub fn new() -> Self
        {
                Self::default()
        }

        pub fn start_pos() -> Self
        {
                Self {
                        pos: Position::start_pos(),
                        ..Default::default()
                }
        }

        pub fn from_pos(pos: Position) -> Self
        {
                Self {
                        pos,
                        ..Default::default()
                }
        }

        pub fn reset(&mut self)
        {
                self.pos = Position::start_pos();
                self.__ttable = Default::default();
        }

        pub fn open_channel(&mut self)
        {
                let (tx, rx) = mpsc::channel();
                self.channel = Some(Channel {
                        tx,
                        rx,
                });
        }

        pub fn get_sender(&mut self) -> mpsc::Sender<EngineArg>
        {
                if let Some(tspdr) = &self.channel
                {
                        tspdr.tx.clone()
                }
                else
                {
                        log::error!("Attempt to fetch sender before channel opened");
                        self.open_channel();
                        self.get_sender()
                }
        }

        pub fn get_recver(&mut self) -> &mpsc::Receiver<EngineArg>
        {
                if let Some(tspdr) = &self.channel
                {
                        &tspdr.rx
                }
                else
                {
                        log::error!("Attempt to fetch recver before channel opened");
                        self.open_channel();
                        self.get_recver()
                }
        }

        pub fn time_control(&mut self, time_ms: u64, inc_ms: Option<u64>) -> u64
        {
                let inc = inc_ms.unwrap_or_default();
                let max_time = time_ms as f64 / 20.0 + inc as f64 / 2.0;

                self.options.max_time = (max_time / MILLIPSEC as f64 * MICROPSEC as f64) as u64;
                self.options.max_time
        }

        pub fn search_params(&self) -> Params
        {
                Params {
                        max_depth: self.options.max_depth,
                        min_depth: self.options.min_depth,
                        max_time: self.options.max_time,
                        min_time: self.options.min_time,
                        tc: stm_ttable().tc(),
                        tt: self.options.tt,
                }
        }
}
