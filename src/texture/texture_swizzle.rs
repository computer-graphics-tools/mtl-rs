use objc2::{Encode, Encoding, RefEncode};

/// The source of a color channel when reading or sampling from a texture (from `MTLTextureSwizzle`).
///
/// Availability: macOS 10.15+, iOS 13.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltextureswizzle?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLTextureSwizzle(pub u8);

impl MTLTextureSwizzle {
    /// The channel reads as zero.
    pub const ZERO: Self = Self(0);
    /// The channel reads as one.
    pub const ONE: Self = Self(1);
    /// The channel reads the red channel of the texture.
    pub const RED: Self = Self(2);
    /// The channel reads the green channel of the texture.
    pub const GREEN: Self = Self(3);
    /// The channel reads the blue channel of the texture.
    pub const BLUE: Self = Self(4);
    /// The channel reads the alpha channel of the texture.
    pub const ALPHA: Self = Self(5);
}

unsafe impl Encode for MTLTextureSwizzle {
    const ENCODING: Encoding = u8::ENCODING;
}

unsafe impl RefEncode for MTLTextureSwizzle {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
