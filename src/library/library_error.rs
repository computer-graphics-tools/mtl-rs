use objc2::{Encode, Encoding, RefEncode};
use objc2_foundation::NSErrorDomain;

/// Error codes Metal reports when creating a library.
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtllibraryerror?language=objc)
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLLibraryError {
    /// The operation is not supported.
    Unsupported = 1,
    /// An internal error occurred.
    Internal = 2,
    /// Compilation failed.
    CompileFailure = 3,
    /// Compilation succeeded with warnings.
    CompileWarning = 4,
    /// The requested function was not found.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    FunctionNotFound = 5,
    /// The library file was not found.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    FileNotFound = 6,
}

unsafe impl Encode for MTLLibraryError {
    const ENCODING: Encoding = u64::ENCODING;
}
unsafe impl RefEncode for MTLLibraryError {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

unsafe extern "C" {
    static MTLLibraryErrorDomain: &'static NSErrorDomain;
}

/// The error domain of errors Metal reports when creating a library (`MTLLibraryErrorDomain`).
///
/// Availability: macOS 10.11+, iOS 8.0+
#[inline]
pub fn library_error_domain() -> String {
    unsafe { MTLLibraryErrorDomain }.to_string()
}
