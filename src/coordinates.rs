use derive_more::{Add, From};
use serde::Deserialize;
use std::ops::Rem;

// TODO remove heading and voerwrite add traits
#[derive(Debug, Clone, Add, Eq, PartialEq, Deserialize)]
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
