use objc2::{Encode, Encoding, RefEncode};

/// The current stage in the lifetime of a command buffer, as it proceeds to enqueued, committed,
/// scheduled, and completed.
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlcommandbufferstatus?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLCommandBufferStatus(pub u64);

impl MTLCommandBufferStatus {
    /// The command buffer has not been enqueued yet.
    pub const NOT_ENQUEUED: Self = Self(0);
    /// The command buffer is enqueued, but not committed.
    pub const ENQUEUED: Self = Self(1);
    /// Committed to its command queue, but not yet scheduled for execution.
    pub const COMMITTED: Self = Self(2);
    /// All dependencies have been resolved and the command buffer has been scheduled for execution.
    pub const SCHEDULED: Self = Self(3);
    /// The command buffer has finished executing successfully; completed handlers may now be called.
    pub const COMPLETED: Self = Self(4);
    /// Execution was aborted due to an error; check
    /// [`MTLCommandBufferExt::error`](crate::MTLCommandBufferExt::error) for more information.
    pub const ERROR: Self = Self(5);
}

unsafe impl Encode for MTLCommandBufferStatus {
    const ENCODING: Encoding = u64::ENCODING;
}
unsafe impl RefEncode for MTLCommandBufferStatus {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
