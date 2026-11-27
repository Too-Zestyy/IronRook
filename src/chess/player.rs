#[derive(Debug, PartialEq)]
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

pub trait CompassDirectionActions {
    fn clockwise(&self) -> CompassDirection;
    fn anti_clockwise(&self) -> CompassDirection;
    fn clockwise_steps(self, steps: usize) -> CompassDirection;
    fn anti_clockwise_steps(self, steps: usize) -> CompassDirection;
}

impl CompassDirectionActions for CompassDirection {
    fn clockwise(&self) -> CompassDirection {
        match self {
            CompassDirection::North => CompassDirection::NorthEast,
            CompassDirection::NorthEast => CompassDirection::East,
            CompassDirection::East => CompassDirection::SouthEast,
            CompassDirection::SouthEast => CompassDirection::South,
            CompassDirection::South => CompassDirection::SouthWest,
            CompassDirection::SouthWest => CompassDirection::West,
            CompassDirection::West => CompassDirection::NorthWest,
            CompassDirection::NorthWest => CompassDirection::North,
        }
    }

    fn clockwise_steps(self, steps: usize) -> CompassDirection {
        let mut stepped_direction = self;
        for _ in 0..steps {
            stepped_direction = stepped_direction.clockwise();
        }

        stepped_direction
    }

    fn anti_clockwise(&self) -> CompassDirection {
        match self {
            CompassDirection::North => CompassDirection::NorthWest,
            CompassDirection::NorthEast => CompassDirection::North,
            CompassDirection::East => CompassDirection::NorthEast,
            CompassDirection::SouthEast => CompassDirection::East,
            CompassDirection::South => CompassDirection::SouthEast,
            CompassDirection::SouthWest => CompassDirection::South,
            CompassDirection::West => CompassDirection::SouthWest,
            CompassDirection::NorthWest => CompassDirection::West,
        }
    }

    fn anti_clockwise_steps(self, steps: usize) -> CompassDirection {
        let mut stepped_direction = self;
        for _ in 0..steps {
            stepped_direction = stepped_direction.anti_clockwise();
        }

        stepped_direction
    }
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
