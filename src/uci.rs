use std::fs;
use std::io;
use std::io::BufRead;
use std::io::Write;
use std::thread;
use std::time;

use crate::chess::*;
use crate::fen::*;
use crate::moves::*;
use crate::perft::*;
use crate::search::*;
use crate::*;

/// https://official-stockfish.github.io/docs/stockfish-wiki/UCI-Protocol-and-Stockfish-Commands.html
pub fn uci(args: Args) -> anyhow::Result<()> {
        log::warn!("+================+");
        log::warn!("     UCI LOOP     ");
        log::warn!("+================+");

        let mut chess = Chess::start_pos();
        let mut reader = io::BufReader::new(io::stdin().lock());
        let mut writer = io::BufWriter::new(io::stdout().lock());
        let mut buf = String::new();

        let (tx, rx) = Search::channel();

        loop {
                buf.clear();
                writer.flush()?;
                reader.read_line(&mut buf)?;
                thread::sleep(time::Duration::from_millis(args.uci_delay));

                let toks = buf.split_whitespace().collect::<Vec<&str>>();
                if toks.is_empty() {
                        continue;
                }

                log::info!("UCI RECV: {} - {:?}", toks[0], &toks[1..(args.log_len as usize).min(toks.len())]);
                if handle_uci_cmd(toks, &mut chess, &mut writer)? {
                        break;
                }
        }

        tx.send(SearchReq::Shutdown)?;

        Ok(())
}

fn handle_uci_cmd<W>(toks: Vec<&str>, chess: &mut Chess, w: &mut W) -> anyhow::Result<bool>
where
        W: Write,
{
        let len = toks.len();
        for _ in 0..1 {
                match toks[0] {
                        "quit" | "exit" | "q" => {
                                write(w, "Quit")?;
                                return Ok(true);
                        }
                        "uci" => {
                                write(w, "id name Adelie 2.0")?;
                                write(w, "id author Adam Biggs")?;
                                write(w, "uciok")?;
                        }
                        "position" => {
                                if len < 2 {
                                        break;
                                }
                                let t = toks[1];
                                match t {
                                        "fen" => {
                                                let fen = toks[2..].join(" ");
                                                *chess = Chess::from_fen(&fen)?;
                                        }
                                        "startpos" => {
                                                *chess = Chess::start_pos();
                                                if len < 3 {
                                                        break;
                                                }
                                                _ = toks[2];
                                                for mv in &toks[3..] {
                                                        let mv = Mv::infer_kind(chess, mv)?;
                                                        chess.make_mv(mv);
                                                }
                                        }
                                        _ => {}
                                }
                        }
                        "ucinewgame" => {
                                *chess = Chess::start_pos();
                        }
                        "isready" => {
                                write(w, "readyok")?;
                        }
                        "go" => {
                                if len < 2 {
                                        break;
                                }
                                match toks[1] {
                                        "perft" => {
                                                let depth = if len < 3 { 1 } else { toks[2].parse()? };
                                                perft_divide(chess, depth, Some(w))?;
                                        }
                                        _ => {
                                                let moves = chess.mvs();
                                                let i = rand::random_range(0..moves.len());
                                                write(w, &format!("bestmove {}", moves[i]))?;
                                        }
                                }
                        }
                        "display" | "d" | "ls" => {
                                chess.print();
                        }
                        "save" | "s" | "w" => {
                                let path = "./saves/game.fen";
                                fs::write(path, chess.to_fen()?)?;
                                write(w, &format!("Game saved to {}", path))?;
                        }
                        "move" | "mv" => {
                                if len < 2 {
                                        break;
                                }
                                for mv in &toks[2..] {
                                        let mv = Mv::infer_kind(chess, mv)?;
                                        chess.make_mv(mv);
                                }
                        }
                        "" => {}
                        _ => {
                                write(w, &format!("Unrecognized command: {:?}", toks))?;
                        }
                }
        }
        Ok(false)
}

fn write<W>(w: &mut W, message: &str) -> anyhow::Result<()>
where
        W: Write,
{
        log::info!("UCI SEND: {}", message);
        writeln!(w, "{}", message)?;
        Ok(())
}

#[cfg(test)]
mod tests {
        use super::*;
        use crate::consts::*;
        use crate::types::*;

        fn get_output(cmd: &str) -> anyhow::Result<Vec<u8>> {
                let toks = cmd.split_whitespace().collect::<Vec<&str>>();
                let mut writer = Vec::new();
                let mut chess = Chess::start_pos();
                handle_uci_cmd(toks, &mut chess, &mut writer)?;
                Ok(writer)
        }

        #[test]
        fn uci_position() -> anyhow::Result<()> {
                Ok(())
        }

        #[test]
        fn uci_go() -> anyhow::Result<()> {
                let resp = get_output("go")?;
                assert2::assert!(resp.starts_with("bestmove".as_bytes()));
                Ok(())
        }

        #[test]
        fn uci_pos_moves() -> anyhow::Result<()> {
                let toks = "position startpos moves a2a3";
                let mut writer = Vec::new();
                let mut chess = Chess::default();
                handle_uci_cmd(toks.split_whitespace().collect(), &mut chess, &mut writer)?;
                assert2::assert!(chess.board.get(Tile::A3) == Some(Piece::new(White, Pawn)));
                Ok(())
        }

        #[test]
        fn uci_pos_fen() -> anyhow::Result<()> {
                let toks = format!("position fen {}", DEFAULT_FEN);
                let mut writer = Vec::new();
                let mut chess = Chess::default();
                handle_uci_cmd(toks.split_whitespace().collect(), &mut chess, &mut writer)?;
                assert2::assert!(chess == Chess::start_pos());
                Ok(())
        }

        #[test]
        fn uci_quit() -> anyhow::Result<()> {
                let resp = get_output("quit")?;
                assert2::assert!(resp.starts_with("Quit".as_bytes()));
                Ok(())
        }

        #[test]
        fn uci_isready() -> anyhow::Result<()> {
                let resp = get_output("isready")?;
                assert2::assert!(resp.starts_with("readyok".as_bytes()));
                Ok(())
        }
}
