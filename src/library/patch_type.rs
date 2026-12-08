use objc2::{Encode, Encoding, RefEncode};

/// The kind of tessellation patch a post-tessellation vertex function processes.
///
/// Availability: macOS 10.12+, iOS 10.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlpatchtype?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLPatchType(pub usize);

impl MTLPatchType {
    /// Not a post-tessellation vertex function.
    pub const NONE: Self = Self(0);
    /// A triangle patch.
    pub const TRIANGLE: Self = Self(1);
    /// A quad patch.
    pub const QUAD: Self = Self(2);
}

unsafe impl Encode for MTLPatchType {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLPatchType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
