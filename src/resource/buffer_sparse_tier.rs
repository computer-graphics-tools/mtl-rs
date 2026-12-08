use objc2::{Encode, Encoding, RefEncode};

/// Enumerates the different support levels for sparse buffers (from `MTLBufferSparseTier`).
///
/// Availability: macOS 26.0+, iOS 26.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlbuffersparsetier?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLBufferSparseTier(pub isize);

impl MTLBufferSparseTier {
    /// Indicates that the buffer is not sparse.
    pub const NONE: Self = Self(0);
    /// Indicates support for sparse buffers tier 1.
    ///
    /// Tier 1 sparse buffers allow the following:
    /// - Partial memory backing at sparse page granularity.
    /// - Defined behavior for accessing an unbacked buffer range.
    ///
    /// An unbacked buffer range indicates a range within the buffer that doesn't
    /// have memory backing at a given point in time. Accessing an unbacked buffer
    /// range of a sparse buffer produces the following results:
    /// - Reading return zero.
    /// - Writing produces no result.
    pub const TIER1: Self = Self(1);
}

unsafe impl Encode for MTLBufferSparseTier {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTLBufferSparseTier {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
