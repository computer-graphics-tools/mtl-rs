use objc2::{Encode, Encoding, RefEncode};

/// Options for filtering texels within a mip level (from `MTLSamplerMinMagFilter`).
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlsamplerminmagfilter?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLSamplerMinMagFilter(pub usize);

impl MTLSamplerMinMagFilter {
    /// Select the single texel nearest to the sample point.
    pub const NEAREST: Self = Self(0);
    /// Select two texels in each dimension, and interpolate linearly between them.
    ///
    /// Not all devices support linear filtering for all formats. Integer textures can not use linear filtering on any
    /// device, and only some devices support linear filtering of float textures.
    pub const LINEAR: Self = Self(1);
}

unsafe impl Encode for MTLSamplerMinMagFilter {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLSamplerMinMagFilter {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
