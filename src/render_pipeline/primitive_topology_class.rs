use objc2::{Encode, Encoding, RefEncode};

/// The class of primitives a render pipeline rasterizes.
///
/// Availability: macOS 10.11+, iOS 12.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlprimitivetopologyclass?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLPrimitiveTopologyClass(pub usize);

impl MTLPrimitiveTopologyClass {
    /// The topology is not specified.
    pub const UNSPECIFIED: Self = Self(0);
    /// Point primitives.
    pub const POINT: Self = Self(1);
    /// Line primitives.
    pub const LINE: Self = Self(2);
    /// Triangle primitives.
    pub const TRIANGLE: Self = Self(3);
}

unsafe impl Encode for MTLPrimitiveTopologyClass {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLPrimitiveTopologyClass {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
