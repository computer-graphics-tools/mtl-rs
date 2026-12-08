use objc2::{Encode, Encoding, RefEncode};
use objc2_foundation::NSErrorDomain;

use crate::util::weak_symbol;

/// Error codes Metal reports for binary archive operations.
///
/// Availability: macOS 11.0+, iOS 14.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlbinaryarchiveerror?language=objc)
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLBinaryArchiveError {
    /// No error occurred.
    None = 0,
    /// The file is invalid.
    InvalidFile = 1,
    /// The archive contains an unexpected element.
    UnexpectedElement = 2,
    /// Compiling a pipeline state or function failed.
    CompilationFailure = 3,
    /// An internal error occurred.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    InternalError = 4,
}

unsafe impl Encode for MTLBinaryArchiveError {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLBinaryArchiveError {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// The error domain of binary archive errors (`MTLBinaryArchiveDomain`), or `None` when the running OS
/// predates it.
///
/// Availability: macOS 11.0+, iOS 14.0+
pub fn binary_archive_error_domain() -> Option<String> {
    unsafe { weak_symbol::<&&NSErrorDomain>(c"MTLBinaryArchiveDomain") }.map(|domain| domain.to_string())
}
