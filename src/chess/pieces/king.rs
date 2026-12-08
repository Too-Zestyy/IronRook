use crate::chess::{
    board::{BoardSpaceCoordinates, ChessBoardPieceRequests},
    pieces::{
        abstract_piece::{CastlingMove, ChessPieceEnumActions, MoveOption},
        piece_types::ChessPiece,
    },
    player::{CompassDirection, Player},
};

pub(crate) fn king_move_options(
    cur_x: crate::chess::board::BoardCoordinate,
    cur_y: crate::chess::board::BoardCoordinate,
    board: &crate::chess::board::ClassicChessBoard,
    can_castle: &bool,
    owner: &Player,
) -> Vec<MoveOption> {
    let mut possible_moves = Vec::new();

    //// Regular move options
    for direction in [
        CompassDirection::North,
        CompassDirection::South,
        CompassDirection::East,
        CompassDirection::West,
    ] {
        let adjacent_piece = board.scan_direction(cur_x, cur_y, &direction, Some(1));

        match adjacent_piece {
            Some((piece, _range)) => {
                if piece.owner() != owner {
                    let space = board.get_space_coords(cur_x, cur_y, &direction, 1);

                    if let Ok(space) = space {
                        possible_moves.push(MoveOption {
                            move_position: space.clone(),
                            take_position: Some(space),
                            castling_move: None,
                        });
                    }
                }
            }
            None => {
                let space = board.get_space_coords(cur_x, cur_y, &direction, 1);

                if let Ok(space) = space {
                    possible_moves.push(MoveOption {
                        move_position: space,
                        take_position: None,
                        castling_move: None,
                    });
                }
            }
        }
    }

    //// Castling
    if *can_castle {
        for direction in [CompassDirection::East, CompassDirection::West] {
            let west_piece = board.scan_direction(cur_x, cur_y, &direction, None);
            if let Some((found_piece, distance)) = west_piece
                && found_piece.owner() == owner
                && let ChessPiece::Rook {
                    can_castle: rook_can_castle,
                    owner: _,
                } = found_piece
                && *rook_can_castle
            {
                let king_position = board.get_space_coords(cur_x, cur_y, &direction, 2);
                let old_rook_position = board.get_space_coords(cur_x, cur_y, &direction, distance);
                let new_rook_position = board.get_space_coords(cur_x, cur_y, &direction, 1);

                if let Ok(king_position) = king_position
                    && let Ok(old_rook_position) = old_rook_position
                    && let Ok(new_rook_position) = new_rook_position
                {
                    possible_moves.push(MoveOption {
                        move_position: king_position,
                        take_position: None,
                        castling_move: Some(CastlingMove {
                            from: old_rook_position,
                            to: new_rook_position,
                        }),
                    });
                }
            }
        }
        // TODO
    }

    possible_moves
}
