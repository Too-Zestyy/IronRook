use crate::chess::{board::BoardCoordinate, pieces::abstract_piece::ChessPieceActions};

pub struct Pawn {
    made_initial_move: bool, // Used to verify whether the pawn can move 2 spaces forward
    owner: u8
}

impl ChessPieceActions for Pawn {
    fn move_options(&self, cur_x: BoardCoordinate, cur_y: BoardCoordinate, board: &crate::chess::board::ClassicChessBoard) -> Vec<super::abstract_piece::MoveOption> {
        todo!()
    }

    fn owner(&self) -> u8 {
        self.owner
    }
}