use objc2::{Encode, Encoding, RefEncode};

/// How the tessellator partitions patch edges according to the tessellation factors.
///
/// Availability: macOS 10.12+, iOS 10.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltessellationpartitionmode?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLTessellationPartitionMode(pub usize);

impl MTLTessellationPartitionMode {
    /// Rounds factors up to the next power of two.
    pub const POW2: Self = Self(0);
    /// Rounds factors up to the next integer.
    pub const INTEGER: Self = Self(1);
    /// Rounds factors up to the next odd integer, with fractional segments.
    pub const FRACTIONAL_ODD: Self = Self(2);
    /// Rounds factors up to the next even integer, with fractional segments.
    pub const FRACTIONAL_EVEN: Self = Self(3);
}

unsafe impl Encode for MTLTessellationPartitionMode {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLTessellationPartitionMode {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
