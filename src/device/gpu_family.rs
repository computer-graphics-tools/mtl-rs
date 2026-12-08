use objc2::{Encode, Encoding, RefEncode};

/// A Metal GPU family.
///
/// Query support with [`MTLDevice::supports_family`](crate::MTLDevice::supports_family).
///
/// Availability: macOS 10.15+, iOS 13.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlgpufamily?language=objc)
#[repr(isize)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLGPUFamily {
    /// The Apple 1 GPU family.
    Apple1 = 1001,
    /// The Apple 2 GPU family.
    Apple2 = 1002,
    /// The Apple 3 GPU family.
    Apple3 = 1003,
    /// The Apple 4 GPU family.
    Apple4 = 1004,
    /// The Apple 5 GPU family.
    Apple5 = 1005,
    /// The Apple 6 GPU family.
    Apple6 = 1006,
    /// The Apple 7 GPU family.
    Apple7 = 1007,
    /// The Apple 8 GPU family.
    Apple8 = 1008,
    /// The Apple 9 GPU family.
    Apple9 = 1009,
    /// The Apple 10 GPU family.
    Apple10 = 1010,
    /// The Apple 11 GPU family.
    Apple11 = 1011,

    /// The Mac 1 GPU family.
    ///
    /// Availability: macOS 10.15+, iOS 13.0+; deprecated in macOS 13.0, iOS 16.0
    #[deprecated(note = "use Apple7")]
    Mac1 = 2001,
    /// The Mac 2 GPU family.
    ///
    /// Availability: macOS 10.15+, iOS 13.0+; deprecated in macOS 27.0, iOS 27.0
    #[deprecated(note = "use Apple7")]
    Mac2 = 2002,

    /// The Common 1 GPU family.
    ///
    /// Availability: macOS 10.15+, iOS 13.0+; deprecated in macOS 27.0, iOS 27.0
    #[deprecated(note = "use Apple1")]
    Common1 = 3001,
    /// The Common 2 GPU family.
    ///
    /// Availability: macOS 10.15+, iOS 13.0+; deprecated in macOS 27.0, iOS 27.0
    #[deprecated(note = "use Apple3")]
    Common2 = 3002,
    /// The Common 3 GPU family.
    ///
    /// Availability: macOS 10.15+, iOS 13.0+; deprecated in macOS 27.0, iOS 27.0
    #[deprecated(note = "use Apple5")]
    Common3 = 3003,

    /// The Mac Catalyst 1 GPU family.
    ///
    /// Availability: macOS 10.15+, iOS 13.0+; deprecated in macOS 13.0, iOS 16.0
    #[deprecated(note = "use Apple7")]
    MacCatalyst1 = 4001,
    /// The Mac Catalyst 2 GPU family.
    ///
    /// Availability: macOS 10.15+, iOS 13.0+; deprecated in macOS 13.0, iOS 16.0
    #[deprecated(note = "use Apple7")]
    MacCatalyst2 = 4002,

    /// The Metal 3 GPU family.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    Metal3 = 5001,
    /// The Metal 4 GPU family.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    Metal4 = 5002,
}

unsafe impl Encode for MTLGPUFamily {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTLGPUFamily {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
