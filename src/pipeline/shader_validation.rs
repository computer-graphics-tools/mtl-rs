use objc2::{Encode, Encoding, RefEncode};

/// Whether Metal Shader Validation is enabled for a pipeline.
///
/// Availability: macOS 15.0+, iOS 18.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlshadervalidation?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLShaderValidation(pub i64);

impl MTLShaderValidation {
    /// Uses the default shader validation behavior.
    pub const DEFAULT: Self = Self(0);
    /// Enables shader validation for the pipeline.
    pub const ENABLED: Self = Self(1);
    /// Disables shader validation for the pipeline.
    pub const DISABLED: Self = Self(2);
}

unsafe impl Encode for MTLShaderValidation {
    const ENCODING: Encoding = i64::ENCODING;
}

unsafe impl RefEncode for MTLShaderValidation {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
