use objc2::{Encode, Encoding, RefEncode};

/// The support level for read-write texture formats.
///
/// Availability: macOS 10.13+, iOS 11.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlreadwritetexturetier?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLReadWriteTextureTier(pub u64);

impl MTLReadWriteTextureTier {
    /// No read-write texture support.
    pub const NONE: Self = Self(0);
    /// Tier 1 read-write texture support.
    pub const TIER1: Self = Self(1);
    /// Tier 2 read-write texture support.
    pub const TIER2: Self = Self(2);
}

unsafe impl Encode for MTLReadWriteTextureTier {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLReadWriteTextureTier {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
