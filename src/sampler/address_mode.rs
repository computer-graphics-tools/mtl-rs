use objc2::{Encode, Encoding, RefEncode};

/// Options for what value is returned when a fetch falls outside the bounds of a texture (from `MTLSamplerAddressMode`).
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlsampleraddressmode?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLSamplerAddressMode(pub usize);

impl MTLSamplerAddressMode {
    /// Texture coordinates will be clamped between 0 and 1.
    pub const CLAMP_TO_EDGE: Self = Self(0);
    /// Mirror the texture while coordinates are within -1..1, and clamp to edge when outside.
    ///
    /// Availability: macOS 10.11+, iOS 14.0+, tvOS 16.0+
    pub const MIRROR_CLAMP_TO_EDGE: Self = Self(1);
    /// Wrap to the other side of the texture, effectively ignoring fractional parts of the texture coordinate.
    pub const REPEAT: Self = Self(2);
    /// Between -1 and 1 the texture is mirrored across the 0 axis. The image is repeated outside of that range.
    pub const MIRROR_REPEAT: Self = Self(3);
    /// Returns transparent zero (0,0,0,0) for images with an alpha channel, and opaque zero (0,0,0,1) for images
    /// without an alpha channel.
    pub const CLAMP_TO_ZERO: Self = Self(4);
    /// Returns the value specified by [`MTLSamplerDescriptor::border_color`](crate::MTLSamplerDescriptor::border_color).
    ///
    /// Availability: macOS 10.12+, iOS 14.0+, tvOS 16.0+
    pub const CLAMP_TO_BORDER_COLOR: Self = Self(5);
}

unsafe impl Encode for MTLSamplerAddressMode {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLSamplerAddressMode {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
