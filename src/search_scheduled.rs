#![allow(unused)]

use std::mem;
use std::sync::mpsc;
use std::thread;

use crate::chess::*;
use crate::moves::*;

#[allow(clippy::large_enum_variant)]
#[derive(Debug, Default, Clone, Copy)]
pub enum SearchReq {
        #[default]
        Stop,
        Shutdown,
        Begin {
                position: Position,
        },
}

#[derive(Debug, Clone, Copy)]
pub struct SearchResp {
        best: Mv,
}

#[derive(Debug)]
pub struct STransponder {
        pub tx: mpsc::Sender<SearchReq>,
        pub rx: mpsc::Receiver<SearchResp>,
        pub handle: Option<thread::JoinHandle<()>>,
}

impl STransponder {
        pub fn startup() -> Self {
                let (stx, srx) = mpsc::channel();
                let (rtx, rrx) = mpsc::channel();
                let handle = thread::spawn(move || {
                        Search { tx: stx, rx: rrx }.run();
                });

                Self { tx: rtx, rx: srx, handle: Some(handle) }
        }

        pub fn shutdown(&mut self) -> anyhow::Result<()> {
                self.tx.send(SearchReq::Shutdown)?;
                if let Some(handle) = mem::take(&mut self.handle) {
                        handle.join().map_err(|err| {
                                anyhow::anyhow!("SearchTransponder error shutting down: {:?}", err)
                        })?;
                }
                Ok(())
        }
}

#[derive(Debug)]
pub struct Search {
        tx: mpsc::Sender<SearchResp>,
        rx: mpsc::Receiver<SearchReq>,
}

impl Search {
        fn run(&mut self) {}
}
