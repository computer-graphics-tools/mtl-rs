use core::ops::Range;

use objc2::encode::{Encode, Encoding, RefEncode};
use objc2_foundation::NSRange;

/// Groups together arguments for an operation to copy a sparse buffer mapping.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4copysparsebuffermappingoperation?language=objc)
///
/// Availability: macOS 26.0+, iOS 26.0+
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTL4CopySparseBufferMappingOperation {
    source_range: NSRange,
    /// The origin in the destination buffer, in tiles.
    pub destination_offset: usize,
}

impl MTL4CopySparseBufferMappingOperation {
    /// Creates a copy operation from `source_range` to `destination_offset`, both in tiles.
    pub fn new(
        source_range: Range<usize>,
        destination_offset: usize,
    ) -> Self {
        Self {
            source_range: NSRange::from(source_range),
            destination_offset,
        }
    }

    /// The range in the source buffer, in tiles.
    ///
    /// The tiles remain mapped in the source buffer.
    pub fn source_range(&self) -> Range<usize> {
        self.source_range.into()
    }
}

unsafe impl Encode for MTL4CopySparseBufferMappingOperation {
    const ENCODING: Encoding = Encoding::Struct("?", &[<NSRange>::ENCODING, <usize>::ENCODING]);
}

unsafe impl RefEncode for MTL4CopySparseBufferMappingOperation {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
