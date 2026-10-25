use crate::chess::pieces::{King, Knight, Pawn, abstract_piece::{ChessPieceActions, MoveOption}};

pub struct PlayerPieces {

    pub pawns: Vec<Pawn>,
    pub knights: Vec<Knight>,
    pub king: King
    

}

pub type BoardCoordinate = usize;

pub struct ClassicChessBoard {
    pub spaces: [[Option<Box<dyn ChessPieceActions>>; 8]; 8]
}

pub trait ChessBoardActions {
    fn get_piece_actions(&self, x: BoardCoordinate, y: BoardCoordinate) -> Vec<MoveOption>;
}


impl ChessBoardActions for ClassicChessBoard {
    fn get_piece_actions(&self, x: BoardCoordinate, y: BoardCoordinate) -> Vec<MoveOption> {
        match &self.spaces[x][y] {
            None => {
                Vec::new()
            }
            Some(piece) => {
                piece.move_options(x, y, &self)
            }
        }
    }
}