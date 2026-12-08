use objc2::{Encode, Encoding, RefEncode};

/// The default visibility of symbols in a compiled library.
///
/// Availability: macOS 13.3+, iOS 16.4+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlcompilesymbolvisibility?language=objc)
#[repr(i64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLCompileSymbolVisibility {
    /// Symbols keep their default visibility.
    Default = 0,
    /// Symbols are hidden by default.
    Hidden = 1,
}

unsafe impl Encode for MTLCompileSymbolVisibility {
    const ENCODING: Encoding = i64::ENCODING;
}
unsafe impl RefEncode for MTLCompileSymbolVisibility {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
