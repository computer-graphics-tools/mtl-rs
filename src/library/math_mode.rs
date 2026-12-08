use objc2::{Encode, Encoding, RefEncode};

/// Whether the compiler can perform floating-point optimizations that may violate the IEEE 754 standard.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlmathmode?language=objc)
#[repr(i64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLMathMode {
    /// Disables unsafe floating-point optimizations.
    Safe = 0,
    /// Allows aggressive, unsafe floating-point optimizations but preserves infinities and NaNs.
    Relaxed = 1,
    /// Allows aggressive, unsafe floating-point optimizations.
    Fast = 2,
}

unsafe impl Encode for MTLMathMode {
    const ENCODING: Encoding = i64::ENCODING;
}
unsafe impl RefEncode for MTLMathMode {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
