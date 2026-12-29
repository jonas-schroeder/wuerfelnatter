use crate::output::{Pixel, paint_asset, paint_rect};
use derive_more::{Add, AddAssign};
use rand::{self, RngExt, rng};
use std::collections::VecDeque;
use std::ops::{Add, Rem, Sub};
//TODO s segment and apple the same?
#[derive(Debug)]
pub struct Segment {
    pub coord: Coordinate,
}

#[derive(Debug)]
pub struct Apple {
    //Add asset path?
    pub coord: Coordinate,
}

// TODO remove heading and voerwrite add traits
#[derive(Debug, Clone, Add, Eq, PartialEq)]
pub struct Coordinate {
    pub x: u8,
    pub y: u8,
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
// impl Coordinate {
//     fn add_in_bounds(self, other: Self, bounds: Coordinate) -> Self {
//         (self + other) % bounds
//     }

// impl Add<Direction> for Coordinate {
//     type Output = Self;

//     fn add(self, direction: Direction) -> Self {
//         Self {
//             // i16 because i8 has half the abs value range
//             x: (self.x as i16 + direction.to_heading().0 as i16) as u8,
//             y: (self.y as i16 + direction.to_heading().1 as i16) as u8,
//         }
//     }
// }

fn add_coord_dir_in_bounds(
    coord: Coordinate,
    direction: Direction,
    bounds: Coordinate,
) -> Coordinate {
    Coordinate {
        // i16 because i8 has half the abs value range
        x: ((coord.x as i16 + direction.to_heading().0 as i16).rem_euclid(bounds.x as i16)) as u8,
        y: ((coord.y as i16 + direction.to_heading().1 as i16).rem_euclid(bounds.y as i16)) as u8,
    }
}
fn sub_coord_dir_in_bounds(
    coord: Coordinate,
    direction: Direction,
    bounds: Coordinate,
) -> Coordinate {
    add_coord_dir_in_bounds(coord, direction.opposite(), bounds)
}

#[derive(Debug)]
pub struct GameState {
    pub natter: VecDeque<Segment>,
    pub apple: Apple,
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

#[derive(Debug)]
pub struct Game {
    pub game_state: GameState,
    pub game_settings: GameSettings,
}

impl Game {
    pub fn new() -> Self {
        let game_settings = GameSettings {
            bounds: Coordinate { x: 60, y: 33 },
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
                coord: sub_coord_dir_in_bounds(
                    prev.coord.clone(),
                    res.game_state.direction.clone(),
                    res.game_settings.bounds.clone(),
                ),
            });
        }
        res
    }
    pub fn do_step(&mut self) {
        // TODO dont allows left to right and up and down
        // Add segment in movement direction (heading)
        self.game_state.natter.push_front(Segment {
            coord: add_coord_dir_in_bounds(
                self.game_state
                    .natter
                    .front()
                    .expect("Natter is empty.")
                    .coord
                    .clone(),
                self.game_state.direction.clone(),
                self.game_settings.bounds.clone(),
            ),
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
    pub fn update_dir(&mut self, new_dir: Direction) {
        if self.game_state.direction == new_dir || self.game_state.direction.opposite() == new_dir {
            return;
        }

        self.game_state.direction = new_dir;
    }
    // TODO snake collisio check
    pub fn render(&self) -> Vec<Pixel> {
        let mut all_px: Vec<Pixel> = Vec::new();

        // Render apple
        all_px.append(&mut paint_asset(
            (
                (self.game_state.apple.coord.x as u32 * self.game_settings.grid_size as u32),
                (self.game_state.apple.coord.y as u32 * self.game_settings.grid_size as u32),
            ),
            "apple.png",
        ));

        for segment in self.game_state.natter.iter().rev() {
            all_px.append(&mut paint_rect(
                (
                    (segment.coord.x as u32 * self.game_settings.grid_size as u32),
                    (segment.coord.y as u32 * self.game_settings.grid_size as u32),
                ),
                self.game_settings.grid_size as u32,
                self.game_settings.grid_size as u32,
                0xF10DF2,
            ));
        }
        all_px
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Direction {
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

impl Direction {
    fn to_heading(&self) -> (i8, i8) {
        match self {
            Direction::LEFT => (-1, 0),
            Direction::RIGHT => (1, 0),
            Direction::DOWN => (0, 1),
            Direction::UP => (0, -1),
        }
    }
    fn opposite(&self) -> Self {
        match self {
            Self::LEFT => Self::RIGHT,
            Self::RIGHT => Self::LEFT,
            Self::UP => Self::DOWN,
            Self::DOWN => Self::UP,
        }
    }
}
#[derive(Debug)]
pub struct GameSettings {
    pub bounds: Coordinate,
    natter_init_length: usize,
    pub grid_size: u8,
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
