use objc2::{Encode, Encoding, RefEncode};
use objc2_foundation::NSErrorDomain;

use crate::util::weak_symbol;

/// Error codes returned when a capture cannot be started.
///
/// Availability: macOS 10.15+, iOS 13.0+
#[repr(i64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLCaptureError {
    /// Capturing is not supported, maybe the destination is not supported.
    NotSupported = 1,
    /// A capture is already in progress.
    AlreadyCapturing = 2,
    /// The [`MTLCaptureDescriptor`](crate::MTLCaptureDescriptor) contains invalid parameters.
    InvalidDescriptor = 3,
}

unsafe impl Encode for MTLCaptureError {
    const ENCODING: Encoding = i64::ENCODING;
}
unsafe impl RefEncode for MTLCaptureError {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// Returns the error domain for [`MTLCaptureError`] codes, or `None` when the running OS predates it.
///
/// Availability: macOS 10.15+, iOS 13.0+
pub fn capture_error_domain() -> Option<String> {
    unsafe { weak_symbol::<&&NSErrorDomain>(c"MTLCaptureErrorDomain") }.map(|domain| domain.to_string())
}
