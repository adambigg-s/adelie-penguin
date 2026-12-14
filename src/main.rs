#![deny(unused_qualifications)]
#![allow(unused_features)]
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

        Ok(())
}
