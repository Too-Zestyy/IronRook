pub enum Player {
    One,
    Two,
    Three,
    Four,
}

pub enum PlayerDirection {
    North,
    South,
    East,
    West,
}

impl From<Player> for PlayerDirection {
    fn from(value: Player) -> Self {
        match value {
            Player::One => PlayerDirection::North,
            Player::Two => PlayerDirection::South,
            Player::Three => PlayerDirection::East,
            Player::Four => PlayerDirection::West,
        }
    }
}

impl From<PlayerDirection> for Player {
    fn from(value: PlayerDirection) -> Self {
        match value {
            PlayerDirection::North => Player::One,
            PlayerDirection::South => Player::Two,
            PlayerDirection::East => Player::Three,
            PlayerDirection::West => Player::Four,
        }
    }
}
