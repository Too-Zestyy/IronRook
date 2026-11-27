pub enum CastlingSide {
    Queenside,
    Kingside,
}

pub struct Rook {
    has_moved: bool,
    castling_side: CastlingSide,
}
