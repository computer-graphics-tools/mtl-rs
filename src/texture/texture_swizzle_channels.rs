use objc2::{Encode, Encoding, RefEncode};

use crate::texture::MTLTextureSwizzle;

/// Channel swizzle to use when reading or sampling from a texture (from `MTLTextureSwizzleChannels`).
///
/// Availability: macOS 10.15+, iOS 13.0+
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MTLTextureSwizzleChannels {
    /// The source of the red channel.
    pub red: MTLTextureSwizzle,
    /// The source of the green channel.
    pub green: MTLTextureSwizzle,
    /// The source of the blue channel.
    pub blue: MTLTextureSwizzle,
    /// The source of the alpha channel.
    pub alpha: MTLTextureSwizzle,
}

unsafe impl Encode for MTLTextureSwizzleChannels {
    const ENCODING: Encoding = Encoding::Struct(
        "?",
        &[
            MTLTextureSwizzle::ENCODING,
            MTLTextureSwizzle::ENCODING,
            MTLTextureSwizzle::ENCODING,
            MTLTextureSwizzle::ENCODING,
        ],
    );
}

unsafe impl RefEncode for MTLTextureSwizzleChannels {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

impl MTLTextureSwizzleChannels {
    /// Creates a channel mapping.
    ///
    /// This is the Rust equivalent of Metal's
    /// `MTLTextureSwizzleChannelsMake` inline helper.
    pub const fn new(
        red: MTLTextureSwizzle,
        green: MTLTextureSwizzle,
        blue: MTLTextureSwizzle,
        alpha: MTLTextureSwizzle,
    ) -> Self {
        Self {
            red,
            green,
            blue,
            alpha,
        }
    }

    /// Metal's default red, green, blue, alpha channel mapping (`MTLTextureSwizzleChannelsDefault`).
    pub const DEFAULT: Self =
        Self::new(MTLTextureSwizzle::RED, MTLTextureSwizzle::GREEN, MTLTextureSwizzle::BLUE, MTLTextureSwizzle::ALPHA);
}

impl Default for MTLTextureSwizzleChannels {
    fn default() -> Self {
        Self::DEFAULT
    }
}
