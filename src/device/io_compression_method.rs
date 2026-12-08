use objc2::{Encode, Encoding, RefEncode};

/// A compression method for files that Metal I/O file handles read.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtliocompressionmethod?language=objc)
#[repr(i64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLIOCompressionMethod {
    /// zlib compression.
    Zlib = 0,
    /// LZFSE compression.
    Lzfse = 1,
    /// LZ4 compression.
    Lz4 = 2,
    /// LZMA compression.
    Lzma = 3,
    /// LZBitmap compression.
    LzBitmap = 4,
}

unsafe impl Encode for MTLIOCompressionMethod {
    const ENCODING: Encoding = i64::ENCODING;
}

unsafe impl RefEncode for MTLIOCompressionMethod {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
