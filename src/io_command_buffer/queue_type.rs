use objc2::{Encode, Encoding, RefEncode};

/// The type of an [`MTLIOCommandQueue`](crate::MTLIOCommandQueue), set at creation time through
/// [`MTLIOCommandQueueDescriptor::set_queue_type`](crate::MTLIOCommandQueueDescriptor::set_queue_type).
///
/// Availability: macOS 13.0+, iOS 16.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtliocommandqueuetype?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLIOCommandQueueType(pub isize);
impl MTLIOCommandQueueType {
    /// Command buffers may execute concurrently.
    #[doc(alias = "MTLIOCommandQueueTypeConcurrent")]
    pub const CONCURRENT: Self = Self(0);
    /// Command buffers execute in order, with implicit barriers between them.
    #[doc(alias = "MTLIOCommandQueueTypeSerial")]
    pub const SERIAL: Self = Self(1);
}

unsafe impl Encode for MTLIOCommandQueueType {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTLIOCommandQueueType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
