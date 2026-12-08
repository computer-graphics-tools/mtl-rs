use objc2::{Encode, Encoding, RefEncode};

/// Configures how the sampler aggregates contributing samples to a final value (from `MTLSamplerReductionMode`).
///
/// Availability: macOS 26.0+, iOS 26.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlsamplerreductionmode?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLSamplerReductionMode(pub usize);

impl MTLSamplerReductionMode {
    /// A reduction mode that adds together the product of each contributing sample value by its weight.
    pub const WEIGHTED_AVERAGE: Self = Self(0);
    /// A reduction mode that finds the minimum contributing sample value by separately evaluating each channel.
    pub const MINIMUM: Self = Self(1);
    /// A reduction mode that finds the maximum contributing sample value by separately evaluating each channel.
    pub const MAXIMUM: Self = Self(2);
}

unsafe impl Encode for MTLSamplerReductionMode {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLSamplerReductionMode {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
