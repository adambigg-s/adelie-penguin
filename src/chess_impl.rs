use crate::chess::*;
use crate::types::*;

impl Chess {
        pub fn print(&mut self) {
                self.populate_vboard();
                for i in 0..8 {
                        for j in 0..8 {
                                match self.vboard[rc(i, j).as_offset()] {
                                        Some(piece) => {
                                                print!("{}", piece);
                                        }
                                        None => print!(" "),
                                }
                        }
                        println!();
                }
        }

        fn populate_vboard(&mut self) {
                for i in 0..8 {
                        for j in 0..8 {
                                self.vboard[rc(i, j).as_offset()] = self.board.get(rc(i, j));
                        }
                }
        }
}
