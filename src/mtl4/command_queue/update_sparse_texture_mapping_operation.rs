use objc2::encode::{Encode, Encoding, RefEncode};

use crate::*;

/// Groups together arguments for an operation to update a sparse texture mapping.
///
/// When performing a sparse mapping update, you are responsible for issuing a barrier against
/// [`MTLStages::ResourceState`].
///
/// You can determine the sparse texture tier with [`MTLTexture::sparse_texture_tier`].
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4updatesparsetexturemappingoperation?language=objc)
///
/// Availability: macOS 26.0+, iOS 26.0+
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTL4UpdateSparseTextureMappingOperation {
    /// The mode of the mapping operation to perform.
    ///
    /// With [`MTLSparseTextureMappingMode::Map`], Metal walks the tiles in the region in X, Y, then Z
    /// order, assigning the next tile from the heap in increasing order, starting at
    /// [`heap_offset`](Self::heap_offset).
    ///
    /// With [`MTLSparseTextureMappingMode::Unmap`], Metal unmaps the tiles in the region and ignores
    /// [`heap_offset`](Self::heap_offset).
    pub mode: MTLSparseTextureMappingMode,
    /// The region in the texture to update, in tiles.
    ///
    /// When [`texture_level`](Self::texture_level) equals the texture's
    /// [`first_mipmap_in_tail`](MTLTexture::first_mipmap_in_tail), set `origin.y` to `0` and
    /// `size.height` to `1`.
    pub texture_region: MTLRegion,
    /// The index of the mipmap level in the texture to update.
    ///
    /// Provide a value between `0` and the texture's
    /// [`first_mipmap_in_tail`](MTLTexture::first_mipmap_in_tail).
    pub texture_level: usize,
    /// The index of the array slice in the texture to update.
    ///
    /// Provide `0` if the texture type is not an array.
    pub texture_slice: usize,
    /// The starting offset in the heap, in tiles.
    pub heap_offset: usize,
}

unsafe impl Encode for MTL4UpdateSparseTextureMappingOperation {
    const ENCODING: Encoding = Encoding::Struct(
        "?",
        &[
            <MTLSparseTextureMappingMode>::ENCODING,
            <MTLRegion>::ENCODING,
            <usize>::ENCODING,
            <usize>::ENCODING,
            <usize>::ENCODING,
        ],
    );
}

unsafe impl RefEncode for MTL4UpdateSparseTextureMappingOperation {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
