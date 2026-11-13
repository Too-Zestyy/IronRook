use std::fmt::Display;

use crate::chess::{
    board::{BoardCoordinate, ClassicChessBoard},
    player::Player,
};

/// A `MoveOption` represents a single action that a piece is able to take on its turn, such as moving to a specific space or taking a piece.
/// Move and take locations are kept independent for when the two need to be separate location (i.e. *En passant*).
#[derive(Debug)]
pub struct MoveOption {
    pub(crate) move_position: [u8; 2],
    pub(crate) take_position: Option<[u8; 2]>,
}

pub trait ChessPieceActions {
    fn move_options(
        &self,
        cur_x: BoardCoordinate,
        cur_y: BoardCoordinate,
        board: &ClassicChessBoard,
    ) -> Vec<MoveOption>;
    fn owner(&self) -> &Player;
    fn string_piece_type(&self) -> &'static str;
}

impl Display for dyn ChessPieceActions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!(
            "{:?}-{}",
            self.owner(),
            self.string_piece_type()
        ))
    }
}
