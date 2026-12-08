use objc2::{Encode, Encoding, RefEncode};

/// How a blend combines the weighted source and destination values.
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlblendoperation?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLBlendOperation(pub usize);

impl MTLBlendOperation {
    /// Adds the weighted source and destination values.
    pub const ADD: Self = Self(0);
    /// Subtracts the weighted destination value from the weighted source value.
    pub const SUBTRACT: Self = Self(1);
    /// Subtracts the weighted source value from the weighted destination value.
    pub const REVERSE_SUBTRACT: Self = Self(2);
    /// The minimum of the source and destination values.
    pub const MIN: Self = Self(3);
    /// The maximum of the source and destination values.
    pub const MAX: Self = Self(4);
    /// Defers assigning the blend operation.
    ///
    /// Until you specialize this value in the pipeline state, it behaves as [`MTLBlendOperation::ADD`].
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub const UNSPECIALIZED: Self = Self(5);
}

unsafe impl Encode for MTLBlendOperation {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLBlendOperation {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
