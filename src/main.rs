#![forbid(unsafe_code)]

use crate::chess::{
    board::{ChessBoardEnumPieceActions, ChessBoardPieceRequests, ClassicChessBoard},
    pieces::{abstract_piece::MoveOption, piece_types::ChessPiece},
    player::CompassDirection,
};

mod chess;

fn main() {
    let mut board = ClassicChessBoard::default();

    board.spaces[0][7] = Some(ChessPiece::Pawn {
        has_moved: false,
        owner: chess::player::Player::One,
        vulnerable_to_en_passant: false,
    });

    board.spaces[0][5] = Some(ChessPiece::Pawn {
        has_moved: false,
        owner: chess::player::Player::One,
        vulnerable_to_en_passant: false,
    });

    let owner = board.piece_owner(0, 5);

    let options = board.get_move_options(0, 5);

    // match owner {
    //     Some(_) => todo!(),
    //     None => todo!(),
    // }

    // let options: Option<Vec<MoveOption>> = match piece {
    //     Some(piece) => Some(piece.move_options(0, 5, &board)),
    //     None => None,
    // };

    // TODO: Implement display
    // println!("{}", board);
    println!(
        "{:?}",
        board
            .scan_direction(0, 7, &CompassDirection::North, Some(16))
            .is_some()
    );
    println!("{:?}", options);
}

// use axum::{Router, routing::get};
// // use tokio;
// mod chess;

// #[tokio::main]
// async fn main() {
//     // build our application with a single route
//     let app = Router::new().route("/", get(|| async { "Hello, World!" }));

//     let b = chess::board::ClassicChessBoard { pieces: 3 };

//     // run our app with hyper, listening globally on port 3000
//     let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
//     axum::serve(listener, app).await.unwrap();
// }
