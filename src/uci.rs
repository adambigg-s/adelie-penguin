use std::io;
use std::io::BufRead;
use std::io::Write;

use crate::chess::*;
use crate::fen::*;
use crate::moves::*;

/// https://official-stockfish.github.io/docs/stockfish-wiki/UCI-Protocol-and-Stockfish-Commands.html
pub fn uci() -> anyhow::Result<()> {
        log::warn!("+================+");
        log::warn!("     UCI LOOP     ");
        log::warn!("+=================");

        let mut chess = Chess::start_pos();
        let mut reader = io::BufReader::new(io::stdin().lock());
        let mut writer = io::BufWriter::new(io::stdout().lock());
        let mut buf = String::new();

        loop {
                buf.clear();
                writer.flush()?;
                reader.read_line(&mut buf)?;

                let toks = buf.split_whitespace().collect::<Vec<&str>>();
                if toks.is_empty() {
                        continue;
                }

                log::info!("UCI RECV: {} - {:?}", toks[0], &toks[1..]);
                if handle_uci_cmd(toks, &mut chess, &mut writer)? {
                        break;
                }
        }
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
                                                let fen = toks[2..].concat();
                                                *chess = Chess::from_fen(&fen)?;
                                        }
                                        "startpos" => {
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
                        "" => {}
                        _ => {}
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
        use crate::chess::Chess;
        use crate::uci::handle_uci_cmd;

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
                Ok(())
        }

        #[test]
        fn uci_perft() -> anyhow::Result<()> {
                Ok(())
        }

        #[test]
        fn uci_mvs() -> anyhow::Result<()> {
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
