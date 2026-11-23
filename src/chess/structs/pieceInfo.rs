pub struct PieceScan {
    north: Option<PieceInfo>,
    north_east: Option<PieceInfo>,
    east: Option<PieceInfo>,
    south_east: Option<PieceInfo>,
    south: Option<PieceInfo>,
    south_west: Option<PieceInfo>,
    west: Option<PieceInfo>,
    north_west: Option<PieceInfo>,

    knight_scan: KnightPieceScan,
}

pub struct KnightPieceScan {
    top_left: Option<PieceInfo>,
    top_right: Option<PieceInfo>,
    bottom_left: Option<PieceInfo>,
    Bottom_right: Option<PieceInfo>,
}

pub struct PieceInfo {
    piece: &Box<dyn ChessPieceActions>,
    location: [BoardCoordinate; 2],
}
