use crate::chess::{
    board::{BoardCoordinate, ChessBoardPieceScan, ClassicChessBoard},
    pieces::abstract_piece::{ChessPieceActions, MoveOption},
    player::{CompassDirection, Player},
};

pub struct Pawn {
    pub made_initial_move: bool, // Used to verify whether the pawn can move 2 spaces forward
    pub owner: Player,
}

impl ChessPieceActions for Pawn {
    fn move_options(
        &mut self,
        cur_x: BoardCoordinate,
        cur_y: BoardCoordinate,
        cur_board: &ClassicChessBoard,
    ) -> Vec<MoveOption> {
        let possible_moves = Vec::new();

        let piece_directly_infront =
            cur_board.scan_direction(cur_x, cur_y, self.owner().into(), Some(1));

        if !self.made_initial_move {
            self.made_initial_move = true;
        }

        possible_moves
    }

    fn owner(&self) -> &Player {
        &self.owner
    }

    fn string_piece_type(&self) -> &'static str {
        "p"
    }
}
