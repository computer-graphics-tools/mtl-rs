use objc2::{Encode, Encoding, RefEncode};

/// Whether a buffer is modified between the time it is bound and the time a compute or render pipeline
/// executes in a draw or dispatch.
///
/// Availability: macOS 10.13+, iOS 11.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlmutability?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLMutability(pub u64);

impl MTLMutability {
    /// Mutable for standard buffers, immutable for argument buffers.
    pub const DEFAULT: Self = Self(0);
    /// The buffer may be modified.
    pub const MUTABLE: Self = Self(1);
    /// The buffer is not modified.
    pub const IMMUTABLE: Self = Self(2);
}

unsafe impl Encode for MTLMutability {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLMutability {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
