use objc2::{Encode, Encoding, RefEncode};

/// How often a function fetches new data from a stage input buffer.
///
/// The per-vertex, per-instance and per-patch cases apply to vertex functions only; the thread position cases
/// apply to compute functions only.
///
/// Availability: macOS 10.12+, iOS 10.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlstepfunction?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLStepFunction(pub usize);

impl MTLStepFunction {
    /// The data stays the same for all invocations.
    pub const CONSTANT: Self = Self(0);
    /// The vertex function fetches new data for each vertex.
    pub const PER_VERTEX: Self = Self(1);
    /// The vertex function fetches new data for each instance.
    pub const PER_INSTANCE: Self = Self(2);
    /// The vertex function fetches new data for each patch.
    pub const PER_PATCH: Self = Self(3);
    /// The vertex function fetches new data for each patch control point.
    pub const PER_PATCH_CONTROL_POINT: Self = Self(4);
    /// The compute function fetches new data based on the thread's x position in the grid.
    pub const THREAD_POSITION_IN_GRID_X: Self = Self(5);
    /// The compute function fetches new data based on the thread's y position in the grid.
    pub const THREAD_POSITION_IN_GRID_Y: Self = Self(6);
    /// The compute function fetches new data through an index buffer read at the thread's x position in the grid.
    pub const THREAD_POSITION_IN_GRID_X_INDEXED: Self = Self(7);
    /// The compute function fetches new data through an index buffer read at the thread's y position in the grid.
    pub const THREAD_POSITION_IN_GRID_Y_INDEXED: Self = Self(8);
}

unsafe impl Encode for MTLStepFunction {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLStepFunction {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
