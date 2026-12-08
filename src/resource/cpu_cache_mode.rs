use objc2::{Encode, Encoding, RefEncode};

/// Describes what CPU cache mode is used for the CPU's mapping of a texture resource (from `MTLCPUCacheMode`).
///
/// Applications should only investigate changing the cache mode if writing to normally cached buffers is known to
/// cause performance issues due to cache pollution, as write-combined memory can have surprising performance
/// pitfalls. Another approach is to use non-temporal stores to normally cached memory (STNP on ARMv8,
/// `_mm_stream_*` on x86_64).
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlcpucachemode?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLCPUCacheMode(pub usize);

impl MTLCPUCacheMode {
    /// The default cache mode for the system.
    pub const DEFAULT_CACHE: Self = Self(0);
    /// Write-combined memory is optimized for resources that the CPU will write into, but never read.
    /// On some implementations, writes may bypass caches avoiding cache pollution, and reads perform very poorly.
    pub const WRITE_COMBINED: Self = Self(1);
}

unsafe impl Encode for MTLCPUCacheMode {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLCPUCacheMode {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
