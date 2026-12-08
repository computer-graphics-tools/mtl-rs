use objc2::{Encode, Encoding, RefEncode};

/// The integer type of the values in an index buffer.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlindextype?language=objc)
///
/// Availability: macOS 10.11+, iOS 8.0+
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLIndexType(pub usize);

impl MTLIndexType {
    /// 16-bit unsigned integer indices.
    pub const UINT16: Self = Self(0);
    /// 32-bit unsigned integer indices.
    pub const UINT32: Self = Self(1);
}

unsafe impl Encode for MTLIndexType {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLIndexType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
