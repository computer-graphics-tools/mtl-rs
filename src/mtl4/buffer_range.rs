use objc2::encode::{Encode, Encoding, RefEncode};

use crate::*;

/// A range of a Metal buffer, whose address includes the offset into the buffer.
///
/// The length is generally optional: [`WHOLE_BUFFER_LENGTH`](Self::WHOLE_BUFFER_LENGTH) represents the range
/// from the given address to the end of the buffer. However, providing the length can enable more
/// accurate API validation, especially when sub-allocating ranges of a buffer.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4bufferrange?language=objc)
///
/// Availability: macOS 26.0+, iOS 26.0+
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTL4BufferRange {
    /// Buffer address returned by [`MTLBuffer::gpu_address`] plus any offset into the buffer.
    pub buffer_address: MTLGPUAddress,
    /// Length of the region which begins at the given address.
    ///
    /// If the length is not known, [`WHOLE_BUFFER_LENGTH`](Self::WHOLE_BUFFER_LENGTH) represents the range
    /// from the given address to the end of the buffer.
    pub length: u64,
}

unsafe impl Encode for MTL4BufferRange {
    const ENCODING: Encoding = Encoding::Struct("MTL4BufferRange", &[<MTLGPUAddress>::ENCODING, <u64>::ENCODING]);
}

unsafe impl RefEncode for MTL4BufferRange {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

impl MTL4BufferRange {
    /// Special length value meaning the range extends from `buffer_address` to the end of the buffer.
    pub const WHOLE_BUFFER_LENGTH: u64 = u64::MAX;

    /// Creates a buffer range from a buffer's GPU address and length.
    ///
    /// Use [`whole_buffer`](Self::whole_buffer) for a range that spans to the end of the buffer.
    #[doc(alias = "MTL4BufferRangeMake")]
    #[inline]
    pub fn new(
        buffer_address: MTLGPUAddress,
        length: u64,
    ) -> Self {
        Self {
            buffer_address,
            length,
        }
    }

    /// Creates a range that spans from `buffer_address` to the end of the buffer.
    #[inline]
    pub fn whole_buffer(buffer_address: MTLGPUAddress) -> Self {
        Self {
            buffer_address,
            length: Self::WHOLE_BUFFER_LENGTH,
        }
    }

    /// Returns `true` if this range spans to the end of the buffer.
    #[inline]
    pub fn is_whole_buffer(&self) -> bool {
        self.length == Self::WHOLE_BUFFER_LENGTH
    }
}
