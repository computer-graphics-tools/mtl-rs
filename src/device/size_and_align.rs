use objc2::{Encode, Encoding, RefEncode};

/// A memory size and alignment, in bytes.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlsizeandalign?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MTLSizeAndAlign {
    /// The size, in bytes.
    pub size: usize,
    /// The alignment, in bytes.
    pub align: usize,
}

unsafe impl Encode for MTLSizeAndAlign {
    const ENCODING: Encoding = Encoding::Struct("?", &[usize::ENCODING, usize::ENCODING]);
}

unsafe impl RefEncode for MTLSizeAndAlign {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
