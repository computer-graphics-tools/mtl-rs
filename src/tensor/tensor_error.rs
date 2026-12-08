use objc2::{Encode, Encoding, RefEncode};
use objc2_foundation::NSErrorDomain;

use crate::util::weak_symbol;

/// The error domain for errors that pertain to creating a tensor (`MTLTensorDomain`).
///
/// Returns `None` when the running OS predates the symbol.
///
/// Availability: macOS 26.0+, iOS 26.0+
pub fn tensor_error_domain() -> Option<String> {
    unsafe { weak_symbol::<&&NSErrorDomain>(c"MTLTensorDomain") }.map(|domain| domain.to_string())
}

/// The error codes that Metal can raise when you create a tensor.
///
/// Errors with these codes belong to the [`tensor_error_domain`] domain.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltensorerror?language=objc)
///
/// Availability: macOS 26.0+, iOS 26.0+
#[repr(i64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLTensorError {
    /// No error occurred.
    None = 0,
    /// An internal Metal error occurred.
    InternalError = 1,
    /// The tensor descriptor is invalid.
    InvalidDescriptor = 2,
}

unsafe impl Encode for MTLTensorError {
    const ENCODING: Encoding = i64::ENCODING;
}

unsafe impl RefEncode for MTLTensorError {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
