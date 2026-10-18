pub struct ChessPiece {

}

pub struct Pawn {
    MadeInitialMove: bool // Used to verify whether the pawn can move 2 spaces forward
}

pub trait ChessPieceActions {
    fn MoveOptions(&self) -> [[u8; 2]];
}