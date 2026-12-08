use objc2::{Encode, Encoding, RefEncode};

/// Options for selecting and filtering between mipmap levels (from `MTLSamplerMipFilter`).
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlsamplermipfilter?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLSamplerMipFilter(pub usize);

impl MTLSamplerMipFilter {
    /// The texture is sampled as if it only had a single mipmap level. All samples are read from level 0.
    pub const NOT_MIPMAPPED: Self = Self(0);
    /// The nearest mipmap level is selected.
    pub const NEAREST: Self = Self(1);
    /// If the filter falls between levels, both levels are sampled, and their results linearly interpolated between
    /// levels.
    pub const LINEAR: Self = Self(2);
}

unsafe impl Encode for MTLSamplerMipFilter {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLSamplerMipFilter {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
