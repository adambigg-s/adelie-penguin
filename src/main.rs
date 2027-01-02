#![allow(unused_features)]
#![deny(unused_qualifications)]
#![feature(uint_gather_scatter_bits)]
#![feature(try_trait_v2)]
#![feature(adt_const_params)]
#![feature(stmt_expr_attributes)]
#![allow(static_mut_refs)]

pub mod attacks;
pub mod board;
pub mod chess;
pub mod chess_impl;
pub mod consts;
pub mod engine;
pub mod enummap;
pub mod eval;
pub mod fen;
pub mod hash;
pub mod move_ordering;
pub mod moves;
pub mod moves_impl;
pub mod attacks_precomp;
pub mod perft;
pub mod ringbuf;
pub mod search;
pub mod search_impl;
pub mod stack;
pub mod ttable;
pub mod types;
pub mod types_impl;
pub mod uci;

use std::env;

use clap::Parser;

use crate::consts::*;

#[derive(Debug, Default, Clone, clap::Parser)]
#[command(version, about)]
pub struct Args
{
        #[arg(short, long, default_value = "uci")]
        pub cmd: String,
        #[arg(long, default_value_t = 16)]
        pub max_depth: u32,
        #[arg(long, default_value_t)]
        pub min_depth: u32,
        #[arg(long, default_value_t = 30 * MICROPSEC)]
        pub max_time: u64,
        #[arg(long, default_value_t = 1 * MICROPSEC)]
        pub min_time: u64,
        #[arg(long, default_value_t = 5)]
        pub uci_delay: u64,
        #[arg(long, default_value_t = 10)]
        pub log_len: u64,
        #[arg(long, short, default_value_t = true)]
        pub tt: bool,
}

fn main() -> anyhow::Result<()>
{
        let args = Args::parse();
        color_eyre::install().map_err(|err| anyhow::anyhow!(err))?;
        unsafe {
                env::set_var("RUST_BACKTRACE", "full");
                env::set_var("RUST_LOG", "debug");
                log4rs::init_file("./log4rs.yml", Default::default())?;
        }

        match args.cmd.as_str()
        {
                | "tui" => todo!(),
                | "uci" => uci::uci(args)?,
                | _ =>
                {}
        }

        Ok(())
}
