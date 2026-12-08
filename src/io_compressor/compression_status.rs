use objc2::{Encode, Encoding, RefEncode};

/// The result of closing an [`MTLIOCompressionContext`](crate::MTLIOCompressionContext)
/// with [`flush_and_destroy`](crate::MTLIOCompressionContext::flush_and_destroy).
///
/// Availability: macOS 13.0+, iOS 16.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtliocompressionstatus?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLIOCompressionStatus(pub isize);
impl MTLIOCompressionStatus {
    /// Compression completed successfully.
    #[doc(alias = "MTLIOCompressionStatusComplete")]
    pub const COMPLETE: Self = Self(0);
    /// Compression encountered an error.
    #[doc(alias = "MTLIOCompressionStatusError")]
    pub const ERROR: Self = Self(1);
}

unsafe impl Encode for MTLIOCompressionStatus {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTLIOCompressionStatus {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
