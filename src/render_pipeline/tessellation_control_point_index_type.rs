use objc2::{Encode, Encoding, RefEncode};

/// The type of the control point indices for an indexed tessellation draw.
///
/// Availability: macOS 10.12+, iOS 10.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltessellationcontrolpointindextype?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLTessellationControlPointIndexType(pub usize);

impl MTLTessellationControlPointIndexType {
    /// No control point index buffer; used with non-indexed patch draws.
    pub const NONE: Self = Self(0);
    /// 16-bit unsigned integer indices.
    pub const UINT16: Self = Self(1);
    /// 32-bit unsigned integer indices.
    pub const UINT32: Self = Self(2);
}

unsafe impl Encode for MTLTessellationControlPointIndexType {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLTessellationControlPointIndexType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
