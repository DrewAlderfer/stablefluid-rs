use bevy::{ecs::system::QueryLens, prelude::*};
use types::*;
use simulation::X;
use crate::ui::MousePosition;

mod grid;
mod simulation;
pub mod types;

pub struct FluidPlugin;

impl Plugin for FluidPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CellSize>();
        app.insert_resource(Grid::default());
        app.insert_resource(Viscosity(0.5));
        app.insert_resource(Diffussion(0.001));
        app.add_systems(Startup, init_test);
        app.add_systems(FixedUpdate, (advect::<Density>.before(diffusion::<Density>), diffusion::<Density>));
        app.add_systems(PreUpdate, (update_colors, add_source));
    }
}


fn init_test(
    size: Res<CellSize>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut grid: ResMut<Grid>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut commands: Commands,
)   {

    let color1 = Color::Hsla(Hsla::new(100.0, 0.25, 0.25, 1.0));
    let mat1 = materials.add(color1);

    let shape = meshes.add(Rectangle::new(size.0, size.0));

    for i in 0..=N+1 {
        for j in 0..=N+1 {


            let b = if i == 1 || j == 1 { 
                Boundary::Active
            } else { Boundary::Inactive };

            grid[X(i, j)] = commands.spawn((
                    Mesh2d(shape.clone()),
                    MeshMaterial2d(mat1.clone()),
                    Transform::from_xyz((i as f32) * size.0, (j as f32) * size.0, 0.0),
                    b,
                    C::new(Density::default()),
                    P::new(Density::default()),
                    C::new(Velocity::default()),
                    P::new(Velocity::default()),
                )).id();
        }
    }
}

pub fn diffusion<V>(
    mut query: Query<(&mut C<V>, & P<V>, & Boundary)>,
    grid: Res<Grid>,
    diff: Res<Diffussion>,
    time: Res<Time<Fixed>>
)
where
    V: SimValue,
{
    let dt = time.delta_secs();
    let a = dt * diff.0 * ((N * N) as f32);

    // Gauss-Seidel
    for _ in 0..6 {
        for i in 1..=N {
            for j in 1..=N {

                let [(mut x, x0, b),
                     (mut north, _, _),
                     (mut south, _, _),
                     (mut east, _, _),
                     (mut west, _, _)] = query.get_many_mut([grid[X(i, j)],
                                                            grid[X(i + 1, j)],
                                                            grid[X(i - 1, j)],
                                                            grid[X(i, j - 1)],
                                                            grid[X(i, j + 1)]]).unwrap();

                x.set((x0.val() + (south.val() + north.val() + east.val() + west.val()) * a) / ((1.0 + 4.0) * a));

                if *b == Boundary::Active {
                    if      i == 1 { south.set(x.val()) } 
                    else if j == 1 { east.set(x.val()) }
                    else if i == N { north.set(x.val()) }
                    else if j == N { west.set(x.val()) }
                }
            }
        }
    }
}





pub fn advect<T>(
    mut query: Query<&mut C<T>>,
    alt_query: Query<(&C<Velocity>, &P<T>)>,
    grid: Res<Grid>,
    time: Res<Time<Fixed>>,
)
    where
        T: SimValue,
{
    let dt = time.delta_secs();

    let dt0 = dt * (N as f32);

    for i in 1..=N {
        for j in 1..=N {

            let x = (i as f32) - alt_query.get(grid[X(i, j)]).unwrap().0.val().x * dt0;
            let y = (j as f32) - alt_query.get(grid[X(i, j)]).unwrap().0.val().y * dt0;

            let x = if x < 0.5 { 0.5 } else if x > (N as f32) + 0.5 { (N as f32) } else { x };
            let y = if y < 0.5 { 0.5 } else if y > (N as f32) + 0.5 { (N as f32) + 0.5 } else { y };

            let (i0, j0) = (x as usize, y as usize);
            let (i1, j1) = (i0 + 1, j0 + 1);

            let (s1, t1) = (x - (i0 as f32), y - (j0 as f32));
            let (s0, t0) = (1.0 - s1, 1.0 - t1);

            let [(_, d0), (_, d1), (_, d2), (_, d3)] = alt_query.get_many([ grid[X(i0, j0)],
                                                                            grid[X(i0, j1)],
                                                                            grid[X(i1, j0)],
                                                                            grid[X(i1, j1)]]).unwrap();

            let mut d = query.get_mut(grid[X(i, j)]).unwrap();

            d.set((d0.val() * t0 + d1.val() * t1) * s0 + 
                  (d2.val() * t0 + d3.val() * t1) * s1);
        }
    }
}

fn add_source(
    mut query: Query<(&mut P<Density>, &mut P<Velocity>)>,
    cursor: Res<MousePosition>,
    grid: Res<Grid>,
)   {
    let (x, y) = ((cursor.cur.x / 8.0) as usize, (cursor.cur.y / 8.0) as usize);
    query.get_mut(grid[X(x, y)]).unwrap().0.0 += 1.0;
    query.get_mut(grid[X(x, y)]).unwrap().1.0 += cursor.vel;
}


pub fn update_colors(
    mut query: Query<(& C<Density>, &mut MeshMaterial2d<ColorMaterial>)>,
    mut materials: ResMut<Assets<ColorMaterial>>,
)   {
    for (x, mut color) in query.iter_mut() {
        let s = (3.0 / (4.0 + 4.0 * x.0.powf(-2.0))) + 0.25;
        let l = (1.0 / (2.0 + 2.0 * x.0.powf(-2.0))) + 0.25;

        let new_color = Color::Hsla(Hsla::new(100.0, s, l, 1.0));
        color.0 = materials.add(new_color);
    }
}


