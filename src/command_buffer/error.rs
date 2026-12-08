use objc2::{Encode, Encoding, RefEncode};
use objc2_foundation::{NSErrorDomain, NSErrorUserInfoKey};

use crate::util::weak_symbol;

unsafe extern "C" {
    static MTLCommandBufferErrorDomain: &'static NSErrorDomain;
}

/// Returns the error domain for errors produced by [`MTLCommandBuffer`](crate::MTLCommandBuffer).
///
/// Compare it with [`MetalError::domain`](crate::MetalError::domain).
///
/// Availability: macOS 10.11+, iOS 8.0+
#[inline]
pub fn command_buffer_error_domain() -> String {
    unsafe { MTLCommandBufferErrorDomain }.to_string()
}

/// Returns the user-info key of command-buffer errors whose value lists
/// [`MTLCommandBufferEncoderInfo`](crate::MTLCommandBufferEncoderInfo) objects in recorded order, or
/// `None` when the running OS predates it.
///
/// The entry exists only if the command buffer was created with
/// [`MTLCommandBufferErrorOption::EncoderExecutionStatus`]; read it with
/// [`MTLCommandBufferExt::encoder_infos`](crate::MTLCommandBufferExt::encoder_infos).
///
/// Availability: macOS 11.0+, iOS 14.0+
pub fn command_buffer_encoder_info_error_key() -> Option<String> {
    unsafe { weak_symbol::<&&NSErrorUserInfoKey>(c"MTLCommandBufferEncoderInfoErrorKey") }.map(|key| key.to_string())
}

/// Error codes that can be found in a command buffer's
/// [`error`](crate::MTLCommandBufferExt::error).
///
/// Availability: macOS 10.11+, iOS 8.0+
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLCommandBufferError {
    /// No error.
    None = 0,
    /// An internal error that doesn't fit into the other categories; the actual low-level error code is
    /// encoded in the local description.
    Internal = 1,
    /// Execution of this command buffer took too long and was interrupted and aborted.
    Timeout = 2,
    /// Execution generated an unserviceable GPU page fault, caused for example by a buffer read/write
    /// attribute mismatch or an out-of-bounds access.
    PageFault = 3,
    /// Access to this device has been revoked because this client has been responsible for too many
    /// timeouts or hangs.
    AccessRevoked = 4,
    /// This process does not have access to use this device.
    NotPermitted = 7,
    /// Insufficient memory was available to execute this command buffer.
    OutOfMemory = 8,
    /// The command buffer referenced an invalid resource, most commonly because the caller deleted a
    /// resource before executing a command buffer that refers to it.
    InvalidResource = 9,
    /// One or more internal resource limits prevent using memoryless render pass attachments; see the
    /// error description for details.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 10.0+
    Memoryless = 10,
    /// The device was physically removed before the command could finish execution.
    ///
    /// Availability: macOS 10.13+; deprecated in macOS 27.0; unavailable on iOS
    #[cfg(target_os = "macos")]
    #[deprecated(note = "this error cannot occur on Apple Silicon")]
    DeviceRemoved = 11,
    /// Execution was stopped due to a stack overflow exception; check the maximum call stack
    /// depth of [`MTLComputePipelineDescriptor`](crate::MTLComputePipelineDescriptor).
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    StackOverflow = 12,
}

impl MTLCommandBufferError {
    /// Deprecated name for [`Self::AccessRevoked`].
    ///
    /// Availability: macOS 10.11+, iOS 8.0+; deprecated in macOS 13.0, iOS 16.0
    #[expect(non_upper_case_globals, reason = "matches Apple's deprecated MTLCommandBufferErrorBlacklisted name")]
    #[deprecated(note = "use AccessRevoked")]
    pub const Blacklisted: Self = Self::AccessRevoked;
}

unsafe impl Encode for MTLCommandBufferError {
    const ENCODING: Encoding = u64::ENCODING;
}
unsafe impl RefEncode for MTLCommandBufferError {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

bitflags::bitflags! {
    /// Options for controlling the error reporting of Metal command buffers.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
    pub struct MTLCommandBufferErrorOption: u64 {
        /// No special error reporting.
        const None = 0;
        /// Provides the execution status of the individual encoders within the command buffer.
        ///
        /// If the command buffer fails, its error carries the encoder status, see
        /// [`MTLCommandBufferExt::encoder_infos`](crate::MTLCommandBufferExt::encoder_infos). Enabling
        /// this option may increase CPU, GPU, and/or memory overhead on some platforms; testing for
        /// impact is suggested.
        const EncoderExecutionStatus = 1 << 0;
    }
}
unsafe impl Encode for MTLCommandBufferErrorOption {
    const ENCODING: Encoding = u64::ENCODING;
}
unsafe impl RefEncode for MTLCommandBufferErrorOption {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
