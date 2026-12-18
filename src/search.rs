use std::sync::mpsc;
use std::thread;

use crate::moves::*;

#[derive(Debug, Default, Clone, Copy)]
pub enum SearchReq {
        #[default]
        Stop,
        Shutdown,
        Begin {},
}

#[derive(Debug, Clone, Copy)]
pub struct SearchResp {
        best: Mv,
}

#[derive(Debug)]
pub struct Search {
        rx: mpsc::Receiver<SearchReq>,
        tx: mpsc::Sender<SearchResp>,
}

impl Search {
        pub fn channel() -> (mpsc::Sender<SearchReq>, mpsc::Receiver<SearchResp>) {
                let (stx, srx) = mpsc::channel();
                let (rtx, rrx) = mpsc::channel();
                log::warn!("Search thread startup");
                thread::spawn(move || {
                        _ = Search { rx: srx, tx: rtx }
                                .run()
                                .map_err(|err| log::error!("Search thread panic: {err}"));
                });
                (stx, rrx)
        }

        fn run(&mut self) -> anyhow::Result<()> {
                loop {
                        let x = self.rx.recv()?;
                        if matches!(x, SearchReq::Shutdown) {
                                log::warn!("Search thread shutdown requet");
                                break;
                        }
                }
                Ok(())
        }
}
