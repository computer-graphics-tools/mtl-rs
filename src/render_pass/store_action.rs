use objc2::{Encode, Encoding, RefEncode};

/// The action performed on an attachment at the end of a render pass.
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlstoreaction?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLStoreAction(pub usize);

impl MTLStoreAction {
    /// The rendered contents are not needed afterward and may be discarded.
    pub const DONT_CARE: Self = Self(0);
    /// The rendered contents are stored to the attachment's texture.
    pub const STORE: Self = Self(1);
    /// The multisample contents are resolved into the resolve texture.
    pub const MULTISAMPLE_RESOLVE: Self = Self(2);
    /// The multisample contents are stored and also resolved into the resolve texture.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    pub const STORE_AND_MULTISAMPLE_RESOLVE: Self = Self(3);
    /// The store action is deferred and must be set on the render command encoder before encoding ends.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    pub const UNKNOWN: Self = Self(4);
    /// The multisample depth contents are stored with custom sample positions.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    pub const CUSTOM_SAMPLE_DEPTH_STORE: Self = Self(5);
}

unsafe impl Encode for MTLStoreAction {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLStoreAction {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
