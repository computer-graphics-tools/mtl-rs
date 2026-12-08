use objc2::{Encode, Encoding, RefEncode};

/// Physical size of sparse resource page in KBs (from `MTLSparsePageSize`).
///
/// Availability: macOS 13.0+, iOS 16.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlsparsepagesize?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLSparsePageSize(pub isize);

impl MTLSparsePageSize {
    /// 16 KB sparse page size.
    pub const SIZE_16: Self = Self(101);
    /// 64 KB sparse page size.
    pub const SIZE_64: Self = Self(102);
    /// 256 KB sparse page size.
    pub const SIZE_256: Self = Self(103);
}

unsafe impl Encode for MTLSparsePageSize {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTLSparsePageSize {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
