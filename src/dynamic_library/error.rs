use objc2::{Encode, Encoding, RefEncode};
use objc2_foundation::NSErrorDomain;

use crate::util::weak_symbol;

/// Error codes Metal reports for dynamic library operations.
///
/// Availability: macOS 11.0+, iOS 14.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtldynamiclibraryerror?language=objc)
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLDynamicLibraryError {
    /// No error occurred.
    None = 0,
    /// The file is invalid.
    InvalidFile = 1,
    /// Compilation failed.
    CompilationFailure = 2,
    /// An install name could not be resolved.
    UnresolvedInstallName = 3,
    /// A dependency failed to load.
    DependencyLoadFailure = 4,
    /// The operation is not supported.
    Unsupported = 5,
}

unsafe impl Encode for MTLDynamicLibraryError {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLDynamicLibraryError {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// The error domain of dynamic library errors (`MTLDynamicLibraryDomain`), or `None` when the running OS
/// predates it.
///
/// Availability: macOS 11.0+, iOS 14.0+
pub fn dynamic_library_error_domain() -> Option<String> {
    unsafe { weak_symbol::<&&NSErrorDomain>(c"MTLDynamicLibraryDomain") }.map(|domain| domain.to_string())
}
