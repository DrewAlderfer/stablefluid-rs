use bevy::{ecs::query::QueryData, prelude::*};
use std::{ops::{Add, Div, Sub, Mul, Deref, DerefMut, Index, IndexMut}, process::Output, slice::SliceIndex};

pub const N: usize = 64;

pub const SIZE: usize = (N + 2) * (N + 2);

pub enum ValueType {
    UComponent,
    VComponent,
    Density,
}

#[derive(Resource)]
pub struct Viscosity(pub f32);

#[derive(Resource)]
pub struct Diffussion(pub f32);

#[derive(Component, PartialEq)]
pub enum Boundary {
    Active,
    Inactive,
}

#[derive(Component)]
pub struct Cell {
    pub i: usize,
    pub j: usize,
    pub b: Boundary,
}

impl Cell {
    pub fn new(i: usize, j: usize, b: Boundary) -> Self {
        Cell {
            i,
            j,
            b,
        }
    }
}

#[derive(Resource)]
pub struct CellSize(pub f32);

impl Default for CellSize {
    fn default() -> Self {
        CellSize(8.0)
    }
}

pub trait SimValue: Component + std::fmt::Debug {
    type Value: Copy + Add<Output = Self::Value> + Sub<Output = Self::Value> + Mul<f32, Output = Self::Value> + Div<f32, Output = Self::Value> + std::fmt::Debug;

    fn val(&self) -> Self::Value;
    fn set(&mut self, value: Self::Value);
}

#[derive(Component, Default, Debug)]
pub struct Density(pub f32);

#[derive(Component, Default, Debug)]
pub struct Velocity(pub Vec3);

impl SimValue for Density {
    type Value = f32;

    fn val(&self) ->  Self::Value {
         self.0
    }

    fn set(&mut self, value: Self::Value) {
        self.0 = value;
    }
}

impl From<Density> for f32 {
    fn from(value: Density) -> Self {
        value.0
    }
}

impl Into<Density> for f32 {
    fn into(self) -> Density {
        Density(self)
    }
}

impl SimValue for Velocity {
    type Value = Vec3;

    fn val(&self) -> Self::Value {
        self.0
    }

    fn set(&mut self, value: Vec3) {
        self.0 = value;
    }
}

// pub struct Density {
//     pub x: f32
// }
//
// impl Default for Density {
//     fn default() -> Self {
//         Self {
//             x: 0.0,
//         }
//     }
// }
//
// pub struct Velocity {
//     u: Vec3,
// }
//
// impl Default for Velocity {
//     fn default() -> Self {
//         Velocity {
//             u: Vec3::default()
//         }
//     }
// }

// GRID //
#[derive(Resource)]
pub struct Grid {
    pub data: [Entity; SIZE],
}

impl Default for Grid {
    fn default() -> Self {
        Grid { data: [Entity::PLACEHOLDER; SIZE] }
    }
}

// impl Deref for Grid {
//     type Target = [Entity; SIZE];
//
//     fn deref(&self) -> &Self::Target {
//         &self.data
//     }
// }
//
// impl DerefMut for Grid {
//     fn deref_mut(&mut self) -> &mut Self::Target {
//         &mut self.data
//     }
// }

impl<I> Index<I> for Grid
where
    I: SliceIndex<[Entity]>,
{
    type Output = I::Output;

    fn index(&self, index: I) -> & I::Output {
        & self.data[index]
    }
}

impl<I> IndexMut<I> for Grid
where
    I: SliceIndex<[Entity]>,
{
    fn index_mut(&mut self, index: I) -> &mut I::Output {
        &mut self.data[index]
    }
}


// pub struct UVel {
//     pub u: f32,
// }
//
// impl Default for UVel {
//     fn default() -> Self {
//         Self {
//             u: 0.0,
//         }
//     }
// }
//
// pub struct VVel {
//     pub v: f32,
// }
//
// impl Default for VVel {
//     fn default() -> Self {
//         Self {
//             v: 0.0,
//         }
//     }
// }

#[derive(Component)]
pub struct C<T>(T);

impl<T> C<T> {
    pub fn new(value: T) -> Self {
        C(value)
    }
}

impl<T> Deref for C<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> DerefMut for C<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Component)]
pub struct P<T>(T);

impl<T> P<T> {
    pub fn new(value: T) -> Self {
        P(value)
    }
}

impl<T> Deref for P<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> DerefMut for P<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
