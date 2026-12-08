use objc2::{Encode, Encoding, RefEncode};

/// The completion status of an [`MTLIOCommandBuffer`](crate::MTLIOCommandBuffer).
///
/// Availability: macOS 13.0+, iOS 16.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtliostatus?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLIOStatus(pub isize);
impl MTLIOStatus {
    /// The command buffer has not completed yet.
    #[doc(alias = "MTLIOStatusPending")]
    pub const PENDING: Self = Self(0);
    /// The command buffer was cancelled.
    #[doc(alias = "MTLIOStatusCancelled")]
    pub const CANCELLED: Self = Self(1);
    /// The command buffer failed; see [`MTLIOCommandBufferExt::error`](crate::MTLIOCommandBufferExt::error).
    #[doc(alias = "MTLIOStatusError")]
    pub const ERROR: Self = Self(2);
    /// The command buffer completed successfully.
    #[doc(alias = "MTLIOStatusComplete")]
    pub const COMPLETE: Self = Self(3);
}

unsafe impl Encode for MTLIOStatus {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTLIOStatus {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
