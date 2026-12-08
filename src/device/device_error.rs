use objc2::{Encode, Encoding, RefEncode};
use objc2_foundation::NSErrorDomain;

use crate::util::weak_symbol;

/// The kinds of errors that [`MTLDevice`](crate::MTLDevice) methods can produce.
///
/// Availability: macOS 26.4+, iOS 26.4+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtldeviceerror?language=objc)
#[repr(isize)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLDeviceError {
    /// Indicates the absence of any problems.
    None = 0,
    /// Indicates the current device does not support the requested feature.
    NotSupported = 1,
}

unsafe impl Encode for MTLDeviceError {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTLDeviceError {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// The error domain of errors that Metal device methods produce, or `None` when the running OS
/// predates it.
///
/// Availability: macOS 26.4+, iOS 26.4+
pub fn device_error_domain() -> Option<String> {
    unsafe { weak_symbol::<&&NSErrorDomain>(c"MTLDeviceErrorDomain") }.map(|domain| domain.to_string())
}
