use rand::{self, RngExt, rng};

struct Segment {
    coord: Coordinate,
}

struct Apple {
    coord: Coordinate,
}

struct Coordinate {
    x: u8,
    y: u8,
}

struct GameState {
    natter: Vec<Segment>,
    apple: Apple,
    heading: Heading,
}

impl GameState {
    fn new(game_settings: &GameSettings) -> Self {
        Self {
            natter: Vec::new(),
            apple: Apple {
                coord: get_ran_pos(game_settings),
            },
            heading: get_ran_heading(),
        }
    }
}

enum Direction {
    LEFT,
    RIGHT,
    UP,
    DOWN,
}

impl Default for Direction {
    fn default() -> Self {
        Direction::RIGHT
    }
}

struct Heading {
    x: i8,
    y: i8,
}

impl Heading {
    fn set_from_dir(&mut self, direction: Direction) {
        // Coordinate origin is upper left TODO
        match direction {
            Direction::LEFT => {
                self.x = -1;
                self.y = 0;
            }
            Direction::RIGHT => {
                self.x = 1;
                self.y = 0;
            }
            Direction::UP => {
                self.x = 0;
                self.y = -1;
            }
            Direction::DOWN => {
                self.x = 0;
                self.y = 1;
            }
        }
    }
}

struct GameSettings {
    width: u8,
    height: u8,
    natter_init_length: usize,
}

fn run_game() {
    let game_settings = GameSettings {
        width: 10,
        height: 10,
        natter_init_length: 4,
    };
    let mut game_state = GameState::new(&game_settings);
    game_state.natter.push(Segment {
        coord: get_ran_pos(&game_settings),
    });
    for i in 0..game_settings.natter_init_length {
        let prev = &game_state.natter[i];
        game_state.natter.push(Segment {
            coord: Coordinate {
                // use signum in case of heading with absolute value different than 1 or 0
                x: (prev.coord.x as i16 - game_state.heading.x.signum() as i16) as u8,
                y: (prev.coord.y as i16 - game_state.heading.y.signum() as i16) as u8,
            },
        });
    }
}
fn get_ran_pos(game_settings: &GameSettings) -> Coordinate {
    Coordinate {
        x: rng().random_range(0..(game_settings.width / 2)) as u8,
        y: rng().random_range(0..(game_settings.height / 2)) as u8,
    }
}
fn get_ran_heading() -> Heading {
    let mut rng = rand::rng();
    let mut heading = Heading { x: 0, y: 0 };
    heading.set_from_dir(match rng.random_range(0..4) {
        0 => Direction::UP,
        1 => Direction::DOWN,
        2 => Direction::LEFT,
        _ => Direction::RIGHT,
    });
    heading
}
