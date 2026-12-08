use crate::chess::{
    board::BoardSpaceCoordinates,
    pieces::{
        abstract_piece::ChessPieceEnumActions, king::king_move_options, pawn::pawn_move_options,
    },
    player::Player,
};

pub enum ChessPiece {
    Pawn {
        has_moved: bool, // Used to verify whether the pawn can move 2 spaces forward
        vulnerable_to_en_passant: bool, // Set to true if the pawn decided to move 2 squares on the previous turn
        owner: Player,
    },
    Knight {
        owner: Player,
    },
    Rook {
        can_castle: bool,
        owner: Player,
    },
    Bishop {
        owner: Player,
    },
    King {
        can_castle: bool,
        owner: Player,
    },
    Queen {
        owner: Player,
    },
}

impl ChessPieceEnumActions for ChessPiece {
    fn move_options(
        &self,
        cur_x: crate::chess::board::BoardCoordinate,
        cur_y: crate::chess::board::BoardCoordinate,
        board: &crate::chess::board::ClassicChessBoard,
    ) -> Vec<super::abstract_piece::MoveOption> {
        match self {
            ChessPiece::Pawn {
                has_moved,
                vulnerable_to_en_passant: _,
                owner,
            } => {
                // TODO: Move into a separate function to call here
                // to prevent this file from becoming difficult to maintain
                pawn_move_options(cur_x, cur_y, board, has_moved, owner)
            }
            ChessPiece::Knight { owner } => todo!(),
            ChessPiece::Rook { owner, can_castle } => todo!(),
            ChessPiece::Bishop { owner } => todo!(),
            ChessPiece::King { owner, can_castle } => {
                king_move_options(cur_x, cur_y, board, can_castle, owner)
            }
            ChessPiece::Queen { owner } => todo!(),
        }
    }

    fn post_move_actions(
        &mut self,
        from_space: &BoardSpaceCoordinates,
        to_space: &BoardSpaceCoordinates,
    ) {
        match self {
            ChessPiece::Pawn {
                has_moved,
                vulnerable_to_en_passant: _,
                owner,
            } => {
                *has_moved = false;
                // TODO: Handle whether piece is vulnerable here?
            }
            ChessPiece::Knight { owner } => {}
            ChessPiece::Rook { owner, can_castle } => {
                *can_castle = false;
            }
            ChessPiece::Bishop { owner } => {}
            ChessPiece::King { owner, can_castle } => {
                *can_castle = false;
            }
            ChessPiece::Queen { owner } => {}
        }
    }

    fn owner(&self) -> &Player {
        match self {
            ChessPiece::Pawn {
                has_moved: _,
                vulnerable_to_en_passant: _,
                owner,
            } => owner,
            ChessPiece::Knight { owner } => owner,
            ChessPiece::Rook {
                owner,
                can_castle: _,
            } => owner,
            ChessPiece::Bishop { owner } => owner,
            ChessPiece::King {
                owner,
                can_castle: _,
            } => owner,
            ChessPiece::Queen { owner } => owner,
        }
    }

    fn string_piece_type(&self) -> &'static str {
        todo!()
    }
}
