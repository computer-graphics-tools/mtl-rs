use objc2::{Encode, Encoding, RefEncode};

/// The color channels a render pipeline writes to a color attachment.
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlcolorwritemask?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLColorWriteMask(pub u64);

bitflags::bitflags! {
    impl MTLColorWriteMask: u64 {
        /// Writes no channels.
        const None = 0;
        /// Writes the red channel.
        const Red = 0x1<<3;
        /// Writes the green channel.
        const Green = 0x1<<2;
        /// Writes the blue channel.
        const Blue = 0x1<<1;
        /// Writes the alpha channel.
        const Alpha = 0x1<<0;
        /// Writes all channels.
        const All = 0xF;
        /// Defers assigning the color write mask.
        ///
        /// Until you specialize this value in the pipeline state, it behaves as [`MTLColorWriteMask::All`].
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        const Unspecialized = 0x10;
    }
}

unsafe impl Encode for MTLColorWriteMask {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLColorWriteMask {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
