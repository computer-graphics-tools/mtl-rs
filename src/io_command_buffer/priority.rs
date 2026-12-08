use objc2::{Encode, Encoding, RefEncode};

/// The priority of an [`MTLIOCommandQueue`](crate::MTLIOCommandQueue), set at creation time through
/// [`MTLIOCommandQueueDescriptor::set_priority`](crate::MTLIOCommandQueueDescriptor::set_priority).
///
/// Availability: macOS 13.0+, iOS 16.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtliopriority?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLIOPriority(pub isize);
impl MTLIOPriority {
    /// High priority.
    #[doc(alias = "MTLIOPriorityHigh")]
    pub const HIGH: Self = Self(0);
    /// Normal priority.
    #[doc(alias = "MTLIOPriorityNormal")]
    pub const NORMAL: Self = Self(1);
    /// Low priority.
    #[doc(alias = "MTLIOPriorityLow")]
    pub const LOW: Self = Self(2);
}

unsafe impl Encode for MTLIOPriority {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTLIOPriority {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
