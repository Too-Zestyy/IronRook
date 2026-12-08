use std::cmp::min;

use crate::chess::{
    board::UnavailableSpaceReason::OutOfBounds,
    pieces::{
        abstract_piece::{ChessPieceEnumActions, MoveOption},
        piece_types::ChessPiece,
    },
    player::{CompassDirection, Player},
};

#[derive(Default)]
pub struct ClassicChessBoard {
    pub spaces: [[Option<ChessPiece>; 8]; 8],
}

pub type BoardCoordinate = usize;

#[derive(Debug, PartialEq, Clone)]
pub struct BoardSpaceCoordinates {
    pub x: BoardCoordinate,
    pub y: BoardCoordinate,
}

pub trait BoardSpaceComparisons {
    fn distance_to_space(to: &BoardSpaceCoordinates) -> BoardCoordinate;
}

impl BoardSpaceComparisons for BoardSpaceCoordinates {
    fn distance_to_space(to: &BoardSpaceCoordinates) -> BoardCoordinate {
        todo!()
        // How are diagonals handled here? (Bishops move one space at a time, but knights should be moving 3 spaces)
    }
}

// #[derive(Default)]

// TODO: Use for enum pieces board
// impl std::fmt::Display for ClassicChessBoard {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         for y in 0..self.spaces.len() {
//             f.write_str("\n")?;
//             for x in 0..self.spaces[y].len() {
//                 match &self.spaces[x][y] {
//                     Some(piece) => f.write_fmt(format_args!("{}", piece))?,
//                     None => f.write_str(" N ")?,
//                 }
//             }
//         }

//         f.write_str("\n\x1fThis is the print for a classic chess board!")
//     }
// }

#[derive(Debug)]
pub enum UnavailableSpaceReason {
    PieceOnSpace,
    OutOfBounds,
}

// TODO: Add function to check if position is threatened (for use by king)
pub trait ChessBoardPieceRequests {
    //. Scans in a direction from a set of specified coordinates, returning the piece found and distance from the source if any.
    fn scan_direction(
        &self,
        from_x: BoardCoordinate,
        from_y: BoardCoordinate,
        direction: &CompassDirection,
        range: Option<BoardCoordinate>,
    ) -> Option<(&ChessPiece, BoardCoordinate)>;

    /// Returns the coords `distance` away from the specified coords in the specified `direction`,
    /// if the space is available on the board.
    fn get_space_coords(
        &self,
        from_x: BoardCoordinate,
        from_y: BoardCoordinate,
        direction: &CompassDirection,
        distance: BoardCoordinate,
    ) -> Result<BoardSpaceCoordinates, UnavailableSpaceReason>;

    /// Checks if any opposing pieces can threaten/take a space on the board - used by the king
    fn space_is_threatened(
        &self,
        x: BoardCoordinate,
        y: BoardCoordinate,
        for_player: Player,
    ) -> bool;
}

impl ChessBoardPieceRequests for ClassicChessBoard {
    fn scan_direction(
        &self,
        from_x: BoardCoordinate,
        from_y: BoardCoordinate,
        direction: &CompassDirection,
        range: Option<BoardCoordinate>,
    ) -> Option<(&ChessPiece, BoardCoordinate)> {
        match range {
            Some(range) => {
                for distance in 1..range + 1 {
                    let space_coords = self.get_space_coords(from_x, from_y, &direction, distance);

                    match space_coords {
                        Ok(coords) => {
                            match &self.spaces[coords.x][coords.y] {
                                //                 Some(piece) => return Some(piece),
                                //                 None => continue,
                                //             }
                                Some(piece) => return Some((piece, distance)),
                                None => continue,
                            }
                        }
                        Err(err) => match err {
                            UnavailableSpaceReason::PieceOnSpace => {
                                panic!("`get_space_coords` should never evaluate piece presence")
                            }
                            OutOfBounds => {
                                return None;
                            }
                        },
                    }
                }
                None
            }
            None => {
                let mut distance = 1;
                loop {
                    let space_coords = self.get_space_coords(from_x, from_y, &direction, distance);

                    match space_coords {
                        Ok(coords) => {
                            match &self.spaces[coords.x][coords.y] {
                                //                 Some(piece) => return Some(piece),
                                //                 None => continue,
                                //             }
                                Some(piece) => return Some((piece, distance)),
                                None => distance += 1,
                            }
                        }
                        Err(err) => match err {
                            UnavailableSpaceReason::PieceOnSpace => {
                                panic!("`get_space_coords` should never evaluate piece presence")
                            }
                            OutOfBounds => return None,
                        },
                    }
                }
            }
        }
    }

    fn get_space_coords(
        &self,
        from_x: BoardCoordinate,
        from_y: BoardCoordinate,
        direction: &CompassDirection,
        distance: BoardCoordinate,
    ) -> Result<BoardSpaceCoordinates, UnavailableSpaceReason> {
        let target_x: BoardCoordinate = match direction {
            CompassDirection::North | CompassDirection::South => from_x,
            CompassDirection::NorthEast | CompassDirection::East | CompassDirection::SouthEast => {
                let expected_x = from_x + distance;
                match expected_x >= self.spaces.len() {
                    true => return Err(OutOfBounds),
                    false => expected_x,
                }
            }
            CompassDirection::NorthWest | CompassDirection::West | CompassDirection::SouthWest => {
                match distance > from_x {
                    true => return Err(OutOfBounds),
                    false => from_x - distance,
                }
            }
        };

        let target_y: BoardCoordinate = match direction {
            CompassDirection::East | CompassDirection::West => from_y,
            CompassDirection::SouthWest | CompassDirection::South | CompassDirection::SouthEast => {
                let expected_y = from_y + distance;
                match expected_y >= self.spaces[target_x].len() {
                    true => return Err(OutOfBounds),
                    false => expected_y,
                }
            }
            CompassDirection::NorthWest | CompassDirection::North | CompassDirection::NorthEast => {
                match distance > from_y {
                    true => return Err(OutOfBounds),
                    false => from_y - distance,
                }
            }
        };

        Ok(BoardSpaceCoordinates {
            x: target_x,
            y: target_y,
        })
    }

    fn space_is_threatened(
        &self,
        x: BoardCoordinate,
        y: BoardCoordinate,
        for_player: Player,
    ) -> bool {
        todo!()
    }
}

pub trait ChessBoardEnumPieceActions {
    fn get_piece(&self, x: BoardCoordinate, y: BoardCoordinate) -> &Option<ChessPiece>;
    fn get_piece_mut(&mut self, x: BoardCoordinate, y: BoardCoordinate) -> &mut Option<ChessPiece>;
    fn piece_owner(&self, x: BoardCoordinate, y: BoardCoordinate) -> Option<&Player>;
    fn get_move_options(&self, x: BoardCoordinate, y: BoardCoordinate) -> Option<Vec<MoveOption>>;
    // fn get_piece_actions(&mut self, x: BoardCoordinate, y: BoardCoordinate) -> Vec<MoveOption>;
}

impl ChessBoardEnumPieceActions for ClassicChessBoard {
    fn get_piece(&self, x: BoardCoordinate, y: BoardCoordinate) -> &Option<ChessPiece> {
        &self.spaces[x][y]
    }

    fn get_piece_mut(&mut self, x: BoardCoordinate, y: BoardCoordinate) -> &mut Option<ChessPiece> {
        &mut self.spaces[x][y]
    }

    fn get_move_options(&self, x: BoardCoordinate, y: BoardCoordinate) -> Option<Vec<MoveOption>> {
        self.spaces[x][y]
            .as_ref()
            .map(|piece| piece.move_options(x, y, self))
    }

    fn piece_owner(&self, x: BoardCoordinate, y: BoardCoordinate) -> Option<&Player> {
        match &self.spaces[x][y] {
            Some(piece) => Some(piece.owner()),
            None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chess::{self, player::Player};

    fn setup_empty_board() -> ClassicChessBoard {
        chess::board::ClassicChessBoard::default()
    }

    mod get_space_coords {
        // TODO: Add unit tests for `get_space_coords`
        use super::*;

        /// Builds tests ensuring `get_space_coords` behaves as expected both for in and out-of-bounds coordinate requests.
        ///
        /// The macro takes:
        /// - A direction to test
        /// - Valid source coordinate to step one space from
        /// - Invalid coordinate(s) to use for out-of bounds testing
        /// - The expected polarity of the direction on each axis (1 for positive, -1 for negative, 0 for no movement)
        /// - A distance that is exactly long enough to make all invalid coordinates reach an out-of-bounds state
        macro_rules! get_space_coords_tests {
            ($($name:ident: $value:expr,)*) => {$(
                mod $name {
                    use super::*;

                    #[test]
                    fn test_single_coord_movement() -> Result<(), String> {
                        let (direction, start_coords, _, x_move_sign, y_move_sign, _) = $value;

                        let board = setup_empty_board();

                        let expected_coords = BoardSpaceCoordinates{
                            x: match x_move_sign {
                                1 => start_coords.0 + 1,
                                0 => start_coords.0,
                                -1 => start_coords.0 - 1,
                                _ => panic!("Test configured incorrectly - invalid X coord sign value passed (got {} when value must be 1, 0 or -1)", x_move_sign)
                            },
                            y: match y_move_sign {
                                1 => start_coords.1 + 1,
                                0 => start_coords.1,
                                -1 => start_coords.1 - 1,
                                _ => panic!("Test configured incorrectly - invalid Y coord sign value passed (got {} when value must be 1, 0 or -1)", y_move_sign)
                            }
                        };

                        let new_coords = board.get_space_coords(start_coords.0, start_coords.1, &direction, 1);
                        match new_coords {
                            Ok(new_coords) => {
                                assert_eq!(
                                    expected_coords,
                                    new_coords,
                                    "Moving north 1 space did not alter coordinates as expected (expected {:?}, got {:?})",
                                    expected_coords,
                                    new_coords
                                )
                            }
                            Err(_) => panic!(
                                "Expected valid coordinate movement resulted in an unavailable space error"
                            ),
                        }
                        Ok(())
                    }

                    #[test]
                    fn test_excessive_distance_throws_error() -> Result<(), String> {
                        let (direction, _, invalid_coord_sets, _, _, excessive_distance) = $value;

                        let board = setup_empty_board();

                        let mut failed_coord_sets = Vec::new();

                        for coord_set in invalid_coord_sets {


                            let new_coords = board.get_space_coords(coord_set.0, coord_set.1, &direction, excessive_distance);

                            match new_coords {
                                Ok(_) => {
                                    failed_coord_sets.push(coord_set);
                                    // panic!("Got in bounds coordinate set when distance passed should be out of bounds (got {:?})", new_coords)
                                },
                                Err(err) => {
                                    match err {
                                        chess::board::UnavailableSpaceReason::PieceOnSpace => {
                                            panic!("`get_space_coords` should never evaluate piece presence (got {:?})", err)
                                        },
                                        chess::board::UnavailableSpaceReason::OutOfBounds => {},
                                    }
                                }
                            }
                        }

                        if !failed_coord_sets.is_empty() {
                            panic!("An out of bounds error was not raised when expected for the following coordinate sets: {:?}", failed_coord_sets);
                        }

                        Ok(())
                    }
                }
            )*
        };
        }

        get_space_coords_tests! {
            north: (CompassDirection::North, (3, 3), [(0, 3)], 0, -1, 4),
            north_east: (CompassDirection::NorthEast, (4, 4), [(4, 5), (0, 3)], 1, -1, 4),
            east: (CompassDirection::East, (4, 4), [(4, 0),], 1, 0, 4),
            south_east: (CompassDirection::SouthEast, (4, 4), [(4, 0), (4, 0)], 1, 1, 4),
            south: (CompassDirection::South, (4, 4), [(0, 4),], 0, 1, 4),
            south_west: (CompassDirection::SouthWest, (4, 4), [(8, 4), (3, 0)], -1, 1, 4),
            west: (CompassDirection::West, (3, 3), [(3, 0),], -1, 0, 4),
            north_west: (CompassDirection::NorthWest, (3, 3), [(8, 3), (3, 8)], -1, -1, 4),
        }
    }

    mod scan {
        use super::*;

        /// Builds directional scanning unit tests for a specific scan direction and board configuration.
        ///
        /// This macro builds tests for expected behaviours based on the board configuration and target range
        /// which should *exactly* match the distance that a piece to be found is away from the source,
        /// and another piece directly behind it in the same direction.
        ///
        /// It also tests other cases for the direction, such as a scan on an empty board erroneously returning a piece
        /// or returning a piece that is at the source coordinates of the scan (which shouldn't happen).
        /// These cases use their own board configurations that are not accessible to be changed.
        ///
        /// # Example
        ///
        /// ```
        /// // Builds tests for a scan in the `North` direction, with the piece calling the scan located at `spaces[0][7]`,
        /// // a piece that should be scanned in some cases at `spaces[0][5]`, and another piece
        /// // that should remain unseen at `spaces[0][4]`.
        /// //
        /// // The piece that should be found is 2 spaces away, so the scan range passed to the macro is `2`.
        /// scan_tests! {
        ///     north: (CompassDirection::North, (0, 7), (0, 5), (0, 4), 2),
        /// }
        /// // This sets up a board with pieces for directional scans in the bottom left of the board as shown below where:
        /// //  - Ｓ is the source for the scan
        /// //  - Ｔ is the expected target piece to be returned on a successful scan
        /// //  - Ｎ is a piece that should *not* be seen by the scan
        /// //
        /// // ＸＸＸＸＸＸＸＸ
        /// // ＸＸＸＸＸＸＸＸ
        /// // ＸＸＸＸＸＸＸＸ
        /// // ＸＸＸＸＸＸＸＸ
        /// // ＮＸＸＸＸＸＸＸ
        /// // ＴＸＸＸＸＸＸＸ
        /// // ＸＸＸＸＸＸＸＸ
        /// // ＳＸＸＸＸＸＸＸ
        /// ```
        macro_rules! scan_tests {
        ($($name:ident: $value:expr,)*) => {
        $(
            mod $name {
                use super::*;

                fn setup_scan_board() -> ClassicChessBoard {
                    let (_, scanning_piece_coords, closer_piece_coords, farther_piece_coords, _) = $value;

                    let mut scan_board = chess::board::ClassicChessBoard::default();

                    scan_board.spaces[scanning_piece_coords.0][scanning_piece_coords.1] = Some(ChessPiece::Pawn {
                        has_moved: false,
                        owner: chess::player::Player::One,
                        vulnerable_to_en_passant: false,
                    });

                    scan_board.spaces[closer_piece_coords.0][closer_piece_coords.1] = Some(ChessPiece::Pawn {
                        has_moved: false,
                        owner: chess::player::Player::Two,
                        vulnerable_to_en_passant: false,
                    });
                    scan_board.spaces[farther_piece_coords.0][farther_piece_coords.1] = Some(ChessPiece::Pawn {
                        has_moved: false,
                        owner: chess::player::Player::Three,
                        vulnerable_to_en_passant: false,
                    });

                    scan_board
                }

                #[test]
                fn test_scan_does_not_return_piece_at_scan_source() -> Result<(), String> {
                    let (direction, scanning_piece_coords, _, _, _) = $value;
                    let mut board = setup_empty_board();

                    board.spaces[scanning_piece_coords.0][scanning_piece_coords.1] = Some(ChessPiece::Pawn {
                        has_moved: false,
                        owner: chess::player::Player::One,
                        vulnerable_to_en_passant: false,
                    });

                    assert!(
                        board
                            .scan_direction(scanning_piece_coords.0, scanning_piece_coords.1, &direction, None)
                            .is_none(),
                        "Piece scan found a piece when the only piece on the board is at the scan source coords"
                    );
                    Ok(())
                }

                #[test]
                fn test_scan_with_empty_board() -> Result<(), String> {
                    let (direction, scanning_piece_coords, _, _, _) = $value;
                    let board = setup_empty_board();

                    assert!(
                        board
                            .scan_direction(scanning_piece_coords.0, scanning_piece_coords.1, &direction, None)
                            .is_none(),
                        "Piece scan found a piece when none exist on the board"
                    );
                    Ok(())
                }

                #[test]
                fn test_scan_without_range() -> Result<(), String> {
                    let (direction, scanning_piece_coords, _, _, _) = $value;
                    let board = setup_scan_board();

                    assert!(
                        board
                            .scan_direction(scanning_piece_coords.0, scanning_piece_coords.1, &direction, None)
                            .is_some(),
                        "Piece scan failed to find a piece without a specified range"
                    );
                    Ok(())
                }

                #[test]
                fn test_scan_at_exact_range() -> Result<(), String> {
                    let (direction, scanning_piece_coords, _, _, range) = $value;
                    let board = setup_scan_board();

                    assert!(
                        board
                            .scan_direction(scanning_piece_coords.0, scanning_piece_coords.1, &direction, Some(range))
                            .is_some(),
                        "Scan could not find a piece that is exactly within the specified range"
                    );
                    Ok(())
                }

                #[test]
                fn test_scan_out_of_range() -> Result<(), String> {
                    let (direction, scanning_piece_coords, _, _, range) = $value;
                    let board = setup_scan_board();

                    assert!(
                        board
                            .scan_direction(scanning_piece_coords.0, scanning_piece_coords.1, &direction, Some(range - 1))
                            .is_none(),
                        "Scan found a piece that is out of the specified range"
                    );
                    Ok(())
                }

                #[test]
                fn test_scan_gets_closest_piece() -> Result<(), String> {
                    let (direction, scanning_piece_coords, _, _, closest_piece_distance) = $value;
                    let board = setup_scan_board();

                    assert!(
                        board
                            .scan_direction(scanning_piece_coords.0, scanning_piece_coords.1, &direction, None)
                            .is_some_and(|(piece, _)| matches!(piece.owner(), Player::Two)),
                        "Scan did not get the closest piece in range"
                    );
                    Ok(())
                }

                #[test]
                fn test_scan_gets_closest_piece_distance_without_range() -> Result<(), String> {
                    let (direction, scanning_piece_coords, _, _, expected_distance) = $value;
                    let board = setup_scan_board();

                    let scan_result = board.scan_direction(scanning_piece_coords.0, scanning_piece_coords.1, &direction, None);

                    match scan_result {
                        None => {panic!("No piece found when testing distance for closest piece in scan");}
                        Some(res) => {
                            let (_, actual_distance) = res;

                            assert_eq!(
                                expected_distance, actual_distance,
                                "Scan did not get the correct distance for the closest piece without specified range (expected {}, got {})",
                                expected_distance, actual_distance
                            );
                        }
                    }
                    Ok(())
                }

                #[test]
                fn test_scan_gets_closest_piece_distance_at_exact_range() -> Result<(), String> {
                    let (direction, scanning_piece_coords, _, _, expected_distance) = $value;
                    let board = setup_scan_board();

                    let scan_result = board.scan_direction(scanning_piece_coords.0, scanning_piece_coords.1, &direction, Some(expected_distance));

                    match scan_result {
                        None => {panic!("No piece found when testing distance for closest piece in scan");}
                        Some(res) => {
                            let (_, actual_distance) = res;

                            assert_eq!(
                                expected_distance, actual_distance,
                                "Scan did not get the correct distance for piece at exact range (expected {}, got {})",
                                expected_distance, actual_distance
                            );
                        }
                    }
                    Ok(())
                }

                #[test]
                fn test_scan_gets_closest_piece_distance_with_excessive_range() -> Result<(), String> {
                    let (direction, scanning_piece_coords, _, _, expected_distance) = $value;
                    let board = setup_scan_board();

                    let scan_result = board.scan_direction(scanning_piece_coords.0, scanning_piece_coords.1, &direction, Some(9999999));

                    match scan_result {
                        None => {panic!("No piece found when testing distance for closest piece in scan");}
                        Some(res) => {
                            let (_, actual_distance) = res;

                            assert_eq!(
                                expected_distance, actual_distance,
                                "Scan did not get the correct distance for the closest piece in excessive range (expected {}, got {})",
                                expected_distance, actual_distance
                            );
                        }
                    }
                    Ok(())
                }

            }
        )*
        }
    }

        scan_tests! {
            north: (CompassDirection::North, (0, 7), (0, 5), (0, 4), 2),
            north_east: (CompassDirection::NorthEast, (4, 4), (6, 2), (7, 1), 2),
            east: (CompassDirection::East, (4, 0), (6, 0), (7, 0), 2),
            south_east: (CompassDirection::SouthEast, (4, 4), (6, 6), (7, 7), 2),
            south: (CompassDirection::South, (0, 4), (0, 6), (0, 7), 2),
            south_west: (CompassDirection::SouthWest, (4, 4), (2, 6), (1, 7), 2),
            west: (CompassDirection::West, (7, 0), (5, 0), (4, 0), 2),
            north_west: (CompassDirection::NorthWest, (4, 4), (2, 2), (1, 1), 2),
        }
    }
}
