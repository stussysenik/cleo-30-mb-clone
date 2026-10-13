/// Pattern module: 2D garment pieces and their relationships.
///
/// A "pattern" is a collection of flat 2D shapes (pieces) that will be
/// stitched together and simulated in 3D. Think of it like a sewing pattern
/// you'd buy at a fabric store — but digital.

pub mod piece;
pub mod stitch;

pub use piece::Piece;
pub use stitch::Stitch;

use glam::Vec2;

/// A complete garment pattern: pieces + stitches between them.
///
/// This is the top-level data model. The simulation reads from this
/// to build the 3D cloth mesh.
#[derive(Clone, Debug, Default)]
pub struct Pattern {
    pub pieces: Vec<Piece>,
    pub stitches: Vec<Stitch>,
}

impl Pattern {
    /// Create an empty pattern.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a piece to the pattern.
    pub fn add_piece(&mut self, piece: Piece) -> usize {
        self.pieces.push(piece);
        self.pieces.len() - 1
    }

    /// Add a stitch between two edges.
    pub fn add_stitch(&mut self, stitch: Stitch) {
        self.stitches.push(stitch);
    }

    /// Create a simple t-shirt pattern (front, back, two sleeves).
    ///
    /// This is the "hello world" of garment design — useful for testing
    /// and as a starting point for customization.
    pub fn t_shirt() -> Self {
        let mut pattern = Self::new();

        // Front panel
        let front = Piece::rect(
            Vec2::new(-15.0, -35.0),
            30.0,
            50.0,
            piece::Side::Front,
        );
        let front_id = pattern.add_piece(front);

        // Back panel
        let back = Piece::rect(
            Vec2::new(-15.0, 15.0),
            30.0,
            50.0,
            piece::Side::Back,
        );
        let back_id = pattern.add_piece(back);

        // Left sleeve
        let left_sleeve = Piece::rect(
            Vec2::new(-35.0, -25.0),
            20.0,
            30.0,
            piece::Side::Left,
        );
        let left_id = pattern.add_piece(left_sleeve);

        // Right sleeve
        let right_sleeve = Piece::rect(
            Vec2::new(25.0, -25.0),
            20.0,
            30.0,
            piece::Side::Right,
        );
        let right_id = pattern.add_piece(right_sleeve);

        // Stitch shoulders
        pattern.add_stitch(Stitch::new(front_id, 1, back_id, 1)); // top edge
        // Stitch sides
        pattern.add_stitch(Stitch::new(front_id, 2, back_id, 2)); // right edge
        pattern.add_stitch(Stitch::new(front_id, 0, back_id, 0)); // left edge
        // Stitch sleeves
        pattern.add_stitch(Stitch::new(front_id, 3, left_id, 3)); // sleeve to front-left
        pattern.add_stitch(Stitch::new(front_id, 3, right_id, 3)); // sleeve to front-right

        pattern
    }
}
