/// A single 2D pattern piece.
///
/// A pattern piece is a flat polygon — like one piece of a sewing pattern.
/// Each piece has an outline (polygon vertices) and an optional grid of
/// internal points that will become the cloth simulation particles.

use glam::Vec2;

/// Which body side this piece is meant for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Front,
    Back,
    Left,
    Right,
}

/// A 2D pattern piece: a polygon outline with a simulation grid.
#[derive(Clone, Debug)]
pub struct Piece {
    /// Which side of the body this piece covers.
    pub side: Side,

    /// The 2D outline of this piece (in pattern space, centimeters).
    pub outline: Vec<Vec2>,

    /// Grid resolution: how many particles per side of the piece grid.
    /// Higher = finer simulation, more expensive.
    pub resolution: u32,

    /// Color for rendering this piece in the 2D view.
    pub color: [f32; 3],
}

impl Piece {
    /// Create a rectangular pattern piece.
    ///
    /// `origin` is the bottom-left corner, `width` and `height` in cm.
    pub fn rect(origin: Vec2, width: f32, height: f32, side: Side) -> Self {
        Self {
            side,
            outline: vec![
                origin,
                origin + Vec2::new(width, 0.0),
                origin + Vec2::new(width, height),
                origin + Vec2::new(0.0, height),
            ],
            resolution: 10,
            color: match side {
                Side::Front => [0.85, 0.35, 0.35],
                Side::Back => [0.35, 0.35, 0.85],
                Side::Left => [0.35, 0.85, 0.35],
                Side::Right => [0.85, 0.85, 0.35],
            },
        }
    }

    /// Generate a regular grid of particle positions for this piece.
    ///
    /// For a rectangular piece, this is straightforward. For irregular
    /// polygons you'd use tessellation — but rectangles keep it simple.
    pub fn grid_points(&self) -> Vec<Vec2> {
        let n = self.resolution as usize;
        let mut points = Vec::with_capacity((n + 1) * (n + 1));

        // Find bounding box of the outline
        let min_x = self.outline.iter().map(|p| p.x).fold(f32::INFINITY, f32::min);
        let max_x = self.outline.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max);
        let min_y = self.outline.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
        let max_y = self.outline.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);

        for j in 0..=n {
            for i in 0..=n {
                let t_x = i as f32 / n as f32;
                let t_y = j as f32 / n as f32;
                points.push(Vec2::new(
                    min_x + t_x * (max_x - min_x),
                    min_y + t_y * (max_y - min_y),
                ));
            }
        }
        points
    }

    /// Generate triangle indices for the grid mesh.
    ///
    /// Returns indices into the `grid_points()` array forming triangles.
    pub fn grid_indices(&self) -> Vec<u16> {
        let n = self.resolution as u16;
        let mut indices = Vec::new();

        for j in 0..n {
            for i in 0..n {
                let base = j * (n + 1) + i;
                // Two triangles per grid cell
                indices.push(base);
                indices.push(base + 1);
                indices.push(base + n + 1);
                indices.push(base + 1);
                indices.push(base + n + 2);
                indices.push(base + n + 1);
            }
        }
        indices
    }

    /// Get the edges of this piece as pairs of vertex indices.
    ///
    /// Edge 0 = bottom, 1 = right, 2 = top, 3 = left (for rectangles).
    pub fn edges(&self) -> Vec<(usize, usize)> {
        let count = self.outline.len();
        (0..count).map(|i| (i, (i + 1) % count)).collect()
    }
}
