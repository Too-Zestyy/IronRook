use crate::chess::{
    board::{BoardCoordinate, ChessBoardPieceRequests, ClassicChessBoard},
    pieces::abstract_piece::{ChessPieceActions, MoveOption},
    player::{CompassDirection, CompassDirectionActions, Player},
};

pub struct Pawn {
    pub has_moved: bool, // Used to verify whether the pawn can move 2 spaces forward
    pub vulnerable_to_en_passant: bool, // Set to true if the pawn decided to move 2 squares on the previous turn
    pub owner: Player,
}

impl ChessPieceActions for Pawn {
    // TODO
    fn move_options(
        &self,
        cur_x: BoardCoordinate,
        cur_y: BoardCoordinate,
        cur_board: &ClassicChessBoard,
    ) -> Vec<MoveOption> {
        let mut possible_moves = Vec::new();

        let piece_direction: CompassDirection = self.owner().into();

        let forward_scan_result = cur_board.scan_direction(cur_x, cur_y, &piece_direction, Some(2));

        //// Standard forward moves
        match forward_scan_result {
            Some(res) => {
                let (_found_piece, piece_distance) = res;

                match piece_distance {
                    1 => {}
                    2 => {
                        let one_space_ahead_res =
                            cur_board.get_space_coords(cur_x, cur_y, &piece_direction, 1);

                        if let Ok(one_space_ahead) = one_space_ahead_res {
                            possible_moves.push(MoveOption {
                                move_position: one_space_ahead,
                                take_position: None,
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
                let maximum_forward_move_distance = match self.has_moved {
                    true => 1,
                    false => 2,
                };

                for distance in 1..=maximum_forward_move_distance {
                    let space_ahead_res =
                        cur_board.get_space_coords(cur_x, cur_y, &piece_direction, distance);

                    if let Ok(space_ahead) = space_ahead_res {
                        possible_moves.push(MoveOption {
                            move_position: space_ahead,
                            take_position: None,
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
            cur_board.scan_direction(cur_x, cur_y, &clockwise_take_direction, Some(1));
        let anticlockwise_take_piece =
            cur_board.scan_direction(cur_x, cur_y, &anticlockwise_take_direction, Some(1));

        let en_passant_clockwise_take_piece =
            cur_board.scan_direction(cur_x, cur_y, &en_passant_clockwise_take_direction, Some(1));
        let en_passant_anticlockwise_take_piece = cur_board.scan_direction(
            cur_x,
            cur_y,
            &en_passant_anticlockwise_take_direction,
            Some(1),
        );

        let clockwise_take_space_res =
            cur_board.get_space_coords(cur_x, cur_y, &clockwise_take_direction, 1);
        let anticlockwise_take_space_res =
            cur_board.get_space_coords(cur_x, cur_y, &anticlockwise_take_direction, 1);

        if let Some((piece, piece_distance)) = clockwise_take_piece
            && piece.owner() != self.owner()
            && let Ok(clockwise_take_space) = &clockwise_take_space_res
        {
            possible_moves.push(MoveOption {
                move_position: clockwise_take_space.clone(),
                take_position: Some(clockwise_take_space.clone()),
            });
        }

        if let Some((piece, piece_distance)) = anticlockwise_take_piece
            && piece.owner() != self.owner()
            && let Ok(anticlockwise_take_space) = &anticlockwise_take_space_res
        {
            possible_moves.push(MoveOption {
                move_position: anticlockwise_take_space.clone(),
                take_position: Some(anticlockwise_take_space.clone()),
            });
        }

        //// En Passant
        //// Because of how pawns move, no guards should be required for classical chess rules when checking for takes and en passant -
        //// A piece vulnerable to en passant cannot give time for a piece to be directly behind it.
        if let Some((piece, piece_distance)) = en_passant_clockwise_take_piece
            && piece.owner() != self.owner()
            && *piece.is_vulnerable_to_en_passant()
        {
            // The piece being vulnerable to an en passant implies it moved through the space on the last turn,
            // so it does not need to be checked for piece presence (as there cannot be another turn where a piece takes that spot)
            if let Ok(clockwise_take_space) = clockwise_take_space_res
                && let Ok(en_passant_clockwise_take_space) = cur_board.get_space_coords(
                    cur_x,
                    cur_y,
                    &en_passant_clockwise_take_direction,
                    piece_distance,
                )
            {
                possible_moves.push(MoveOption {
                    move_position: clockwise_take_space.clone(),
                    take_position: Some(en_passant_clockwise_take_space),
                });
            }
        }

        if let Some((piece, piece_distance)) = en_passant_anticlockwise_take_piece
            && piece.owner() != self.owner()
            && *piece.is_vulnerable_to_en_passant()
        {
            // The piece being vulnerable to an en passant implies it moved through the space on the last turn,
            // so it does not need to be checked for piece presence (as there cannot be another turn where a piece takes that spot)
            if let Ok(anticlockwise_take_space) = anticlockwise_take_space_res
                && let Ok(en_passant_anticlockwise_take_space) = cur_board.get_space_coords(
                    cur_x,
                    cur_y,
                    &en_passant_anticlockwise_take_direction,
                    piece_distance,
                )
            {
                possible_moves.push(MoveOption {
                    move_position: anticlockwise_take_space.clone(),
                    take_position: Some(en_passant_anticlockwise_take_space),
                });
            }
        }

        possible_moves
    }

    fn owner(&self) -> &Player {
        &self.owner
    }

    fn is_vulnerable_to_en_passant(&self) -> &bool {
        &self.vulnerable_to_en_passant
    }

    fn can_castle(&self) -> &bool {
        &false
    }

    fn string_piece_type(&self) -> &'static str {
        "p"
    }
}

#[cfg(test)]
mod tests {
    use crate::chess::{
        self,
        board::{BoardSpaceCoordinates, ChessBoardActions},
    };

    use super::*;

    #[test]
    fn test_pawn_movement_with_previous_move() -> Result<(), String> {
        let mut board = chess::board::ClassicChessBoard::default();

        board.spaces[0][7] = Some(Box::new(Pawn {
            has_moved: true,
            vulnerable_to_en_passant: false,
            owner: Player::One,
        }));

        let expected_moves = vec![MoveOption {
            move_position: BoardSpaceCoordinates { x: 0, y: 6 },
            take_position: None,
        }];

        let actual_moves = board.get_move_options(0, 7);

        match actual_moves {
            Some(actual_moves) => assert_eq!(
                expected_moves, actual_moves,
                "Did not get expected moves for a pawn on a clear board that has previously moved"
            ),
            None => {
                panic!("No moves were output for a pawn on a clear board that has previously moved")
            }
        }

        Ok(())
    }

    #[test]
    fn test_pawn_movement_without_previous_move() -> Result<(), String> {
        let mut board = chess::board::ClassicChessBoard::default();

        board.spaces[0][7] = Some(Box::new(Pawn {
            has_moved: false,
            vulnerable_to_en_passant: false,
            owner: Player::One,
        }));

        let expected_moves = vec![
            MoveOption {
                move_position: BoardSpaceCoordinates { x: 0, y: 6 },
                take_position: None,
            },
            MoveOption {
                move_position: BoardSpaceCoordinates { x: 0, y: 5 },
                take_position: None,
            },
        ];

        let actual_moves = board.get_move_options(0, 7);

        match actual_moves {
            Some(actual_moves) => assert_eq!(
                expected_moves, actual_moves,
                "Did not get expected moves for a pawn on a clear board that has not previously moved"
            ),
            None => {
                panic!(
                    "No moves were output for a pawn on a clear board that has not previously moved"
                )
            }
        }

        Ok(())
    }

    mod takes {
        use super::*;

        struct TakeTestData {
            pub source_piece_location: BoardSpaceCoordinates,
            pub single_move_forward_location: BoardSpaceCoordinates,
            pub double_move_forward_location: BoardSpaceCoordinates,
            pub take_piece_location: BoardSpaceCoordinates,
            pub en_passant_piece_location: BoardSpaceCoordinates,
        }

        macro_rules! single_side_take_tests {
            ($($name:ident: $value:expr,)*) => {$(
                mod $name {
                    use super::*;

                    #[test]
                    fn test_pawn_take_with_previous_move() -> Result<(), String> {
                        let test_data = $value;

                        let mut board = chess::board::ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        }));

                        board.spaces[test_data.take_piece_location.x][test_data.take_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::Two,
                        }));

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.take_piece_location.x, y: test_data.take_piece_location.y },
                                take_position: Some(BoardSpaceCoordinates { x: test_data.take_piece_location.x, y: test_data.take_piece_location.y }),
                            },
                        ];

                        let actual_moves = board.get_move_options(test_data.source_piece_location.x, test_data.source_piece_location.y);

                        match actual_moves {
                            Some(actual_moves) => assert_eq!(
                                expected_moves, actual_moves,
                                "Did not get expected moves for a pawn that has previously moved with a take available"
                            ),
                            None => {
                                panic!(
                                    "No moves were output for a pawn that has previously moved with a take available"
                                )
                            }
                        }

                        Ok(())
                    }

                    #[test]
                    fn test_pawn_cannot_take_friendly_piece_with_previous_move() -> Result<(), String>
                    {
                        let test_data = $value;
                        let mut board = chess::board::ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        }));

                        board.spaces[test_data.take_piece_location.x][test_data.take_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        }));

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                            },
                        ];

                        let actual_moves = board.get_move_options(test_data.source_piece_location.x, test_data.source_piece_location.y);

                        match actual_moves {
                            Some(actual_moves) => assert_eq!(
                                expected_moves, actual_moves,
                                "Did not get expected moves for a pawn that has previously moved with a friendly piece on the standard take position"
                            ),
                            None => {
                                panic!(
                                    "No moves were output for a pawn that has previously moved with a friendly piece on the standard take position"
                                )
                            }
                        }

                        Ok(())
                    }

                    #[test]
                    fn test_pawn_take_without_previous_move() -> Result<(), String> {
                        let test_data = $value;

                        let mut board = chess::board::ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        }));

                        board.spaces[test_data.take_piece_location.x][test_data.take_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::Two,
                        }));

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.double_move_forward_location.x, y: test_data.double_move_forward_location.y },
                                take_position: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.take_piece_location.x, y: test_data.take_piece_location.y },
                                take_position: Some(BoardSpaceCoordinates { x: test_data.take_piece_location.x, y: test_data.take_piece_location.y }),
                            },
                        ];

                        let actual_moves = board.get_move_options(test_data.source_piece_location.x, test_data.source_piece_location.y);

                        match actual_moves {
                            Some(actual_moves) => assert_eq!(
                                expected_moves, actual_moves,
                                "Did not get expected moves for a pawn that has not previously moved with a take available"
                            ),
                            None => {
                                panic!(
                                    "No moves were output for a pawn that has not previously moved with a take available"
                                )
                            }
                        }

                        Ok(())
                    }

                    #[test]
                    fn test_pawn_cannot_take_friendly_piece_without_previous_move() -> Result<(), String>
                    {
                        let test_data = $value;
                        let mut board = chess::board::ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        }));

                        board.spaces[test_data.take_piece_location.x][test_data.take_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        }));

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.double_move_forward_location.x, y: test_data.double_move_forward_location.y },
                                take_position: None,
                            },
                        ];

                        let actual_moves = board.get_move_options(test_data.source_piece_location.x, test_data.source_piece_location.y);

                        match actual_moves {
                            Some(actual_moves) => assert_eq!(
                                expected_moves, actual_moves,
                                "Did not get expected moves for a pawn that has not previously moved with a friendly piece on the standard take position"
                            ),
                            None => {
                                panic!(
                                    "No moves were output for a pawn that has not previously moved with a friendly piece on the standard take position"
                                )
                            }
                        }

                        Ok(())
                    }

                    #[test]
                    fn test_pawn_en_passant_with_previous_move() -> Result<(), String> {
                        let test_data = $value;

                        let mut board = chess::board::ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        }));

                        board.spaces[test_data.en_passant_piece_location.x][test_data.en_passant_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: true,
                            owner: Player::Two,
                        }));

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.take_piece_location.x, y: test_data.take_piece_location.y },
                                take_position: Some(BoardSpaceCoordinates { x: test_data.en_passant_piece_location.x, y: test_data.en_passant_piece_location.y }),
                            },
                        ];

                        let actual_moves = board.get_move_options(test_data.source_piece_location.x, test_data.source_piece_location.y);

                        match actual_moves {
                            Some(actual_moves) => assert_eq!(
                                expected_moves, actual_moves,
                                "Did not get expected moves for a pawn that has not previously moved with an en passant available"
                            ),
                            None => {
                                panic!(
                                    "No moves were output for a pawn that has not previously moved with a en passant available"
                                )
                            }
                        }

                        Ok(())
                    }

                    #[test]
                    fn test_pawn_cannot_en_passant_a_non_vulnerable_piece_with_previous_move() -> Result<(), String> {
                        let test_data = $value;

                        let mut board = chess::board::ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        }));

                        board.spaces[test_data.en_passant_piece_location.x][test_data.en_passant_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: false,
                            owner: Player::Two,
                        }));

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                            },
                        ];

                        let actual_moves = board.get_move_options(test_data.source_piece_location.x, test_data.source_piece_location.y);

                        match actual_moves {
                            Some(actual_moves) => assert_eq!(
                                expected_moves, actual_moves,
                                "Did not get expected moves for a pawn that has not previously moved with an en passant unavailable"
                            ),
                            None => {
                                panic!(
                                    "No moves were output for a pawn that has not previously moved with a en passant unavailable"
                                )
                            }
                        }

                        Ok(())
                    }

                    #[test]
                    fn test_pawn_cannot_en_passant_a_friendly_piece_with_previous_move() -> Result<(), String> {
                        let test_data = $value;

                        let mut board = chess::board::ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        }));

                        board.spaces[test_data.en_passant_piece_location.x][test_data.en_passant_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: true,
                            owner: Player::One,
                        }));

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                            },
                        ];

                        let actual_moves = board.get_move_options(test_data.source_piece_location.x, test_data.source_piece_location.y);

                        match actual_moves {
                            Some(actual_moves) => assert_eq!(
                                expected_moves, actual_moves,
                                "Did not get expected moves for a pawn that has not previously moved with a vulnerable friendly piece on the en passant position"
                            ),
                            None => {
                                panic!(
                                    "No moves were output for a pawn that has not previously moved with a vulnerable friendly piece on the en passant position"
                                )
                            }
                        }

                        Ok(())
                    }

                    #[test]
                    fn test_pawn_en_passant_without_previous_move() -> Result<(), String> {
                        let test_data = $value;

                        let mut board = chess::board::ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        }));

                        board.spaces[test_data.en_passant_piece_location.x][test_data.en_passant_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: true,
                            owner: Player::Two,
                        }));

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.double_move_forward_location.x, y: test_data.double_move_forward_location.y },
                                take_position: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.take_piece_location.x, y: test_data.take_piece_location.y },
                                take_position: Some(BoardSpaceCoordinates { x: test_data.en_passant_piece_location.x, y: test_data.en_passant_piece_location.y }),
                            },
                        ];

                        let actual_moves = board.get_move_options(test_data.source_piece_location.x, test_data.source_piece_location.y);

                        match actual_moves {
                            Some(actual_moves) => assert_eq!(
                                expected_moves, actual_moves,
                                "Did not get expected moves for a pawn that has not previously moved with an en passant available"
                            ),
                            None => {
                                panic!(
                                    "No moves were output for a pawn that has not previously moved with a en passant available"
                                )
                            }
                        }

                        Ok(())
                    }

                    #[test]
                    fn test_pawn_cannot_en_passant_a_non_vulnerable_piece_without_previous_move() -> Result<(), String> {
                        let test_data = $value;

                        let mut board = chess::board::ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        }));

                        board.spaces[test_data.en_passant_piece_location.x][test_data.en_passant_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: false,
                            owner: Player::Two,
                        }));

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.double_move_forward_location.x, y: test_data.double_move_forward_location.y },
                                take_position: None,
                            },
                        ];

                        let actual_moves = board.get_move_options(test_data.source_piece_location.x, test_data.source_piece_location.y);

                        match actual_moves {
                            Some(actual_moves) => assert_eq!(
                                expected_moves, actual_moves,
                                "Did not get expected moves for a pawn that has not previously moved with an en passant unavailable"
                            ),
                            None => {
                                panic!(
                                    "No moves were output for a pawn that has not previously moved with a en passant unavailable"
                                )
                            }
                        }

                        Ok(())
                    }

                    #[test]
                    fn test_pawn_cannot_en_passant_a_friendly_piece_without_previous_move() -> Result<(), String> {
                        let test_data = $value;

                        let mut board = chess::board::ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        }));

                        board.spaces[test_data.en_passant_piece_location.x][test_data.en_passant_piece_location.y] = Some(Box::new(Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: true,
                            owner: Player::One,
                        }));

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.double_move_forward_location.x, y: test_data.double_move_forward_location.y },
                                take_position: None,
                            },
                        ];

                        let actual_moves = board.get_move_options(test_data.source_piece_location.x, test_data.source_piece_location.y);

                        match actual_moves {
                            Some(actual_moves) => assert_eq!(
                                expected_moves, actual_moves,
                                "Did not get expected moves for a pawn that has not previously moved with a vulnerable friendly piece on the en passant position"
                            ),
                            None => {
                                panic!(
                                    "No moves were output for a pawn that has not previously moved with a vulnerable friendly piece on the en passant position"
                                )
                            }
                        }

                        Ok(())
                    }
                }
            )*};
        }

        single_side_take_tests! {
                clockwise: TakeTestData {
                    source_piece_location: BoardSpaceCoordinates {
                        x: 0,
                        y: 7,
                    },
                    single_move_forward_location: BoardSpaceCoordinates {
                        x: 0,
                        y: 6,
                    },
                    double_move_forward_location: BoardSpaceCoordinates {
                        x: 0,
                        y: 5,
                    },
                    take_piece_location: BoardSpaceCoordinates {
                        x: 1,
                        y: 6,
                    },
                    en_passant_piece_location: BoardSpaceCoordinates {
                        x: 1,
                        y: 7,
                    }
                },
                anti_clockwise: TakeTestData {
                    source_piece_location: BoardSpaceCoordinates {
                        x: 1,
                        y: 7,
                    },
                    single_move_forward_location: BoardSpaceCoordinates {
                        x: 1,
                        y: 6,
                    },
                    double_move_forward_location: BoardSpaceCoordinates {
                        x: 1,
                        y: 5,
                    },
                    take_piece_location: BoardSpaceCoordinates {
                        x: 0,
                        y: 6,
                    },
                    en_passant_piece_location: BoardSpaceCoordinates {
                        x: 0,
                        y: 7,
                    }
                },
        }

        // TODO: Add cases for takes on both sides being (un)available at the same time
    }
}
