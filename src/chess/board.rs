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
                let limit: BoardCoordinate = match range {
                    // Clamp limit to 0 if the range passes the edge of the board
                    Some(range) => match range > self.spaces[from_x].len() - from_y {
                        true => self.spaces[from_x].len(),
                        false => from_y + range,
                    },
                    None => self.spaces[from_x].len(),
                };

                for y in from_y..limit {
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
