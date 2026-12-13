#![deny(unused_qualifications)]
#![allow(unused_features)]
#![feature(uint_gather_scatter_bits)]

pub mod board;
pub mod chess;
pub mod chess_impl;
pub mod consts;
pub mod enummap;
pub mod fen;
pub mod moves;
pub mod moves_impl;
pub mod perft;
pub mod stack;
pub mod types;
pub mod types_impl;
pub mod uci;

use crate::chess::*;
use crate::fen::*;
use crate::types::*;

fn main() -> anyhow::Result<()> {
        println!("Hello, world!");

        let mut chess = Chess::default();
        chess.board.put(Piece::new(Black, Bishop), Tile::A1);
        chess.board.put(Piece::new(White, King), Tile::D3);
        chess.board.put(Piece::new(Black, Rook), Tile::A7);
        chess.print();

        let mut chess = Chess::from_fen(consts::DEFAULT_FEN)?;
        chess.print();
        println!("FEN: {}", chess.to_fen()?);

        // let mut chess = Chess::default();
        // chess.board.put(Piece::new(White, Rook), Tile::D4);
        chess.board.put(Piece::new(White, Knight), Tile::D3);
        // chess.board.put(Piece::new(White, King), Tile::C5);
        println!("{}", chess.mvs());
        // println!("{:?}", chess.mvcache);

        for i in 0..8 {
                for j in 0..8 {
                        print!("{} ", chess.mvs_at(rc(i, j)).inner.len());
                }
                println!();
        }

        uci::uci(&mut chess)?;

        Ok(())
}
