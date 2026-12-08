use objc2::encode::{Encode, Encoding, RefEncode};
use objc2_foundation::NSErrorDomain;

use crate::util::weak_symbol;

/// Error codes that committing command buffers to an [`MTL4CommandQueue`](crate::MTL4CommandQueue) can produce.
///
/// These codes belong to the domain that [`mtl4_command_queue_error_domain`] returns.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4commandqueueerror?language=objc)
///
/// Availability: macOS 26.0+, iOS 26.0+
// NS_ENUM
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTL4CommandQueueError(pub isize);
impl MTL4CommandQueueError {
    /// Indicates the absence of any problems.
    #[doc(alias = "MTL4CommandQueueErrorNone")]
    pub const NONE: Self = Self(0);
    /// Indicates the workload takes longer to execute than the system allows.
    #[doc(alias = "MTL4CommandQueueErrorTimeout")]
    pub const TIMEOUT: Self = Self(1);
    /// Indicates a process doesn’t have access to a GPU device.
    #[doc(alias = "MTL4CommandQueueErrorNotPermitted")]
    pub const NOT_PERMITTED: Self = Self(2);
    /// Indicates the GPU doesn’t have sufficient memory to execute a command buffer.
    #[doc(alias = "MTL4CommandQueueErrorOutOfMemory")]
    pub const OUT_OF_MEMORY: Self = Self(3);
    /// Indicates the physical removal of the GPU before the command buffer completed.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+; deprecated in macOS 27.0, iOS 27.0
    #[doc(alias = "MTL4CommandQueueErrorDeviceRemoved")]
    #[deprecated(note = "this error cannot occur on Apple silicon")]
    pub const DEVICE_REMOVED: Self = Self(4);
    /// Indicates that the system revokes GPU access because it’s responsible for too many timeouts or hangs.
    #[doc(alias = "MTL4CommandQueueErrorAccessRevoked")]
    pub const ACCESS_REVOKED: Self = Self(5);
    /// Indicates an internal problem in the Metal framework.
    #[doc(alias = "MTL4CommandQueueErrorInternal")]
    pub const INTERNAL: Self = Self(6);
}

unsafe impl Encode for MTL4CommandQueueError {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTL4CommandQueueError {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// Returns the error domain for Metal 4 command-queue failures, or `None` when the running OS predates it.
///
/// Availability: macOS 26.0+, iOS 26.0+
pub fn mtl4_command_queue_error_domain() -> Option<String> {
    unsafe { weak_symbol::<&&NSErrorDomain>(c"MTL4CommandQueueErrorDomain") }.map(|domain| domain.to_string())
}
