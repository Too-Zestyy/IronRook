#[derive(Debug)]
pub enum Player {
    One,
    Two,
    Three,
    Four,
}

pub enum CompassDirection {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

impl From<Player> for CompassDirection {
    fn from(value: Player) -> Self {
        match value {
            Player::One => CompassDirection::North,
            Player::Two => CompassDirection::South,
            Player::Three => CompassDirection::East,
            Player::Four => CompassDirection::West,
        }
    }
}
impl From<&Player> for CompassDirection {
    fn from(value: &Player) -> Self {
        match value {
            Player::One => CompassDirection::North,
            Player::Two => CompassDirection::South,
            Player::Three => CompassDirection::East,
            Player::Four => CompassDirection::West,
        }
    }
}

impl From<CompassDirection> for Player {
    fn from(value: CompassDirection) -> Self {
        match value {
            CompassDirection::North => Player::One,
            CompassDirection::South => Player::Two,
            CompassDirection::East => Player::Three,
            CompassDirection::West => Player::Four,
            CompassDirection::NorthEast => todo!(),
            CompassDirection::SouthEast => todo!(),
            CompassDirection::SouthWest => todo!(),
            CompassDirection::NorthWest => todo!(),
        }
    }
}
