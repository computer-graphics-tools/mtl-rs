use objc2::{Encode, Encoding, RefEncode};
use objc2_foundation::NSErrorDomain;

use crate::util::weak_symbol;

/// Error codes reported by Metal I/O file handle creation functions, in the
/// domain returned by [`io_error_domain`].
///
/// Availability: macOS 13.0+, iOS 16.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlioerror?language=objc)
#[repr(i64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLIOError {
    /// The URL is invalid.
    UrlInvalid = 1,
    /// An internal error occurred.
    Internal = 2,
}

unsafe impl Encode for MTLIOError {
    const ENCODING: Encoding = i64::ENCODING;
}

unsafe impl RefEncode for MTLIOError {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// Returns the error domain for I/O errors emitted by Metal, or `None` when the running OS predates it.
///
/// Availability: macOS 13.0+, iOS 16.0+
pub fn io_error_domain() -> Option<String> {
    unsafe { weak_symbol::<&&NSErrorDomain>(c"MTLIOErrorDomain") }.map(|domain| domain.to_string())
}
