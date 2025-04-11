use std::ops::{Index, IndexMut};

use bevy::prelude::*;
use crate::fluid::types::*;

#[allow(non_snake_case)]
pub fn X(i: usize, j: usize) -> usize {
    i + j * N
}

// pub fn diffusion<'a>(
//     n: usize,
//     b: usize,
//     mut sim: ResMut<'a, Simulation>,
//     x_type: ValueType,
//     diff: &f32,
//     dt: &f32
// ) -> ResMut<'a, Simulation> {
//
//     let (mut x, x0) = match x_type {
//         ValueType::Density => (sim.d, sim.d_prev),
//         ValueType::UComponent => (sim.u, sim.u_prev),
//         ValueType::VComponent => (sim.v, sim.v_prev),
//     };
//
//     let a = dt * diff * ((n * n) as f32);
//
//     for _ in 0..10 {
//         for i in 1..n {
//             for j in 1..n {
//                 x[X(i, j)] = (x0[X(i, j)] + a * (x[X(i - 1, j)] + x[X(i + 1, j)] +
//                                                 x[X(i, j - 1)] + x[X(i, j + 1)])) / (1.0 + 4.0 * a);
//             }
//         }
//         set_bnd(b, x);
//     }
//
//     return sim
// }
//
// pub fn advect<'a>(
//     n: usize,
//     b: usize,
//     d_type: ValueType,
//     dt: &f32,
// ) -> ResMut<'a, Simulation>   {
//     let (mut d, d0) = match d_type {
//         ValueType::Density => (sim.d, sim.d_prev),
//         ValueType::UComponent => (sim.u, sim.u_prev),
//         ValueType::VComponent => (sim.v, sim.v_prev),
//     };
//
//     let dt0 = dt * (n as f32);
//
//     for i in 1..=n {
//         for j in 1..=n {
//             let x = (i as f32) - dt0 * sim.u[X(i, j)];
//             let y = (j as f32) - dt0 * sim.v[X(i, j)];
//
//             let x = if x < 0.5 { 0.5 } else if x > (n as f32) + 0.5 { (n as f32) + 0.5 } else { x };
//             let y = if y < 0.5 { 0.5 } else if y > (n as f32) + 0.5 { (n as f32) + 0.5 } else { y };
//
//             let (i0, j0) = (x as usize, y as usize);
//             let (i1, j1) = (i0 + 1, j0 + 1);
//
//             let (s1, t1) = (x - (i0 as f32), y - (j0 as f32));
//             let (s0, t0) = (1.0 - s1, 1.0 - t1);
//
//             d[X(i, j)] = s0 * (t0 * d0[X(i0, j0)] + t1 * d0[X(i0, j1)]) +
//                          s1 * (t0 * d0[X(i1, j0)] + t1 * d0[X(i1, j1)]);
//         }
//     }
//     set_bnd(b, d);
//
//     return sim
// }
//
// /// Swaps two mutable slices
// pub fn swap<'a>(
//     sim: ResMut<Simulation>,
//     value_type: ValueType
// ) -> ResMut<Simulation>   {
//     let (mut a, mut b) = match value_type {
//         ValueType::Density => (sim.d, sim.d_prev),
//         ValueType::UComponent => (sim.u, sim.u_prev),
//         ValueType::VComponent => (sim.v, sim.v_prev),
//     };
//
//     assert_eq!(a.len(), b.len(), "Slices must have the same length");
//
//     std::mem::swap(&mut a, &mut b);
//
//     return sim
// }
//
//
// pub fn set_bnd(b: usize, mut x: [f32; SIZE]){
//     for i in 1..=N {
//             // Left and right boundaries
//             x[X(0, i)] = if b == 1 { -x[X(1, i)] } else { x[X(1, i)] };
//             x[X(N + 1, i)] = if b == 1 { -x[X(N, i)] } else { x[X(N, i)] };
//
//             // Top and bottom boundaries
//             x[X(i, 0)] = if b == 2 { -x[X(i, 1)] } else { x[X(i, 1)] };
//             x[X(i, N + 1)] = if b == 2 { -x[X(i, N)] } else { x[X(i, N)] };
//         }
//
//     // Corners
//     x[X(0, 0)] = 0.5 * (x[X(1, 0)] + x[X(0, 1)]);
//     x[X(0, N + 1)] = 0.5 * (x[X(1, N + 1)] + x[X(0, N)]);
//     x[X(N + 1, 0)] = 0.5 * (x[X(N, 0)] + x[X(N + 1, 1)]);
//     x[X(N + 1, N + 1)] = 0.5 * (x[X(N, N + 1)] + x[X(N + 1, N)]);
// }
