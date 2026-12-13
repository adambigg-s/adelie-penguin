use std::fs;
use std::io;
use std::io::Write;
use std::str::FromStr;

use crate::chess::*;
use crate::fen::*;
use crate::moves::*;
use crate::types::*;

/// https://official-stockfish.github.io/docs/stockfish-wiki/UCI-Protocol-and-Stockfish-Commands.html
pub fn uci(chess: &mut Chess) -> anyhow::Result<()> {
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
                                break;
                        }
                        "uci" => {
                                write("uciok")?;
                        }
                        "position" => {
                                *chess = Chess::from_fen(toks[1])?;
                        }
                        "ucinewgame" => {
                                *chess = Chess::default();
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
                        "mv" => {
                                if let Some(mv) = toks.get(1) {
                                        let (t, f) = mv.split_at(2);
                                        let to = Tile::from_str(t)?;
                                        let from = Tile::from_str(f)?;
                                        let mv = Mv { to, from, kind: Quiet };
                                        chess.make_mv(mv);
                                }
                        }
                        "echo" => {
                                println!("{:?}", &toks[0..len])
                        }
                        "license" => {
                                println!("{}", fs::read_to_string("./../LICENSE")?)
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
