use crate::chess::*;
use crate::types::*;

// impl ops::FromResidual for Chess {
//         fn from_residual(residual: <Self as ops::Try>::Residual) -> Self {
//                 todo!()
//         }
// }

// impl ops::Try for Chess {
//         type Output = Self;

//         type Residual = anyhow::Result<!, anyhow::Error>;

//         fn from_output(output: Self::Output) -> Self {
//                 todo!()
//         }

//         fn branch(self) -> ops::ControlFlow<Self::Residual, Self::Output> {
//                 todo!()
//         }
// }

impl Chess {
        pub fn print(&mut self) {
                for i in 0..8 {
                        for j in 0..8 {
                                match self.board.pieces[rc(i, j).as_offset()] {
                                        Some(piece) => eprint!("{}", piece),
                                        None => eprint!(" "),
                                }
                        }
                        eprintln!();
                }
        }
}
