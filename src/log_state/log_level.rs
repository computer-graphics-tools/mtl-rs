use objc2::{Encode, Encoding, RefEncode};

/// The level of a log entry.
///
/// Availability: macOS 15.0+, iOS 18.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlloglevel?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLLogLevel(pub i64);

impl MTLLogLevel {
    /// An undefined log level.
    pub const UNDEFINED: Self = Self(0);
    /// The log level that captures diagnostic information.
    pub const DEBUG: Self = Self(1);
    /// The log level that captures additional information.
    pub const INFO: Self = Self(2);
    /// The log level that captures notifications.
    pub const NOTICE: Self = Self(3);
    /// The log level that captures errors.
    pub const ERROR: Self = Self(4);
    /// The log level that captures fault information.
    pub const FAULT: Self = Self(5);
}

unsafe impl Encode for MTLLogLevel {
    const ENCODING: Encoding = i64::ENCODING;
}

unsafe impl RefEncode for MTLLogLevel {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
