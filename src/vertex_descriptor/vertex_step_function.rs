use objc2::{Encode, Encoding, RefEncode};

/// How often a vertex function fetches new attribute data from a vertex buffer.
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlvertexstepfunction?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLVertexStepFunction(pub usize);

impl MTLVertexStepFunction {
    /// The data stays the same for all vertices and instances.
    pub const CONSTANT: Self = Self(0);
    /// The function fetches new data for each vertex.
    pub const PER_VERTEX: Self = Self(1);
    /// The function fetches new data for each instance.
    pub const PER_INSTANCE: Self = Self(2);
    /// The function fetches new data for each patch.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    pub const PER_PATCH: Self = Self(3);
    /// The function fetches new data for each patch control point.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    pub const PER_PATCH_CONTROL_POINT: Self = Self(4);
}

unsafe impl Encode for MTLVertexStepFunction {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLVertexStepFunction {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
