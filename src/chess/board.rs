use std::cmp::max;

use crate::chess::{
    pieces::{
        King, Knight, Pawn,
        abstract_piece::{ChessPieceActions, MoveOption},
    },
    player::CompassDirection,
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
            f.write_str("\n");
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
pub trait ChessBoardPieceScan {
    fn scan_direction(
        &self,
        from_x: BoardCoordinate,
        from_y: BoardCoordinate,
        direction: CompassDirection,
        range: Option<BoardCoordinate>,
    ) -> Option<&Box<dyn ChessPieceActions>>;
}

impl ChessBoardPieceScan for ClassicChessBoard {
    fn scan_direction(
        &self,
        from_x: BoardCoordinate,
        from_y: BoardCoordinate,
        direction: CompassDirection,
        range: Option<BoardCoordinate>,
    ) -> Option<&Box<dyn ChessPieceActions>> {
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
            CompassDirection::NorthEast => todo!(),
            CompassDirection::East => todo!(),
            CompassDirection::SouthEast => todo!(),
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
            CompassDirection::SouthWest => todo!(),
            CompassDirection::West => todo!(),
            CompassDirection::NorthWest => todo!(),
        }
    }
}

pub trait ChessBoardActions {
    fn get_piece_actions(&self, x: BoardCoordinate, y: BoardCoordinate) -> Vec<MoveOption>;
}

impl ChessBoardActions for ClassicChessBoard {
    fn get_piece_actions(&self, x: BoardCoordinate, y: BoardCoordinate) -> Vec<MoveOption> {
        match &self.spaces[x][y] {
            None => Vec::new(),
            Some(piece) => piece.move_options(x, y, &self),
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

    // TODO: Use macro to write tests for all directions/piece placements
    // https://stackoverflow.com/questions/34662713/how-can-i-create-parameterized-tests-in-rust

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
        north_east: (CompassDirection::NorthEast, (4, 4), (6, 3), (7, 2), 2),
        east: (CompassDirection::East, (4, 0), (6, 0), (7, 0), 2),
        south_east: (CompassDirection::SouthEast, (4, 4), (6, 6), (7, 7), 2),
        south: (CompassDirection::South, (0, 4), (0, 6), (0, 7), 2),
        south_west: (CompassDirection::SouthWest, (4, 4), (2, 6), (1, 7), 2),
        west: (CompassDirection::West, (7, 0), (5, 0), (4, 0), 2),
        north_west: (CompassDirection::NorthWest, (4, 4), (2, 2), (1, 1), 2),
    }
}
