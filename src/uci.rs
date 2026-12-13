use std::fs;
use std::io;
use std::io::Write;
use std::str::FromStr;

use crate::chess::*;
use crate::fen::*;
use crate::moves::*;
use crate::types::*;

/// https://official-stockfish.github.io/docs/stockfish-wiki/UCI-Protocol-and-Stockfish-Commands.html
pub fn uci() -> anyhow::Result<()> {
        let mut chess = Chess::start_pos();
        chess.board.put(Piece::new(White, Rook), Tile::C4);
        loop {
                let line = io::stdin().lines().next().ok_or(anyhow::anyhow!("Malformed line"))??;
                let toks = line.split_whitespace().collect::<Vec<&str>>();
                let len = toks.len();

                if len == 0 {
                        continue;
                }

                let cmd = toks[0];

                match cmd {
                        "quit" | "exit" | "q" => {
                                log::info!("Quitting");
                                break;
                        }
                        "uci" => {
                                write("uciok")?;
                        }
                        "position" => {
                                chess = Chess::from_fen(toks[1])?;
                        }
                        "ucinewgame" | "n" => {
                                chess = Chess::start_pos();
                                log::info!("New game created");
                        }
                        "isready" => {
                                write("readyok")?;
                        }
                        "go" => {
                                write("stop")?;
                        }
                        "stop" => {
                                write("go")?;
                        }
                        "d" | "display" => {
                                chess.print();
                        }
                        "mc" => {
                                for i in 0..8 {
                                        for j in 0..8 {
                                                eprint!("{} ", chess.mvs_at(rc(i, j)).len());
                                        }
                                        eprintln!();
                                }
                        }
                        "mv" => {
                                if let Some(mv) = toks.get(1) {
                                        let (from, to) = mv.split_at(2);
                                        let to = Tile::from_str(to)?;
                                        let from = Tile::from_str(from)?;
                                        let mv = Mv { to, from, kind: Quiet };
                                        eprintln!("mv request: {}", mv);
                                        chess.make_mv(mv);
                                } else {
                                        eprintln!("mv failed");
                                }
                        }
                        "echo" => {
                                eprintln!("{:?}", &toks[0..len])
                        }
                        "license" => {
                                eprintln!("{}", fs::read_to_string("./LICENSE")?)
                        }
                        "debug" => {
                                eprintln!("{:?}", chess.board);
                        }
                        _ => {
                                eprintln!("Command not recognzied");
                        }
                }
        }

        Ok(())
}

fn write(message: &str) -> anyhow::Result<()> {
        io::stdout().write_all(message.as_bytes())?;
        io::stdout().flush()?;
        Ok(())
}
