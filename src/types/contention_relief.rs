use objc2::{Encode, Encoding, RefEncode};

/// The contention relief mode of a compute pipeline.
///
/// Availability: macOS 27.0+, iOS 27.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlcontentionrelief?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLContentionRelief(pub isize);

impl MTLContentionRelief {
    /// Automatic contention relief.
    pub const AUTOMATIC: Self = Self(0);
    /// No contention relief.
    pub const NONE: Self = Self(1);
}

unsafe impl Encode for MTLContentionRelief {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTLContentionRelief {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
