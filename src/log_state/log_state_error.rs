use objc2::{Encode, Encoding, RefEncode};
use objc2_foundation::NSErrorDomain;

use crate::util::weak_symbol;

/// Error codes raised when creating a log state.
///
/// Availability: macOS 15.0+, iOS 18.0+
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLLogStateError {
    /// The buffer size is invalid.
    InvalidSize = 1,
    /// The log state is invalid.
    Invalid = 2,
}

unsafe impl Encode for MTLLogStateError {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLLogStateError {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// Returns the error domain for [`MTLLogStateError`] codes, or `None` when the running OS predates it.
///
/// Availability: macOS 15.0+, iOS 18.0+
pub fn log_state_error_domain() -> Option<String> {
    unsafe { weak_symbol::<&&NSErrorDomain>(c"MTLLogStateErrorDomain") }.map(|domain| domain.to_string())
}
