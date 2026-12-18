use std::sync::mpsc;

use crate::moves::*;

#[derive(Debug, Default, Clone, Copy)]
pub enum SearchReq {
        #[default]
        Stop,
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

impl Search {}
