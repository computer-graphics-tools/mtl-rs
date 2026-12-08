use objc2::{Encode, Encoding, RefEncode};

/// The source or destination factor a blend operation multiplies a color or alpha value by.
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlblendfactor?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLBlendFactor(pub usize);

impl MTLBlendFactor {
    /// A factor of 0.
    pub const ZERO: Self = Self(0);
    /// A factor of 1.
    pub const ONE: Self = Self(1);
    /// The source color.
    pub const SOURCE_COLOR: Self = Self(2);
    /// One minus the source color.
    pub const ONE_MINUS_SOURCE_COLOR: Self = Self(3);
    /// The source alpha.
    pub const SOURCE_ALPHA: Self = Self(4);
    /// One minus the source alpha.
    pub const ONE_MINUS_SOURCE_ALPHA: Self = Self(5);
    /// The destination color.
    pub const DESTINATION_COLOR: Self = Self(6);
    /// One minus the destination color.
    pub const ONE_MINUS_DESTINATION_COLOR: Self = Self(7);
    /// The destination alpha.
    pub const DESTINATION_ALPHA: Self = Self(8);
    /// One minus the destination alpha.
    pub const ONE_MINUS_DESTINATION_ALPHA: Self = Self(9);
    /// The minimum of the source alpha and one minus the destination alpha.
    pub const SOURCE_ALPHA_SATURATED: Self = Self(10);
    /// The constant blend color set on the render command encoder.
    pub const BLEND_COLOR: Self = Self(11);
    /// One minus the constant blend color.
    pub const ONE_MINUS_BLEND_COLOR: Self = Self(12);
    /// The constant blend alpha set on the render command encoder.
    pub const BLEND_ALPHA: Self = Self(13);
    /// One minus the constant blend alpha.
    pub const ONE_MINUS_BLEND_ALPHA: Self = Self(14);
    /// The second source color output by the fragment function.
    ///
    /// Availability: macOS 10.12+, iOS 11.0+
    pub const SOURCE1_COLOR: Self = Self(15);
    /// One minus the second source color.
    ///
    /// Availability: macOS 10.12+, iOS 11.0+
    pub const ONE_MINUS_SOURCE1_COLOR: Self = Self(16);
    /// The second source alpha output by the fragment function.
    ///
    /// Availability: macOS 10.12+, iOS 11.0+
    pub const SOURCE1_ALPHA: Self = Self(17);
    /// One minus the second source alpha.
    ///
    /// Availability: macOS 10.12+, iOS 11.0+
    pub const ONE_MINUS_SOURCE1_ALPHA: Self = Self(18);
    /// Defers assigning the blend factor.
    ///
    /// Until you specialize this value in the pipeline state, it behaves as [`MTLBlendFactor::ONE`] for the
    /// source RGB and alpha blend factors and as [`MTLBlendFactor::ZERO`] for the destination RGB and alpha blend
    /// factors.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub const UNSPECIALIZED: Self = Self(19);
}

unsafe impl Encode for MTLBlendFactor {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLBlendFactor {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
