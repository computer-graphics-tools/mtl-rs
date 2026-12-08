use objc2::{Encode, Encoding, RefEncode};

/// The kind of a function log entry.
///
/// Availability: macOS 11.0+, iOS 14.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlfunctionlogtype?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLFunctionLogType(pub usize);

impl MTLFunctionLogType {
    /// A validation log.
    pub const VALIDATION: Self = Self(0);
}

unsafe impl Encode for MTLFunctionLogType {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLFunctionLogType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
