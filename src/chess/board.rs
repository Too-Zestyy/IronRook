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

    fn setup_north_scan_board() -> ClassicChessBoard {
        let mut north_scan_board = chess::board::ClassicChessBoard::default();

        north_scan_board.spaces[0][7] = Some(Box::new(chess::pieces::Pawn {
            made_initial_move: false,
            owner: chess::player::Player::One,
        }));

        north_scan_board.spaces[0][5] = Some(Box::new(chess::pieces::Pawn {
            made_initial_move: false,
            owner: chess::player::Player::One,
        }));
        north_scan_board.spaces[0][4] = Some(Box::new(chess::pieces::Pawn {
            made_initial_move: false,
            owner: chess::player::Player::One,
        }));

        north_scan_board
    }

    fn setup_south_scan_board() -> ClassicChessBoard {
        let mut north_scan_board = chess::board::ClassicChessBoard::default();

        north_scan_board.spaces[0][4] = Some(Box::new(chess::pieces::Pawn {
            made_initial_move: false,
            owner: chess::player::Player::One,
        }));

        north_scan_board.spaces[0][6] = Some(Box::new(chess::pieces::Pawn {
            made_initial_move: false,
            owner: chess::player::Player::One,
        }));
        north_scan_board.spaces[0][7] = Some(Box::new(chess::pieces::Pawn {
            made_initial_move: false,
            owner: chess::player::Player::Two,
        }));

        north_scan_board
    }

    fn setup_east_scan_board() -> ClassicChessBoard {
        let mut eats_scan_board = chess::board::ClassicChessBoard::default();

        eats_scan_board.spaces[4][0] = Some(Box::new(chess::pieces::Pawn {
            made_initial_move: false,
            owner: chess::player::Player::One,
        }));

        eats_scan_board.spaces[6][0] = Some(Box::new(chess::pieces::Pawn {
            made_initial_move: false,
            owner: chess::player::Player::One,
        }));
        eats_scan_board.spaces[7][0] = Some(Box::new(chess::pieces::Pawn {
            made_initial_move: false,
            owner: chess::player::Player::One,
        }));

        eats_scan_board
    }

    fn setup_west_scan_board() -> ClassicChessBoard {
        let mut eats_scan_board = chess::board::ClassicChessBoard::default();

        eats_scan_board.spaces[7][0] = Some(Box::new(chess::pieces::Pawn {
            made_initial_move: false,
            owner: chess::player::Player::One,
        }));

        eats_scan_board.spaces[5][0] = Some(Box::new(chess::pieces::Pawn {
            made_initial_move: false,
            owner: chess::player::Player::One,
        }));
        eats_scan_board.spaces[4][0] = Some(Box::new(chess::pieces::Pawn {
            made_initial_move: false,
            owner: chess::player::Player::One,
        }));

        eats_scan_board
    }

    #[test]
    fn test_north_scan_with_empty_board() -> Result<(), String> {
        let board = setup_empty_board();

        assert!(
            board
                .scan_direction(0, 7, CompassDirection::North, None)
                .is_none(),
            "North piece scan found a piece when none exist on the board"
        );
        Ok(())
    }

    #[test]
    fn test_north_scan_without_range() -> Result<(), String> {
        let board = setup_north_scan_board();

        assert!(
            board
                .scan_direction(0, 7, CompassDirection::North, None)
                .is_some(),
            "North piece scan failed to find a piece without a specified range"
        );
        Ok(())
    }

    #[test]
    fn test_north_scan_out_of_range() -> Result<(), String> {
        let board = setup_north_scan_board();

        assert!(
            board
                .scan_direction(0, 7, CompassDirection::North, Some(1))
                .is_none(),
            "North piece scan found a piece that is out of the specified range"
        );
        Ok(())
    }

    #[test]
    fn test_north_scan_at_exact_range() -> Result<(), String> {
        let board = setup_south_scan_board();

        assert!(
            board
                .scan_direction(0, 7, CompassDirection::North, Some(2))
                .is_some(),
            "North piece scan could not find a piece that is exactly within the specified range"
        );
        Ok(())
    }

    #[test]
    fn test_north_scan_gets_closest_piece() -> Result<(), String> {
        let board = setup_south_scan_board();

        assert!(
            board
                .scan_direction(0, 7, CompassDirection::North, None)
                .is_some_and(|piece| matches!(piece.owner(), Player::One)),
            "North piece scan did not get the closest piece in range"
        );
        Ok(())
    }

    #[test]
    fn test_south_scan_with_empty_board() -> Result<(), String> {
        let board = setup_empty_board();

        assert!(
            board
                .scan_direction(0, 0, CompassDirection::South, None)
                .is_none(),
            "South piece scan found a piece when none exist on the board"
        );
        Ok(())
    }

    #[test]
    fn test_south_scan_without_range() -> Result<(), String> {
        let board = setup_south_scan_board();

        assert!(
            board
                .scan_direction(0, 4, CompassDirection::South, None)
                .is_some(),
            "South piece scan failed to find a piece without a specified range"
        );
        Ok(())
    }

    #[test]
    fn test_south_scan_out_of_range() -> Result<(), String> {
        let board = setup_south_scan_board();

        assert!(
            board
                .scan_direction(0, 4, CompassDirection::South, Some(1))
                .is_none(),
            "South piece scan found a piece that is out of the specified range"
        );
        Ok(())
    }

    #[test]
    fn test_south_scan_at_exact_range() -> Result<(), String> {
        let board = setup_south_scan_board();

        assert!(
            board
                .scan_direction(0, 4, CompassDirection::South, Some(2))
                .is_some(),
            "South piece scan could not find a piece that is exactly within the specified range"
        );
        Ok(())
    }

    #[test]
    fn test_south_scan_gets_closest_piece() -> Result<(), String> {
        let board = setup_south_scan_board();

        assert!(
            board
                .scan_direction(0, 4, CompassDirection::South, None)
                .is_some_and(|piece| matches!(piece.owner(), Player::One)),
            "South piece scan did not get the closest piece in range"
        );
        Ok(())
    }

    #[test]
    fn test_east_scan_with_empty_board() -> Result<(), String> {
        let board = setup_empty_board();

        assert!(
            board
                .scan_direction(4, 0, CompassDirection::East, None)
                .is_none(),
            "East piece scan found a piece when none exist on the board"
        );
        Ok(())
    }

    #[test]
    fn test_east_scan_without_range() -> Result<(), String> {
        let board = setup_east_scan_board();

        assert!(
            board
                .scan_direction(4, 0, CompassDirection::East, None)
                .is_some(),
            "East piece scan failed to find a piece without a specified range"
        );
        Ok(())
    }

    #[test]
    fn test_east_scan_out_of_range() -> Result<(), String> {
        let board = setup_east_scan_board();

        assert!(
            board
                .scan_direction(4, 0, CompassDirection::East, Some(1))
                .is_none(),
            "East piece scan found a piece that is out of the specified range"
        );
        Ok(())
    }

    #[test]
    fn test_east_scan_at_exact_range() -> Result<(), String> {
        let board = setup_east_scan_board();

        assert!(
            board
                .scan_direction(4, 0, CompassDirection::East, Some(2))
                .is_some(),
            "East piece scan could not find a piece that is exactly within the specified range"
        );
        Ok(())
    }

    #[test]
    fn test_east_scan_gets_closest_piece() -> Result<(), String> {
        let board = setup_east_scan_board();

        assert!(
            board
                .scan_direction(4, 0, CompassDirection::East, None)
                .is_some_and(|piece| matches!(piece.owner(), Player::One)),
            "East piece scan did not get the closest piece in range"
        );
        Ok(())
    }

    #[test]
    fn test_west_scan_with_empty_board() -> Result<(), String> {
        let board = setup_empty_board();

        assert!(
            board
                .scan_direction(7, 0, CompassDirection::West, None)
                .is_none(),
            "West piece scan found a piece when none exist on the board"
        );
        Ok(())
    }

    #[test]
    fn test_west_scan_without_range() -> Result<(), String> {
        let board = setup_west_scan_board();

        assert!(
            board
                .scan_direction(7, 0, CompassDirection::West, None)
                .is_some(),
            "West piece scan failed to find a piece without a specified range"
        );
        Ok(())
    }

    #[test]
    fn test_west_scan_out_of_range() -> Result<(), String> {
        let board = setup_west_scan_board();

        assert!(
            board
                .scan_direction(7, 0, CompassDirection::West, Some(1))
                .is_none(),
            "West piece scan found a piece that is out of the specified range"
        );
        Ok(())
    }

    #[test]
    fn test_west_scan_at_exact_range() -> Result<(), String> {
        let board = setup_west_scan_board();

        assert!(
            board
                .scan_direction(7, 0, CompassDirection::West, Some(2))
                .is_some(),
            "West piece scan could not find a piece that is exactly within the specified range"
        );
        Ok(())
    }

    #[test]
    fn test_west_scan_gets_closest_piece() -> Result<(), String> {
        let board = setup_west_scan_board();

        assert!(
            board
                .scan_direction(7, 0, CompassDirection::West, None)
                .is_some_and(|piece| matches!(piece.owner(), Player::One)),
            "West piece scan did not get the closest piece in range"
        );
        Ok(())
    }
}
