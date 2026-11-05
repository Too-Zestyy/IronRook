#![forbid(unsafe_code)]

mod chess;

fn main() {
    let mut board = chess::board::ClassicChessBoard::default();

    board.spaces[0][0] = Some(Box::new(chess::pieces::Pawn {
        made_initial_move: false,
        owner: chess::player::Player::One,
    }));

    println!("{}", board)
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
