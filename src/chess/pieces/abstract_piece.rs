use std::fmt::Display;

use crate::chess::{
    board::{BoardCoordinate, BoardSpaceCoordinates, ClassicChessBoard},
    player::Player,
};

/// Defines a request from a piece to move another piece from one space to another along with its own move, to be used for castling.
/// For example, a king can specify a move position of where a rook is, with a castling move
/// specifying the rook moves from its original space to protect it as part of the same move.
#[derive(Debug, PartialEq)]
pub struct CastlingMove {
    pub from: BoardSpaceCoordinates,
    pub to: BoardSpaceCoordinates,
}

/// A `MoveOption` represents a single action that a piece is able to take on its turn, such as moving to a specific space or taking a piece.
/// Move and take locations are kept independent for when the two need to be separate location (i.e. *En passant*).
#[derive(Debug, PartialEq)]
pub struct MoveOption {
    pub move_position: BoardSpaceCoordinates,
    pub take_position: Option<BoardSpaceCoordinates>,
    pub castling_move: Option<CastlingMove>,
}

pub trait ChessPieceEnumActions {
    fn move_options(
        &self,
        cur_x: BoardCoordinate,
        cur_y: BoardCoordinate,
        board: &ClassicChessBoard,
    ) -> Vec<MoveOption>;
    fn post_move_actions(
        &mut self,
        from_space: &BoardSpaceCoordinates,
        to_space: &BoardSpaceCoordinates,
    );
    fn owner(&self) -> &Player; // Allows for a simpler way to get the piece owner without a match
    fn string_piece_type(&self) -> &'static str;
}

// TODO: Use for enum pieces
// impl Display for dyn ChessPieceActions {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         f.write_fmt(format_args!(
//             "{:?}-{}",
//             self.owner(),
//             self.string_piece_type()
//         ))
//     }
// }
