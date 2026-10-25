use crate::chess::pieces::{King, Knight, Pawn, abstract_piece::ChessPieceActions};

pub struct PlayerPieces {

    pub pawns: Vec<Pawn>,
    pub knights: Vec<Knight>,
    pub king: King
    

}

pub struct ChessBoard {
    pub p1_pieces: Vec<Box<dyn ChessPieceActions>>,
    pub p2_pieces: Vec<Box<dyn ChessPieceActions>>
}