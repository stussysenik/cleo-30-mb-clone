/// Mass-spring cloth simulation with Verlet integration.
///
/// Each particle has a current and previous position. Forces are applied
/// implicitly through position changes (Verlet), which is stable and simple.
///
/// Springs connect adjacent particles. Stitches weld particles together.
/// Collision keeps particles outside the body avatar.

use glam::Vec3;
use crate::pattern::Pattern;

/// A cloth particle: position, previous position, and pinned state.
#[derive(Clone, Debug)]
pub struct Particle {
    pub position: Vec3,
    pub prev_position: Vec3,
    /// If true, this particle doesn't move (e.g., shoulder seams).
    pub pinned: bool,
}

/// A spring between two particles, trying to maintain rest length.
#[derive(Clone, Debug)]
pub struct Spring {
    pub a: usize,
    pub b: usize,
    pub rest_length: f32,
}

/// The cloth simulation state.
pub struct Simulation {
    /// All particles across all pattern pieces.
    pub particles: Vec<Particle>,
    /// All springs (structural + shear + bend).
    pub springs: Vec<Spring>,
    /// Stitch constraints: pairs of particle indices that must coincide.
    pub stitches: Vec<(usize, usize)>,
    /// Per-piece index ranges into the particles array.
    pub piece_ranges: Vec<(usize, usize)>,
    /// Per-piece triangle indices (local to that piece's particle range).
    pub piece_indices: Vec<Vec<u16>>,
    /// Gravity direction and magnitude.
    pub gravity: Vec3,
    /// Number of constraint solver iterations per step.
    pub iterations: usize,
    /// Damping factor (0..1, lower = more damping).
    pub damping: f32,
}

impl Simulation {
    /// Create a simulation from a pattern.
    pub fn from_pattern(pattern: &Pattern) -> Self {
        let mut particles = Vec::new();
        let mut springs = Vec::new();
        let mut piece_ranges = Vec::new();
        let mut piece_indices = Vec::new();

        // Build particles and springs for each piece
        for piece in &pattern.pieces {
            let start = particles.len();
            let points = piece.grid_points();
            let indices = piece.grid_indices();

            // Create particles at grid positions (initially flat in XY plane)
            for (i, pt) in points.iter().enumerate() {
                // Map 2D pattern coords to 3D: X stays, Y becomes Z (height),
                // initial Y (depth) is small offset based on piece side
                let depth_offset = match piece.side {
                    crate::pattern::piece::Side::Front => -2.0,
                    crate::pattern::piece::Side::Back => 2.0,
                    crate::pattern::piece::Side::Left => 0.0,
                    crate::pattern::piece::Side::Right => 0.0,
                };

                let pos = Vec3::new(pt.x * 0.05, depth_offset, pt.y * 0.05);
                particles.push(Particle {
                    position: pos,
                    prev_position: pos,
                    pinned: false,
                });

                // Pin the top row of each piece (shoulder line)
                let n = piece.resolution as usize;
                if i >= n * (n + 1) {
                    particles.last_mut().unwrap().pinned = true;
                }
            }

            // Create springs: structural (horizontal + vertical)
            let n = piece.resolution as u16;
            for j in 0..=n {
                for i in 0..=n {
                    let idx = (j * (n + 1) + i) as usize;
                    let global_idx = start + idx;

                    // Horizontal spring
                    if i < n {
                        let neighbor = global_idx + 1;
                        let rest = (particles[global_idx].position - particles[neighbor].position).length();
                        springs.push(Spring {
                            a: global_idx,
                            b: neighbor,
                            rest_length: rest,
                        });
                    }

                    // Vertical spring
                    if j < n {
                        let neighbor = global_idx + (n + 1) as usize;
                        let rest = (particles[global_idx].position - particles[neighbor].position).length();
                        springs.push(Spring {
                            a: global_idx,
                            b: neighbor,
                            rest_length: rest,
                        });
                    }

                    // Shear springs (diagonal) for stability
                    if i < n && j < n {
                        let diag = global_idx + (n + 1) as usize + 1;
                        let rest = (particles[global_idx].position - particles[diag].position).length();
                        springs.push(Spring {
                            a: global_idx,
                            b: diag,
                            rest_length: rest,
                        });
                    }
                    if i > 0 && j < n {
                        let diag = global_idx + (n + 1) as usize - 1;
                        let rest = (particles[global_idx].position - particles[diag].position).length();
                        springs.push(Spring {
                            a: global_idx,
                            b: diag,
                            rest_length: rest,
                        });
                    }
                }
            }

            piece_ranges.push((start, particles.len()));
            piece_indices.push(indices);
        }

        // Build stitch constraints
        let mut stitch_constraints = Vec::new();
        for stitch in &pattern.stitches {
            let piece_a = &pattern.pieces[stitch.piece_a];
            let piece_b = &pattern.pieces[stitch.piece_b];
            let res = piece_a.resolution;

            let edge_a = crate::pattern::stitch::Stitch::edge_particles(piece_a, stitch.edge_a, res);
            let edge_b = crate::pattern::stitch::Stitch::edge_particles(piece_b, stitch.edge_b, res);

            let range_a = piece_ranges[stitch.piece_a].0;
            let range_b = piece_ranges[stitch.piece_b].0;

            for (a, b) in edge_a.iter().zip(edge_b.iter()) {
                stitch_constraints.push((range_a + a, range_b + b));
            }
        }

        Self {
            particles,
            springs,
            stitches: stitch_constraints,
            piece_ranges,
            piece_indices,
            gravity: Vec3::new(0.0, -9.8, 0.0),
            iterations: 5,
            damping: 0.99,
        }
    }

    /// Advance the simulation by `dt` seconds.
    pub fn step(&mut self, dt: f32) {
        self.integrate(dt);
        for _ in 0..self.iterations {
            self.solve_springs();
            self.solve_stitches();
            self.collide_with_body();
        }
    }

    /// Verlet integration: apply gravity and damping.
    fn integrate(&mut self, dt: f32) {
        let dt_sq = dt * dt;
        for p in &mut self.particles {
            if p.pinned {
                continue;
            }
            let velocity = (p.position - p.prev_position) * self.damping;
            let acceleration = self.gravity;
            p.prev_position = p.position;
            p.position += velocity + acceleration * dt_sq;
        }
    }

    /// Satisfy spring constraints (keep particles at rest length).
    fn solve_springs(&mut self) {
        for spring in &self.springs {
            let a = self.particles[spring.a].position;
            let b = self.particles[spring.b].position;

            let delta = b - a;
            let dist = delta.length();
            if dist < 0.0001 {
                continue;
            }

            let diff = (dist - spring.rest_length) / dist;
            let correction = delta * 0.5 * diff;

            if !self.particles[spring.a].pinned {
                self.particles[spring.a].position += correction;
            }
            if !self.particles[spring.b].pinned {
                self.particles[spring.b].position -= correction;
            }
        }
    }

    /// Satisfy stitch constraints (weld particles together).
    fn solve_stitches(&mut self) {
        for (a, b) in &self.stitches {
            let pos_a = self.particles[*a].position;
            let pos_b = self.particles[*b].position;
            let midpoint = (pos_a + pos_b) * 0.5;

            if !self.particles[*a].pinned {
                self.particles[*a].position = midpoint;
            }
            if !self.particles[*b].pinned {
                self.particles[*b].position = midpoint;
            }
        }
    }

    /// Simple collision: keep particles outside a body approximation.
    ///
    /// The body is approximated as a series of capsules (torso, arms).
    /// This is a simplified collision — good enough for visualization.
    fn collide_with_body(&mut self) {
        for p in &mut self.particles {
            if p.pinned {
                continue;
            }

            // Torso: vertical capsule centered at origin
            let torso_radius = 1.5;
            let torso_height = 4.0;
            collide_with_capsule(
                p,
                Vec3::new(0.0, -torso_height * 0.5, 0.0),
                Vec3::new(0.0, torso_height * 0.5, 0.0),
                torso_radius,
            );

            // Head: sphere at top
            collide_with_sphere(p, Vec3::new(0.0, 2.5, 0.0), 0.8);

            // Left arm
            collide_with_capsule(
                p,
                Vec3::new(-1.8, 1.5, 0.0),
                Vec3::new(-2.5, -1.5, 0.0),
                0.4,
            );

            // Right arm
            collide_with_capsule(
                p,
                Vec3::new(1.8, 1.5, 0.0),
                Vec3::new(2.5, -1.5, 0.0),
                0.4,
            );
        }
    }
}

/// Push a particle out of a sphere if it's inside.
fn collide_with_sphere(p: &mut Particle, center: Vec3, radius: f32) {
    let delta = p.position - center;
    let dist = delta.length();
    if dist < radius {
        if dist < 0.0001 {
            p.position += Vec3::new(0.01, 0.0, 0.0);
        } else {
            p.position = center + delta.normalize() * radius;
        }
    }
}

/// Push a particle out of a capsule if it's inside.
fn collide_with_capsule(p: &mut Particle, a: Vec3, b: Vec3, radius: f32) {
    let ab = b - a;
    let ap = p.position - a;
    let t = (ap.dot(ab) / ab.dot(ab)).clamp(0.0, 1.0);
    let closest = a + ab * t;
    let delta = p.position - closest;
    let dist = delta.length();
    if dist < radius {
        if dist < 0.0001 {
            p.position += Vec3::new(0.01, 0.0, 0.0);
        } else {
            p.position = closest + delta.normalize() * radius;
        }
    }
}
