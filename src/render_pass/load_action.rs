use objc2::{Encode, Encoding, RefEncode};

/// The action performed on an attachment at the start of a render pass.
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlloadaction?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLLoadAction(pub usize);

impl MTLLoadAction {
    /// The existing contents are undefined and may be discarded.
    pub const DONT_CARE: Self = Self(0);
    /// The existing contents are preserved.
    pub const LOAD: Self = Self(1);
    /// Every pixel is written with the attachment's clear value.
    pub const CLEAR: Self = Self(2);
}

unsafe impl Encode for MTLLoadAction {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLLoadAction {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
