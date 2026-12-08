use objc2::{Encode, Encoding, RefEncode};

/// The Metal Shading Language version used to interpret library source.
///
/// A newtype rather than a Rust enum because Metal returns OS-defined values that
/// newer systems may extend.
///
/// Availability: macOS 10.11+, iOS 9.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtllanguageversion?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLLanguageVersion(pub u64);

impl MTLLanguageVersion {
    /// Metal Shading Language 1.0.
    ///
    /// Availability: iOS 9.0+; deprecated in iOS 16.0; unavailable on macOS, Mac Catalyst
    #[cfg(not(any(target_os = "macos", target_abi = "macabi")))]
    #[deprecated(note = "use a newer language standard")]
    pub const VERSION_1_0: Self = Self(1 << 16);
    /// Metal Shading Language 1.1.
    ///
    /// Availability: macOS 10.11+, iOS 9.0+
    pub const VERSION_1_1: Self = Self((1 << 16) + 1);
    /// Metal Shading Language 1.2.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    pub const VERSION_1_2: Self = Self((1 << 16) + 2);
    /// Metal Shading Language 2.0.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    pub const VERSION_2_0: Self = Self(2 << 16);
    /// Metal Shading Language 2.1.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    pub const VERSION_2_1: Self = Self((2 << 16) + 1);
    /// Metal Shading Language 2.2.
    ///
    /// Availability: macOS 10.15+, iOS 13.0+
    pub const VERSION_2_2: Self = Self((2 << 16) + 2);
    /// Metal Shading Language 2.3.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    pub const VERSION_2_3: Self = Self((2 << 16) + 3);
    /// Metal Shading Language 2.4.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    pub const VERSION_2_4: Self = Self((2 << 16) + 4);
    /// Metal Shading Language 3.0.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    pub const VERSION_3_0: Self = Self(3 << 16);
    /// Metal Shading Language 3.1.
    ///
    /// Availability: macOS 14.0+, iOS 17.0+
    pub const VERSION_3_1: Self = Self((3 << 16) + 1);
    /// Metal Shading Language 3.2.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    pub const VERSION_3_2: Self = Self((3 << 16) + 2);
    /// Metal Shading Language 4.0.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub const VERSION_4_0: Self = Self(4 << 16);
    /// Metal Shading Language 4.1.
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const VERSION_4_1: Self = Self((4 << 16) + 1);
}

unsafe impl Encode for MTLLanguageVersion {
    const ENCODING: Encoding = u64::ENCODING;
}
unsafe impl RefEncode for MTLLanguageVersion {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
