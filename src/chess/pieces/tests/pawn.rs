#[cfg(test)]
mod tests {
    use crate::chess::{
        self,
        board::{
            BoardSpaceCoordinates, ChessBoardEnumPieceActions, ChessBoardPieceRequests,
            ClassicChessBoard,
        },
        pieces::{abstract_piece::MoveOption, piece_types::ChessPiece},
        player::Player,
    };

    use super::*;

    #[test]
    fn test_pawn_movement_with_previous_move() -> Result<(), String> {
        let mut board = ClassicChessBoard::default();

        board.spaces[0][7] = Some(ChessPiece::Pawn {
            has_moved: true,
            vulnerable_to_en_passant: false,
            owner: Player::One,
        });

        let expected_moves = vec![MoveOption {
            move_position: BoardSpaceCoordinates { x: 0, y: 6 },
            take_position: None,
            castling_move: None,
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
        let mut board = ClassicChessBoard::default();

        board.spaces[0][7] = Some(ChessPiece::Pawn {
            has_moved: false,
            vulnerable_to_en_passant: false,
            owner: Player::One,
        });

        let expected_moves = vec![
            MoveOption {
                move_position: BoardSpaceCoordinates { x: 0, y: 6 },
                take_position: None,
                castling_move: None,
            },
            MoveOption {
                move_position: BoardSpaceCoordinates { x: 0, y: 5 },
                take_position: None,
                castling_move: None,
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

                        let mut board = ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        });

                        board.spaces[test_data.take_piece_location.x][test_data.take_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::Two,
                        });

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                                castling_move: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.take_piece_location.x, y: test_data.take_piece_location.y },
                                take_position: Some(BoardSpaceCoordinates { x: test_data.take_piece_location.x, y: test_data.take_piece_location.y }),
                                castling_move: None,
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
                        let mut board = ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        });

                        board.spaces[test_data.take_piece_location.x][test_data.take_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        });

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                                castling_move: None,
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

                        let mut board = ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        });

                        board.spaces[test_data.take_piece_location.x][test_data.take_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::Two,
                        });

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                                castling_move: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.double_move_forward_location.x, y: test_data.double_move_forward_location.y },
                                take_position: None,
                                castling_move: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.take_piece_location.x, y: test_data.take_piece_location.y },
                                take_position: Some(BoardSpaceCoordinates { x: test_data.take_piece_location.x, y: test_data.take_piece_location.y }),
                                castling_move: None,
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
                        let mut board = ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        });

                        board.spaces[test_data.take_piece_location.x][test_data.take_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        });

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                                castling_move: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.double_move_forward_location.x, y: test_data.double_move_forward_location.y },
                                take_position: None,
                                castling_move: None,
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

                        let mut board = ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        });

                        board.spaces[test_data.en_passant_piece_location.x][test_data.en_passant_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: true,
                            owner: Player::Two,
                        });

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                                castling_move: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.take_piece_location.x, y: test_data.take_piece_location.y },
                                take_position: Some(BoardSpaceCoordinates { x: test_data.en_passant_piece_location.x, y: test_data.en_passant_piece_location.y }),
                                castling_move: None,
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

                        let mut board = ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        });

                        board.spaces[test_data.en_passant_piece_location.x][test_data.en_passant_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: false,
                            owner: Player::Two,
                        });

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                                castling_move: None,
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

                        let mut board = ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        });

                        board.spaces[test_data.en_passant_piece_location.x][test_data.en_passant_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: true,
                            owner: Player::One,
                        });

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                                castling_move: None,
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

                        let mut board = ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        });

                        board.spaces[test_data.en_passant_piece_location.x][test_data.en_passant_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: true,
                            owner: Player::Two,
                        });

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                                castling_move: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.double_move_forward_location.x, y: test_data.double_move_forward_location.y },
                                take_position: None,
                                castling_move: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.take_piece_location.x, y: test_data.take_piece_location.y },
                                take_position: Some(BoardSpaceCoordinates { x: test_data.en_passant_piece_location.x, y: test_data.en_passant_piece_location.y }),
                                castling_move: None,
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

                        let mut board = ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        });

                        board.spaces[test_data.en_passant_piece_location.x][test_data.en_passant_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: false,
                            owner: Player::Two,
                        });

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                                castling_move: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.double_move_forward_location.x, y: test_data.double_move_forward_location.y },
                                take_position: None,
                                castling_move: None,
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

                        let mut board = ClassicChessBoard::default();

                        board.spaces[test_data.source_piece_location.x][test_data.source_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: false,
                            vulnerable_to_en_passant: false,
                            owner: Player::One,
                        });

                        board.spaces[test_data.en_passant_piece_location.x][test_data.en_passant_piece_location.y] = Some(ChessPiece::Pawn {
                            has_moved: true,
                            vulnerable_to_en_passant: true,
                            owner: Player::One,
                        });

                        let expected_moves = vec![
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.single_move_forward_location.x, y: test_data.single_move_forward_location.y },
                                take_position: None,
                                castling_move: None,
                            },
                            MoveOption {
                                move_position: BoardSpaceCoordinates { x: test_data.double_move_forward_location.x, y: test_data.double_move_forward_location.y },
                                take_position: None,
                                castling_move: None,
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
