use objc2::{Encode, Encoding, RefEncode};

/// Specifies the color value that will be clamped to when the sampler address mode is
/// [`MTLSamplerAddressMode::CLAMP_TO_BORDER_COLOR`](crate::MTLSamplerAddressMode::CLAMP_TO_BORDER_COLOR)
/// (from `MTLSamplerBorderColor`).
///
/// Availability: macOS 10.12+, iOS 14.0+, tvOS 16.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlsamplerbordercolor?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLSamplerBorderColor(pub usize);

impl MTLSamplerBorderColor {
    /// Returns {0,0,0,0} for clamped texture values.
    pub const TRANSPARENT_BLACK: Self = Self(0);
    /// Returns {0,0,0,1} for clamped texture values.
    pub const OPAQUE_BLACK: Self = Self(1);
    /// Returns {1,1,1,1} for clamped texture values.
    pub const OPAQUE_WHITE: Self = Self(2);
}

unsafe impl Encode for MTLSamplerBorderColor {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLSamplerBorderColor {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
