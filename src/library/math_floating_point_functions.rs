use objc2::{Encode, Encoding, RefEncode};

/// The default math functions for single-precision floating-point.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlmathfloatingpointfunctions?language=objc)
#[repr(i64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLMathFloatingPointFunctions {
    /// Uses the corresponding functions in the `metal::fast` namespace.
    Fast = 0,
    /// Uses the corresponding functions in the `metal::precise` namespace.
    Precise = 1,
}

unsafe impl Encode for MTLMathFloatingPointFunctions {
    const ENCODING: Encoding = i64::ENCODING;
}
unsafe impl RefEncode for MTLMathFloatingPointFunctions {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
