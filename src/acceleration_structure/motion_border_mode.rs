use objc2::{Encode, Encoding, RefEncode};

/// Describes what happens to the object before the first motion key and after the last motion key.
///
/// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlmotionbordermode?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLMotionBorderMode(pub u32);

impl MTLMotionBorderMode {
    /// Motion is stopped (default).
    pub const CLAMP: Self = Self(0);
    /// Object disappears.
    pub const VANISH: Self = Self(1);
}

unsafe impl Encode for MTLMotionBorderMode {
    const ENCODING: Encoding = u32::ENCODING;
}

unsafe impl RefEncode for MTLMotionBorderMode {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
