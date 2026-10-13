/// Rendering: GPU pipelines for 2D patterns and 3D cloth.
///
/// Two render modes:
/// - **Pattern view**: 2D top-down view of flat pattern pieces
/// - **3D view**: The simulated garment draped on an avatar

pub mod cloth;
pub mod pattern_2d;
pub mod camera;

pub use camera::Camera3D;
pub use cloth::ClothRenderer;
pub use pattern_2d::PatternRenderer;
