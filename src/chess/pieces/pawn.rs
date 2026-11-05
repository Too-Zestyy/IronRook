use crate::chess::{
    board::BoardCoordinate, pieces::abstract_piece::ChessPieceActions, player::Player,
};

pub struct Pawn {
    pub made_initial_move: bool, // Used to verify whether the pawn can move 2 spaces forward
    pub owner: Player,
}

impl ChessPieceActions for Pawn {
    fn move_options(
        &self,
        cur_x: BoardCoordinate,
        cur_y: BoardCoordinate,
        board: &crate::chess::board::ClassicChessBoard,
    ) -> Vec<super::abstract_piece::MoveOption> {
        todo!()
    }

    fn owner(&self) -> &Player {
        &self.owner
    }

    fn string_piece_type(&self) -> &'static str {
        "p"
    }
}
