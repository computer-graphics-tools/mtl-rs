use objc2::{Encode, Encoding, RefEncode};

/// The comparison a depth or stencil test, or a comparison sampler, performs between a new value and a stored value.
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlcomparefunction?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLCompareFunction(pub usize);

impl MTLCompareFunction {
    /// The test never passes.
    pub const NEVER: Self = Self(0);
    /// The test passes if the new value is less than the stored value.
    pub const LESS: Self = Self(1);
    /// The test passes if the new value equals the stored value.
    pub const EQUAL: Self = Self(2);
    /// The test passes if the new value is less than or equal to the stored value.
    pub const LESS_EQUAL: Self = Self(3);
    /// The test passes if the new value is greater than the stored value.
    pub const GREATER: Self = Self(4);
    /// The test passes if the new value differs from the stored value.
    pub const NOT_EQUAL: Self = Self(5);
    /// The test passes if the new value is greater than or equal to the stored value.
    pub const GREATER_EQUAL: Self = Self(6);
    /// The test always passes.
    pub const ALWAYS: Self = Self(7);
}

unsafe impl Encode for MTLCompareFunction {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLCompareFunction {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
