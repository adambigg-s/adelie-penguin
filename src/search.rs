use std::sync;
use std::sync::atomic;
use std::time;

use crate::chess::*;
use crate::engine::*;
use crate::eval::*;
use crate::moves::*;

pub const INF: i32 = 1e9 as i32;

#[repr(u8)]
#[enumflags2::bitflags]
#[allow(unused_qualifications)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SearchFlags {
        Check,
        Checkmate,
        Stalemate,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Response {
        pub bestmove: Option<Mv>,
        pub flags: enumflags2::BitFlags<SearchFlags>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SearchParams {
        pub max_depth: u32,
        pub min_depth: u32,
        pub max_time: u128,
        pub min_time: u128,
}

#[derive(Debug, Default, Clone)]
pub struct Search {
        pub pos: Position,
        pub params: SearchParams,
        pub shared: sync::Arc<Shared>,

        pub nodes: u32,
}

impl Search {
        pub fn go(&mut self) -> Option<Mv> {
                todo!()
        }

        fn minimax(&mut self, depth: u32, mut alpha: i32, beta: i32) -> i32 {
                todo!()
        }

        fn order_moves(&self, mvs: &mut MvCache) {}
}
