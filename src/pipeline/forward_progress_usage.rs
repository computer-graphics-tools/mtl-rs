use objc2::{Encode, Encoding, RefEncode};

/// The forward progress guarantee a compute pipeline requires.
///
/// Availability: macOS 27.0+, iOS 27.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlforwardprogressusage?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLForwardProgressUsage(pub i64);

impl MTLForwardProgressUsage {
    /// Uses automatic forward progress usage.
    pub const AUTOMATIC: Self = Self(0);
    /// Uses weak forward progress.
    pub const WEAK: Self = Self(1);
    /// Uses SIMD-group-parallel forward progress.
    pub const SIMD_GROUP_PARALLEL: Self = Self(2);
}

unsafe impl Encode for MTLForwardProgressUsage {
    const ENCODING: Encoding = i64::ENCODING;
}

unsafe impl RefEncode for MTLForwardProgressUsage {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
