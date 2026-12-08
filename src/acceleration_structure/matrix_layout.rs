use objc2::{Encode, Encoding, RefEncode};

/// Matrix layout.
///
/// Availability: macOS 15.0+, iOS 18.0+, tvOS 18.1+, visionOS 2.1+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlmatrixlayout?language=objc)
#[repr(i64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLMatrixLayout {
    /// Column-major order.
    ColumnMajor = 0,
    /// Row-major order.
    RowMajor = 1,
}

unsafe impl Encode for MTLMatrixLayout {
    const ENCODING: Encoding = i64::ENCODING;
}

unsafe impl RefEncode for MTLMatrixLayout {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
