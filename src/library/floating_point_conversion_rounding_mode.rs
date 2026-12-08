use objc2::{Encode, Encoding, RefEncode};

/// The rounding mode for narrowing floating-point conversions.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlfloatingpointconversionroundingmode?language=objc)
#[repr(i64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLFloatingPointConversionRoundingMode {
    /// Round to nearest, ties to even; the default IEEE 754 rounding mode.
    ToNearestEven = 0,
    /// Round toward zero.
    TowardZero = 1,
}

unsafe impl Encode for MTLFloatingPointConversionRoundingMode {
    const ENCODING: Encoding = i64::ENCODING;
}

unsafe impl RefEncode for MTLFloatingPointConversionRoundingMode {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
