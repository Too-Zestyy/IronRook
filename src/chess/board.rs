use std::cmp::min;

use crate::chess::{
    board::UnavailableSpaceReason::OutOfBounds,
    pieces::{
        King, Knight, Pawn,
        abstract_piece::{ChessPieceActions, MoveOption},
    },
    player::{CompassDirection, Player},
};

#[derive(Default)]
pub struct ClassicChessBoard {
    pub spaces: [[Option<Box<dyn ChessPieceActions>>; 8]; 8],
}

pub struct PlayerPieces {
    pub pawns: Vec<Pawn>,
    pub knights: Vec<Knight>,
    pub king: King,
}

pub type BoardCoordinate = usize;

// #[derive(Default)]

impl std::fmt::Display for ClassicChessBoard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.spaces.len() {
            f.write_str("\n")?;
            for x in 0..self.spaces[y].len() {
                match &self.spaces[x][y] {
                    Some(piece) => f.write_fmt(format_args!("{}", piece))?,
                    None => f.write_str(" N ")?,
                }
                // f.write_fmt(format_args!("Space {} {}", x, y));
            }
        }

        f.write_str("\n\x1fThis is the print for a classic chess board!")
    }
}

pub enum UnavailableSpaceReason {
    PieceOnSpace,
    OutOfBounds,
}

pub trait ChessBoardPieceRequests {
    // TODO: Return coords of found piece? (would allow for coords to be passed to pieces)
    fn scan_direction(
        &self,
        from_x: BoardCoordinate,
        from_y: BoardCoordinate,
        direction: CompassDirection,
        range: Option<BoardCoordinate>,
    ) -> Option<&Box<dyn ChessPieceActions>>;

    /// Returns the coords `distance` away from the specified coords in the specified `direction`,
    /// if the space is available on the board.
    fn get_space_coords(
        &self,
        from_x: BoardCoordinate,
        from_y: BoardCoordinate,
        direction: CompassDirection,
        distance: BoardCoordinate,
    ) -> Result<(BoardCoordinate, BoardCoordinate), UnavailableSpaceReason>;
}

impl ChessBoardPieceRequests for ClassicChessBoard {
    // TODO: refactor `get_space coords` into function for scan location coords over coord calculation within `scan_direction`
    fn scan_direction(
        &self,
        from_x: BoardCoordinate,
        from_y: BoardCoordinate,
        direction: CompassDirection,
        range: Option<BoardCoordinate>,
    ) -> Option<&Box<dyn ChessPieceActions>> {
        // TODO: This match can be written in a much more maintainable way
        match direction {
            CompassDirection::North => {
                let limit: BoardCoordinate = match range {
                    // Clamp limit to 0 if the range passes the edge of the board
                    Some(range) => match range > from_y {
                        true => 0,
                        false => from_y - range,
                    },
                    None => 0,
                };

                for y in (limit..from_y).rev() {
                    match &self.spaces[from_x][y] {
                        Some(piece) => return Some(piece),
                        None => continue,
                    }
                }

                None
            }
            CompassDirection::NorthEast => {
                // If true there are no spaces to scan, so no piece could possibly be found
                if from_x >= self.spaces.len() - 1 || from_y == 0 {
                    return None;
                }

                // Minimum between farthest that can be scanned in X and Y directions
                // before reaching the edge of the board
                let max_range = min(self.spaces.len() - from_x, from_y);

                let scan_range = match range {
                    Some(range) => match range >= max_range {
                        true => max_range,
                        false => range + 1, // 1 added to allow for the exclusive bound to be accounted for
                    },
                    None => max_range,
                };

                for scan_distance in 1..scan_range {
                    match &self.spaces[from_x + scan_distance][from_y - scan_distance] {
                        Some(piece) => return Some(piece),
                        None => continue,
                    }
                }

                None
            }
            CompassDirection::East => {
                let scan_start_x = from_x + 1;

                let limit: BoardCoordinate = match range {
                    // Clamp limit to 0 if the range passes the edge of the board
                    Some(range) => match range > self.spaces.len() - scan_start_x {
                        true => self.spaces.len(),
                        false => scan_start_x + range,
                    },
                    None => self.spaces.len(),
                };

                for x in scan_start_x..limit {
                    match &self.spaces[x][from_y] {
                        Some(piece) => return Some(piece),
                        None => continue,
                    }
                }

                None
            }
            CompassDirection::SouthEast => {
                // If true there are no spaces to scan, so no piece could possibly be found
                if from_x >= self.spaces.len() - 1 || from_y >= self.spaces[from_x].len() - 1 {
                    return None;
                }

                // Minimum between farthest that can be scanned in X and Y directions
                // before reaching the edge of the board
                let max_range = min(
                    self.spaces.len() - from_x,
                    self.spaces[from_x].len() - from_y,
                );

                let scan_range = match range {
                    Some(range) => match range >= max_range {
                        true => max_range,
                        false => range + 1, // 1 added to allow for the exclusive bound to be accounted for
                    },
                    None => max_range,
                };

                for scan_distance in 1..scan_range {
                    match &self.spaces[from_x + scan_distance][from_y + scan_distance] {
                        Some(piece) => return Some(piece),
                        None => continue,
                    }
                }

                None
            }
            CompassDirection::South => {
                let scan_start_y = from_y + 1;

                let limit: BoardCoordinate = match range {
                    // Clamp limit to 0 if the range passes the edge of the board
                    Some(range) => match range > self.spaces[from_x].len() - scan_start_y {
                        true => self.spaces[from_x].len(),
                        false => scan_start_y + range,
                    },
                    None => self.spaces[from_x].len(),
                };

                for y in scan_start_y..limit {
                    match &self.spaces[from_x][y] {
                        Some(piece) => return Some(piece),
                        None => continue,
                    }
                }

                None
            }
            CompassDirection::SouthWest => {
                // If true there are no spaces to scan, so no piece could possibly be found
                if from_x == 0 || from_y >= self.spaces[from_x].len() - 1 {
                    return None;
                }

                // Minimum between farthest that can be scanned in X and Y directions
                // before reaching the edge of the board
                let max_range = min(from_x, self.spaces[from_x].len() - from_y);

                let scan_range = match range {
                    Some(range) => match range >= max_range {
                        true => max_range,
                        false => range + 1, // 1 added to allow for the exclusive bound to be accounted for
                    },
                    None => max_range,
                };

                for scan_distance in 1..scan_range {
                    match &self.spaces[from_x - scan_distance][from_y + scan_distance] {
                        Some(piece) => return Some(piece),
                        None => continue,
                    }
                }

                None
            }
            CompassDirection::West => {
                let limit: BoardCoordinate = match range {
                    // Clamp limit to 0 if the range passes the edge of the board
                    Some(range) => match range > from_x {
                        true => 0,
                        false => from_x - range,
                    },
                    None => 0,
                };

                for x in (limit..from_x).rev() {
                    match &self.spaces[x][from_y] {
                        Some(piece) => return Some(piece),
                        None => continue,
                    }
                }

                None
            }
            CompassDirection::NorthWest => {
                // If true there are no spaces to scan, so no piece could possibly be found
                if from_x == 0 || from_y == 0 {
                    return None;
                }

                // Minimum between farthest that can be scanned in X and Y directions
                // before reaching the edge of the board
                let max_range = min(from_x, from_y);

                let scan_range = match range {
                    Some(range) => match range >= max_range {
                        true => max_range,
                        false => range + 1, // 1 added to allow for the exclusive bound to be accounted for
                    },
                    None => max_range,
                };

                for scan_distance in 1..scan_range {
                    match &self.spaces[from_x - scan_distance][from_y - scan_distance] {
                        Some(piece) => return Some(piece),
                        None => continue,
                    }
                }

                None
            }
        }
    }

    fn get_space_coords(
        &self,
        from_x: BoardCoordinate,
        from_y: BoardCoordinate,
        direction: CompassDirection,
        distance: BoardCoordinate,
    ) -> Result<(BoardCoordinate, BoardCoordinate), UnavailableSpaceReason> {
        // TODO: Check if direction would find
        let target_x: BoardCoordinate = match direction {
            CompassDirection::North | CompassDirection::South => from_x,
            CompassDirection::NorthEast | CompassDirection::East | CompassDirection::SouthEast => {
                let expected_x = from_x + distance;
                match expected_x > self.spaces.len() {
                    true => expected_x,
                    false => return Err(OutOfBounds),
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
                match expected_y > self.spaces[target_x].len() {
                    true => expected_y,
                    false => return Err(OutOfBounds),
                }
            }
            CompassDirection::NorthWest | CompassDirection::North | CompassDirection::NorthEast => {
                match distance > from_y {
                    true => return Err(OutOfBounds),
                    false => from_y - distance,
                }
            }
        };

        Ok((target_x, target_y))
    }
}

pub trait ChessBoardActions {
    fn get_piece(
        &self,
        x: BoardCoordinate,
        y: BoardCoordinate,
    ) -> &Option<Box<dyn ChessPieceActions>>;
    fn get_piece_mut(
        &mut self,
        x: BoardCoordinate,
        y: BoardCoordinate,
    ) -> &mut Option<Box<dyn ChessPieceActions>>;
    fn piece_owner(&self, x: BoardCoordinate, y: BoardCoordinate) -> Option<&Player>;
    fn get_move_options(&self, x: BoardCoordinate, y: BoardCoordinate) -> Option<Vec<MoveOption>>;
    // fn get_piece_actions(&mut self, x: BoardCoordinate, y: BoardCoordinate) -> Vec<MoveOption>;
}

impl ChessBoardActions for ClassicChessBoard {
    fn get_piece(
        &self,
        x: BoardCoordinate,
        y: BoardCoordinate,
    ) -> &Option<Box<dyn ChessPieceActions>> {
        &self.spaces[x][y]
    }

    fn get_piece_mut(
        &mut self,
        x: BoardCoordinate,
        y: BoardCoordinate,
    ) -> &mut Option<Box<dyn ChessPieceActions>> {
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

    // TODO: Add unit tests for `get_space_coords`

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

                    scan_board.spaces[scanning_piece_coords.0][scanning_piece_coords.1] = Some(Box::new(chess::pieces::Pawn {
                        made_initial_move: false,
                        owner: chess::player::Player::One,
                    }));

                    scan_board.spaces[closer_piece_coords.0][closer_piece_coords.1] = Some(Box::new(chess::pieces::Pawn {
                        made_initial_move: false,
                        owner: chess::player::Player::One,
                    }));
                    scan_board.spaces[farther_piece_coords.0][farther_piece_coords.1] = Some(Box::new(chess::pieces::Pawn {
                        made_initial_move: false,
                        owner: chess::player::Player::One,
                    }));

                    scan_board
                }

                #[test]
                fn test_scan_does_not_return_piece_at_scan_source() -> Result<(), String> {
                    let (direction, scanning_piece_coords, _, _, _) = $value;
                    let mut board = setup_empty_board();

                    board.spaces[scanning_piece_coords.0][scanning_piece_coords.1] = Some(Box::new(chess::pieces::Pawn {
                        made_initial_move: false,
                        owner: chess::player::Player::One,
                    }));

                    assert!(
                        board
                            .scan_direction(scanning_piece_coords.0, scanning_piece_coords.1, direction, None)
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
                            .scan_direction(scanning_piece_coords.0, scanning_piece_coords.1, direction, None)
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
                            .scan_direction(scanning_piece_coords.0, scanning_piece_coords.1, direction, None)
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
                            .scan_direction(scanning_piece_coords.0, scanning_piece_coords.1, direction, Some(range))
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
                            .scan_direction(scanning_piece_coords.0, scanning_piece_coords.1, direction, Some(range - 1))
                            .is_none(),
                        "Scan found a piece that is out of the specified range"
                    );
                    Ok(())
                }

                #[test]
                fn test_scan_gets_closest_piece() -> Result<(), String> {
                    let (direction, scanning_piece_coords, _, _, _) = $value;
                    let board = setup_scan_board();

                    assert!(
                        board
                            .scan_direction(scanning_piece_coords.0, scanning_piece_coords.1, direction, None)
                            .is_some_and(|piece| matches!(piece.owner(), Player::One)),
                        "Scan did not get the closest piece in range"
                    );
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
