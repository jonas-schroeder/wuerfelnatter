use crate::output::{Pixel, paint_asset, paint_rect};
use derive_more::{Add, AddAssign};
use rand::{self, RngExt, rng};
use std::collections::VecDeque;
use std::ops::{Add, Rem};
//TODO s segment and apple the same?
struct Segment {
    coord: Coordinate,
}

struct Apple {
    //Add asset path?
    coord: Coordinate,
}
#[derive(Clone, Add, Eq, PartialEq, AddAssign)]
struct Coordinate {
    x: u8,
    y: u8,
}
impl Rem for Coordinate {
    type Output = Self;

    fn rem(self, other: Self) -> Self {
        Self {
            x: self.x % other.x,
            y: self.y % other.y,
        }
    }
}
impl Add<Heading> for Coordinate {
    type Output = Self;

    fn add(self, heading: Heading) -> Self {
        Self {
            // i16 because i8 has half the abs value range
            x: (self.x as i16 + heading.x as i16) as u8,
            y: (self.y as i16 + heading.y as i16) as u8,
        }
    }
}
// impl Add for Coordinate {
//     type Output = Self;

//     fn add(self, other: Self) -> Self {
//         Self {
//             x: self.x + other.x,
//             y: self.y + other.y,
//         }
//     }
// }

// impl AddAssign for Coordinate {
//     fn add_assign(&mut self, other: Self) {
//         self.x += other.x;
//         self.y += other.y;
//     }
// }

struct GameState {
    natter: VecDeque<Segment>,
    apple: Apple,
    heading: Heading,
}

impl GameState {
    fn new(game_settings: &GameSettings) -> Self {
        Self {
            natter: VecDeque::new(),
            apple: Apple {
                coord: get_ran_pos(game_settings, 1),
            },
            heading: get_ran_heading(),
        }
    }
}

struct Game {
    game_state: GameState,
    game_settings: GameSettings,
}

impl Game {
    fn new() -> Self {
        let game_settings = GameSettings {
            bounds: Coordinate { x: 10, y: 10 },
            natter_init_length: 4,
            grid_size: 32,
        };
        let game_state = GameState::new(&game_settings);
        let mut res = Self {
            game_settings: game_settings,
            game_state: game_state,
        };
        res.game_state.natter.push_back(Segment {
            coord: get_ran_pos(&res.game_settings, 2),
        });
        for i in 0..res.game_settings.natter_init_length {
            let prev = &res.game_state.natter[i];
            res.game_state.natter.push_back(Segment {
                coord: Coordinate {
                    // use signum in case of heading with absolute value different than 1 or 0
                    x: (prev.coord.x as i16 - res.game_state.heading.x.signum() as i16) as u8,
                    y: (prev.coord.y as i16 - res.game_state.heading.y.signum() as i16) as u8,
                },
            });
        }
        res
    }
    fn do_step(&mut self) {
        // TODO handle headings with abs>1

        // Add segment in movement direction (heading)
        self.game_state.natter.push_front(Segment {
            coord: (self
                .game_state
                .natter
                .front()
                .expect("Natter is empty.")
                .coord
                .clone()
                + self.game_state.heading.clone())
                % self.game_settings.bounds.clone(),
        });
        // Natter eats
        if self
            .game_state
            .natter
            .front()
            .expect("Natter is empty")
            .coord
            == self.game_state.apple.coord
        {
            self.game_state.apple.coord = get_ran_pos(&self.game_settings, 1);
        }
        // Natter still hungry
        else {
            // Remove tail segment
            self.game_state.natter.pop_back();
        }
    }
    fn render(&self) -> Vec<Pixel> {
        let mut all_px: Vec<Pixel> = Vec::new();

        // Render apple
        all_px.append(&mut paint_asset(
            (
                (self.game_state.apple.coord.x * self.game_settings.grid_size) as u32,
                (self.game_state.apple.coord.y * self.game_settings.grid_size) as u32,
            ),
            "apple.png",
        ));

        for segment in self.game_state.natter.iter() {
            all_px.append(&mut paint_rect(
                (segment.coord.x as u32, segment.coord.y as u32),
                self.game_settings.grid_size as u32,
                self.game_settings.grid_size as u32,
                0xACAB,
            ));
        }
        all_px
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

#[derive(Clone)]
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
    bounds: Coordinate,
    natter_init_length: usize,
    grid_size: u8,
}

// TODO into game
// TODO game init
fn get_ran_pos(game_settings: &GameSettings, divider: u8) -> Coordinate {
    Coordinate {
        x: rng().random_range(0..(game_settings.bounds.x / divider) as u8) as u8,
        y: rng().random_range(0..(game_settings.bounds.y / divider) as u8) as u8,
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
