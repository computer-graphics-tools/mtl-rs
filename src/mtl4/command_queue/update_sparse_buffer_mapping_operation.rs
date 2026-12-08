use core::ops::Range;

use objc2::encode::{Encode, Encoding, RefEncode};
use objc2_foundation::NSRange;

use crate::*;

/// Groups together arguments for an operation to update a sparse buffer mapping.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4updatesparsebuffermappingoperation?language=objc)
///
/// Availability: macOS 26.0+, iOS 26.0+
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTL4UpdateSparseBufferMappingOperation {
    /// The mode of the mapping operation to perform.
    ///
    /// With [`MTLSparseTextureMappingMode::Map`], Metal walks the tiles in the range in buffer offset
    /// order, assigning the next tile from the heap in increasing order, starting at
    /// [`heap_offset`](Self::heap_offset).
    ///
    /// With [`MTLSparseTextureMappingMode::Unmap`], Metal unmaps the tiles in the range and ignores
    /// [`heap_offset`](Self::heap_offset).
    pub mode: MTLSparseTextureMappingMode,
    buffer_range: NSRange,
    /// The starting offset in the heap, in tiles.
    pub heap_offset: usize,
}

impl MTL4UpdateSparseBufferMappingOperation {
    /// Creates an update operation for `buffer_range` and `heap_offset`, both in tiles.
    pub fn new(
        mode: MTLSparseTextureMappingMode,
        buffer_range: Range<usize>,
        heap_offset: usize,
    ) -> Self {
        Self {
            mode,
            buffer_range: NSRange::from(buffer_range),
            heap_offset,
        }
    }

    /// The range in the buffer, in tiles.
    pub fn buffer_range(&self) -> Range<usize> {
        self.buffer_range.into()
    }
}

unsafe impl Encode for MTL4UpdateSparseBufferMappingOperation {
    const ENCODING: Encoding =
        Encoding::Struct("?", &[<MTLSparseTextureMappingMode>::ENCODING, <NSRange>::ENCODING, <usize>::ENCODING]);
}

unsafe impl RefEncode for MTL4UpdateSparseBufferMappingOperation {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
