use objc2::{Encode, Encoding, RefEncode};

/// How the stencil buffer is updated for a stencil or depth test outcome.
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlstenciloperation?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLStencilOperation(pub usize);

impl MTLStencilOperation {
    /// Keeps the current stencil value.
    pub const KEEP: Self = Self(0);
    /// Sets the stencil value to zero.
    pub const ZERO: Self = Self(1);
    /// Replaces the stencil value with the stencil reference value.
    pub const REPLACE: Self = Self(2);
    /// Increments the stencil value, clamping at the maximum.
    pub const INCREMENT_CLAMP: Self = Self(3);
    /// Decrements the stencil value, clamping at zero.
    pub const DECREMENT_CLAMP: Self = Self(4);
    /// Bitwise inverts the stencil value.
    pub const INVERT: Self = Self(5);
    /// Increments the stencil value, wrapping to zero past the maximum.
    pub const INCREMENT_WRAP: Self = Self(6);
    /// Decrements the stencil value, wrapping to the maximum below zero.
    pub const DECREMENT_WRAP: Self = Self(7);
}

unsafe impl Encode for MTLStencilOperation {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLStencilOperation {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
