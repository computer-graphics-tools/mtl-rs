use objc2::{Encode, Encoding, RefEncode};

/// How the texture contents are compressed when written to by the GPU (from `MTLTextureCompressionType`).
///
/// See [`MTLTextureDescriptor::compression_type`](crate::MTLTextureDescriptor::compression_type).
///
/// Availability: macOS 12.5+, iOS 15.0+, tvOS 16.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltexturecompressiontype?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLTextureCompressionType(pub isize);

impl MTLTextureCompressionType {
    /// Lossless compression; no loss of precision occurs when the texture content is modified.
    pub const LOSSLESS: Self = Self(0);
    /// Lossy compression, which reduces both bandwidth usage and storage requirements at some loss of precision.
    pub const LOSSY: Self = Self(1);
}

unsafe impl Encode for MTLTextureCompressionType {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTLTextureCompressionType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
