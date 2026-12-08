use objc2::{Encode, Encoding, RefEncode};

/// The support level for argument buffers.
///
/// Availability: macOS 10.13+, iOS 11.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlargumentbufferstier?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLArgumentBuffersTier(pub u64);

impl MTLArgumentBuffersTier {
    /// Tier 1 argument buffer support.
    pub const TIER1: Self = Self(0);
    /// Tier 2 argument buffer support.
    pub const TIER2: Self = Self(1);
}

unsafe impl Encode for MTLArgumentBuffersTier {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLArgumentBuffersTier {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
