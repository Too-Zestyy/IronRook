use crate::chess::{
    board::{BoardCoordinate, ChessBoardPieceRequests, ClassicChessBoard},
    pieces::abstract_piece::{ChessPieceActions, MoveOption},
    player::{CompassDirection, CompassDirectionActions, Player},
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
        cur_board: &ClassicChessBoard,
    ) -> Vec<MoveOption> {
        let mut possible_moves = Vec::new();

        let piece_direction: CompassDirection = self.owner().into();
        let clockwise_take_direction = piece_direction.clockwise();
        let anticlockwise_take_direction = piece_direction.anti_clockwise();

        let piece_directly_infront =
            cur_board.scan_direction(cur_x, cur_y, piece_direction, Some(1));

        let clockwise_take_piece =
            cur_board.scan_direction(cur_x, cur_y, clockwise_take_direction, Some(1));
        let anticlockwise_take_piece =
            cur_board.scan_direction(cur_x, cur_y, anticlockwise_take_direction, Some(1));

        if piece_directly_infront.is_none() {
            // possible_moves
            // TODO: get position 1 in front and push to options - separate out logic to get coords N spaces away in compass direction
            if !self.made_initial_move {}
        }

        // possible_moves.push(MoveOption {
        //     move_position: [0, 0],
        //     take_position: None,
        // });

        possible_moves
    }

    fn owner(&self) -> &Player {
        &self.owner
    }

    fn string_piece_type(&self) -> &'static str {
        "p"
    }
}
