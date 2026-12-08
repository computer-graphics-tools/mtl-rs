use objc2::{Encode, Encoding, RefEncode};

/// Options for [`MTLResource::set_purgeable_state`](crate::MTLResource::set_purgeable_state) and
/// [`MTLHeap::set_purgeable_state`](crate::MTLHeap::set_purgeable_state) (from `MTLPurgeableState`).
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlpurgeablestate?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLPurgeableState(pub usize);

impl MTLPurgeableState {
    /// The purgeability state is not changed.
    pub const KEEP_CURRENT: Self = Self(1);
    /// The contents of this resource may not be discarded.
    pub const NON_VOLATILE: Self = Self(2);
    /// The contents of this resource may be discarded.
    pub const VOLATILE: Self = Self(3);
    /// The contents of this resource are discarded.
    pub const EMPTY: Self = Self(4);
}

unsafe impl Encode for MTLPurgeableState {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLPurgeableState {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
