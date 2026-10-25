use crate::chess::board::ChessBoard;

/// A `MoveOption` represents a single action that a piece is able to take on its turn, such as moving to a specific space or taking a piece.
/// Move and take locations are kept independent for when the two need to be separate location (i.e. *En passant*).
pub struct MoveOption {
    move_position: [u8; 2],
    take_position: Option<[u8; 2]>
}

pub trait ChessPieceActions {
    fn move_options(&self, board: ChessBoard) -> [MoveOption];
    fn owner(&self) -> u8;
}