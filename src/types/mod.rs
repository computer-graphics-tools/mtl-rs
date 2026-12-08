mod contention_relief;
mod origin;
mod region;
mod resource_id;
mod sample_position;
mod size;

pub use contention_relief::MTLContentionRelief;
pub use origin::MTLOrigin;
pub use region::MTLRegion;
pub use resource_id::MTLResourceID;
pub use sample_position::MTLSamplePosition;
pub use size::MTLSize;

/// A floating-point coordinate in an abstract 2D space.
///
/// The space the coordinate exists in depends on where it is used.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlcoordinate2d?language=objc)
pub type MTLCoordinate2D = MTLSamplePosition;
