use crate::chess::{
    board::ChessBoardPieceRequests,
    pieces::{
        abstract_piece::{ChessPieceEnumActions, MoveOption},
        piece_types::ChessPiece,
    },
    player::{CompassDirection, CompassDirectionActions, Player},
};

pub(crate) fn pawn_move_options(
    cur_x: crate::chess::board::BoardCoordinate,
    cur_y: crate::chess::board::BoardCoordinate,
    board: &crate::chess::board::ClassicChessBoard,
    has_moved: &bool,
    owner: &Player,
) -> Vec<MoveOption> {
    let mut possible_moves = Vec::new();

    let piece_direction: CompassDirection = owner.into();

    let forward_scan_result = board.scan_direction(cur_x, cur_y, &piece_direction, Some(2));

    //// Standard forward moves
    match forward_scan_result {
        Some(res) => {
            let (_found_piece, piece_distance) = res;

            match piece_distance {
                1 => {}
                2 => {
                    let one_space_ahead_res =
                        board.get_space_coords(cur_x, cur_y, &piece_direction, 1);

                    if let Ok(one_space_ahead) = one_space_ahead_res {
                        possible_moves.push(MoveOption {
                            move_position: one_space_ahead,
                            take_position: None,
                            castling_move: None,
                        });
                    }
                }
                invalid_distance => {
                    panic!(
                        "A pawn found a piece past the distance it requested a scan for (pawns scan 2 spaces ahead, and found a piece {} spaces away)",
                        invalid_distance
                    );
                }
            }
        }
        None => {
            let maximum_forward_move_distance = match has_moved {
                true => 1,
                false => 2,
            };

            for distance in 1..=maximum_forward_move_distance {
                let space_ahead_res =
                    board.get_space_coords(cur_x, cur_y, &piece_direction, distance);

                if let Ok(space_ahead) = space_ahead_res {
                    possible_moves.push(MoveOption {
                        move_position: space_ahead,
                        take_position: None,
                        castling_move: None,
                    });
                }
            }
        }
    }

    //// Piece taking moves

    let clockwise_take_direction = piece_direction.clockwise();
    let anticlockwise_take_direction = piece_direction.anti_clockwise();

    let en_passant_clockwise_take_direction = clockwise_take_direction.clockwise();
    let en_passant_anticlockwise_take_direction = anticlockwise_take_direction.anti_clockwise();

    let clockwise_take_piece =
        board.scan_direction(cur_x, cur_y, &clockwise_take_direction, Some(1));
    let anticlockwise_take_piece =
        board.scan_direction(cur_x, cur_y, &anticlockwise_take_direction, Some(1));

    let en_passant_clockwise_take_piece =
        board.scan_direction(cur_x, cur_y, &en_passant_clockwise_take_direction, Some(1));
    let en_passant_anticlockwise_take_piece = board.scan_direction(
        cur_x,
        cur_y,
        &en_passant_anticlockwise_take_direction,
        Some(1),
    );

    let clockwise_take_space_res =
        board.get_space_coords(cur_x, cur_y, &clockwise_take_direction, 1);
    let anticlockwise_take_space_res =
        board.get_space_coords(cur_x, cur_y, &anticlockwise_take_direction, 1);

    if let Some((piece, piece_distance)) = clockwise_take_piece
        && piece.owner() != owner
        && let Ok(clockwise_take_space) = &clockwise_take_space_res
    {
        possible_moves.push(MoveOption {
            move_position: clockwise_take_space.clone(),
            take_position: Some(clockwise_take_space.clone()),
            castling_move: None,
        });
    }

    if let Some((piece, piece_distance)) = anticlockwise_take_piece
        && piece.owner() != owner
        && let Ok(anticlockwise_take_space) = &anticlockwise_take_space_res
    {
        possible_moves.push(MoveOption {
            move_position: anticlockwise_take_space.clone(),
            take_position: Some(anticlockwise_take_space.clone()),
            castling_move: None,
        });
    }

    //// En Passant
    //// Because of how pawns move, no guards should be required for classical chess rules when checking for takes and en passant -
    //// A piece vulnerable to en passant cannot give time for a piece to be directly behind it.
    if let Some((opposing_piece, piece_distance)) = en_passant_clockwise_take_piece
                    && opposing_piece.owner() != owner
                // && *piece.is_vulnerable_to_en_passant()
                    && let ChessPiece::Pawn {
                        has_moved: _,
                        vulnerable_to_en_passant,
                        owner: _,
                    } = opposing_piece
    {
        // The piece being vulnerable to an en passant implies it moved through the space on the last turn,
        // so it does not need to be checked for piece presence (as there cannot be another turn where a piece takes that spot)
        if *vulnerable_to_en_passant
            && let Ok(clockwise_take_space) = clockwise_take_space_res
            && let Ok(en_passant_clockwise_take_space) = board.get_space_coords(
                cur_x,
                cur_y,
                &en_passant_clockwise_take_direction,
                piece_distance,
            )
        {
            possible_moves.push(MoveOption {
                move_position: clockwise_take_space.clone(),
                take_position: Some(en_passant_clockwise_take_space),
                castling_move: None,
            });
        }
    }

    if let Some((opposing_piece, piece_distance)) = en_passant_anticlockwise_take_piece
        && opposing_piece.owner() != owner
        && let ChessPiece::Pawn {
            has_moved: _,
            vulnerable_to_en_passant,
            owner: _,
        } = opposing_piece
    {
        // The piece being vulnerable to an en passant implies it moved through the space on the last turn,
        // so it does not need to be checked for piece presence (as there cannot be another turn where a piece takes that spot)
        if *vulnerable_to_en_passant
            && let Ok(anticlockwise_take_space) = anticlockwise_take_space_res
            && let Ok(en_passant_anticlockwise_take_space) = board.get_space_coords(
                cur_x,
                cur_y,
                &en_passant_anticlockwise_take_direction,
                piece_distance,
            )
        {
            possible_moves.push(MoveOption {
                move_position: anticlockwise_take_space.clone(),
                take_position: Some(en_passant_anticlockwise_take_space),
                castling_move: None,
            });
        }
    }

    possible_moves
}
