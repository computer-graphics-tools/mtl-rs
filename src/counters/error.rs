use objc2::{Encode, Encoding, RefEncode};
use objc2_foundation::NSErrorDomain;

use crate::util::weak_symbol;

/// Returns the error domain for [`MTLCounterSampleBufferError`] codes raised when creating a counter
/// sample buffer, or `None` when the running OS predates it.
///
/// Availability: macOS 10.15+, iOS 14.0+
pub fn counter_error_domain() -> Option<String> {
    unsafe { weak_symbol::<&&NSErrorDomain>(c"MTLCounterErrorDomain") }.map(|domain| domain.to_string())
}

/// Error codes raised when creating a counter sample buffer.
///
/// Availability: macOS 10.15+, iOS 14.0+
#[repr(i64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLCounterSampleBufferError {
    /// There wasn't enough memory available to allocate the counter sample buffer.
    OutOfMemory = 0,
    /// An invalid parameter was passed while creating the counter sample buffer.
    Invalid = 1,
    /// There was some other error in allocating the counter sample buffer.
    Internal = 2,
}

unsafe impl Encode for MTLCounterSampleBufferError {
    const ENCODING: Encoding = i64::ENCODING;
}

unsafe impl RefEncode for MTLCounterSampleBufferError {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// The value written to resolved counter data for a counter that was not sampled or failed to resolve.
pub const MTL_COUNTER_ERROR_VALUE: u64 = !0u64;

/// The sample index that indicates a sample should not be taken.
pub const MTL_COUNTER_DONT_SAMPLE: usize = usize::MAX;
