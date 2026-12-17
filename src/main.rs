#![allow(unused_features)]
#![deny(unused_qualifications)]
#![feature(uint_gather_scatter_bits)]

pub mod board;
pub mod chess;
pub mod chess_impl;
pub mod consts;
pub mod enummap;
pub mod eval;
pub mod fen;
pub mod moves;
pub mod moves_impl;
pub mod perft;
pub mod search;
pub mod stack;
pub mod types;
pub mod types_impl;
pub mod uci;

use std::env;

use clap::Parser;

#[derive(Debug, clap::Parser)]
#[command(version, about)]
struct Args {
        #[arg(short, long, default_value = "uci")]
        cmd: String,
        #[arg(long, default_value_t)]
        max_depth: u32,
        #[arg(long, default_value_t)]
        min_depth: u32,
        #[arg(long, default_value_t)]
        max_time: f32,
        #[arg(long, default_value_t)]
        min_time: f32,
}

fn main() -> anyhow::Result<()> {
        let args = Args::parse();
        unsafe {
                env::set_var("RUST_BACKTRACE", "1");
                env::set_var("RUST_LOG", "debug");
                log4rs::init_file("./log4rs.yml", Default::default())?;
        }

        match args.cmd.as_str() {
                "tui" => todo!(),
                "uci" => uci::uci()?,
                _ => {}
        }

        let mut chess = chess::Chess::start_pos();
        let state = std::time::Instant::now();
        perft::perft_divide::<std::fs::File>(&mut chess, 5, None)?;
        println!("Time took: {}", state.elapsed().as_secs());

        Ok(())
}
