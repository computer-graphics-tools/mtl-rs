use objc2::{Encode, Encoding, RefEncode};

/// The kind of library a compilation produces.
///
/// Availability: macOS 11.0+, iOS 14.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtllibrarytype?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLLibraryType(pub i64);

impl MTLLibraryType {
    /// A library of `kernel`, `vertex` and `fragment` qualified functions.
    pub const EXECUTABLE: Self = Self(0);
    /// A library used to create an [`MTLDynamicLibrary`](crate::MTLDynamicLibrary).
    pub const DYNAMIC: Self = Self(1);
}

unsafe impl Encode for MTLLibraryType {
    const ENCODING: Encoding = i64::ENCODING;
}

unsafe impl RefEncode for MTLLibraryType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
