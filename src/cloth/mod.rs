/// Cloth simulation: turns 2D patterns into draped 3D garments.
///
/// Uses a mass-spring model with Verlet integration. Each pattern piece
/// becomes a grid of particles connected by springs. Stitches weld
/// particles together. Gravity + collision with the body = realistic draping.

pub mod simulation;

pub use simulation::Simulation;
