/// Stitches: connections between pattern piece edges.
///
/// A stitch says "these two edges should be sewn together." During
/// simulation, stitched particles are constrained to stay at the same
/// position — effectively welding the cloth together.

use super::piece::Piece;

/// A stitch between two edges of (possibly different) pieces.
#[derive(Clone, Debug)]
pub struct Stitch {
    /// First piece index.
    pub piece_a: usize,
    /// Edge index on piece A.
    pub edge_a: usize,

    /// Second piece index.
    pub piece_b: usize,
    /// Edge index on piece B.
    pub edge_b: usize,
}

impl Stitch {
    /// Create a new stitch between two edges.
    pub fn new(piece_a: usize, edge_a: usize, piece_b: usize, edge_b: usize) -> Self {
        Self {
            piece_a,
            edge_a,
            piece_b,
            edge_b,
        }
    }

    /// Get the particle indices along this edge for a given piece.
    ///
    /// These are indices into the piece's `grid_points()` array.
    pub fn edge_particles(_piece: &Piece, edge: usize, resolution: u32) -> Vec<usize> {
        let n = resolution as usize;
        let per_edge = n + 1;

        match edge {
            // Bottom edge
            0 => (0..per_edge).collect(),
            // Right edge
            1 => (0..per_edge).map(|i| i * (n + 1) + n).collect(),
            // Top edge
            2 => (0..per_edge).map(|i| n * (n + 1) + i).collect(),
            // Left edge
            3 => (0..per_edge).map(|i| i * (n + 1)).collect(),
            _ => panic!("Invalid edge index: {edge}"),
        }
    }
}
