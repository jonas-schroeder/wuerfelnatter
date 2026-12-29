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

pub struct GameState {
    natter: VecDeque<Segment>,
    apple: Apple,
    pub direction: Direction,
}

impl GameState {
    fn new(game_settings: &GameSettings) -> Self {
        Self {
            natter: VecDeque::new(),
            apple: Apple {
                coord: get_ran_pos(game_settings, 1),
            },
            direction: get_ran_direction(),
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
                    x: (prev.coord.x as i16
                        - Heading::from_dir(&res.game_state.direction).x.signum() as i16)
                        as u8,
                    y: (prev.coord.y as i16
                        - Heading::from_dir(&res.game_state.direction).y.signum() as i16)
                        as u8,
                },
            });
        }
        res
    }
    pub fn do_step(&mut self) {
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
                + Heading::from_dir(&self.game_state.direction))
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
    pub fn render(&self) -> Vec<Pixel> {
        let mut all_px: Vec<Pixel> = Vec::new();

        // Render apple
        all_px.append(&mut paint_asset(
            (
                (self.game_state.apple.coord.x * self.game_settings.grid_size) as u32,
                (self.game_state.apple.coord.y * self.game_settings.grid_size) as u32,
            ),
            "apple.png",
        ));

        for segment in self.game_state.natter.iter().rev() {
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
        Direction::LEFT
    }
}

#[derive(Clone)]
struct Heading {
    x: i8,
    y: i8,
}

impl Heading {
    fn from_dir(direction: &Direction) -> Self {
        // Coordinate origin is upper left
        match direction {
            Direction::LEFT => Self { x: -1, y: 0 },
            Direction::RIGHT => Self { x: 1, y: 0 },
            Direction::DOWN => Self { x: 0, y: 1 },
            Direction::UP => Self { x: 0, y: -1 },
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

fn get_ran_direction() -> Direction {
    match rng().random_range(0..4) {
        0 => Direction::UP,
        1 => Direction::DOWN,
        2 => Direction::LEFT,
        _ => Direction::RIGHT,
    }
}
