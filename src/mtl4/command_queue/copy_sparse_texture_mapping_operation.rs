use objc2::encode::{Encode, Encoding, RefEncode};

use crate::*;

/// Groups together arguments for an operation to copy a sparse texture mapping.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4copysparsetexturemappingoperation?language=objc)
///
/// Availability: macOS 26.0+, iOS 26.0+
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTL4CopySparseTextureMappingOperation {
    /// The region in the source texture, in tiles.
    ///
    /// The tiles remain mapped in the source texture.
    ///
    /// When [`source_level`](Self::source_level) equals the source texture's
    /// [`first_mipmap_in_tail`](MTLTexture::first_mipmap_in_tail), set `origin.y` to `0` and
    /// `size.height` to `1`.
    pub source_region: MTLRegion,
    /// The index of the mipmap level in the source texture.
    ///
    /// Provide a value between `0` and the source texture's
    /// [`first_mipmap_in_tail`](MTLTexture::first_mipmap_in_tail). When it equals that value, set
    /// [`destination_level`](Self::destination_level) to the destination texture's
    /// [`first_mipmap_in_tail`](MTLTexture::first_mipmap_in_tail).
    pub source_level: usize,
    /// The index of the array slice in the source texture.
    ///
    /// Provide `0` if the texture type is not an array.
    pub source_slice: usize,
    /// The origin in the destination texture to copy into, in tiles.
    ///
    /// The X, Y and Z coordinates of the tiles relative to the origin match the same coordinates in the
    /// source region. When [`destination_level`](Self::destination_level) equals the destination
    /// texture's [`first_mipmap_in_tail`](MTLTexture::first_mipmap_in_tail), set `y` to `0`.
    pub destination_origin: MTLOrigin,
    /// The index of the mipmap level in the destination texture.
    ///
    /// Provide a value between `0` and the destination texture's
    /// [`first_mipmap_in_tail`](MTLTexture::first_mipmap_in_tail). When
    /// [`source_level`](Self::source_level) equals the source texture's `first_mipmap_in_tail`, set this
    /// to the destination texture's `first_mipmap_in_tail`.
    pub destination_level: usize,
    /// The index of the array slice in the destination texture to copy into.
    ///
    /// Provide `0` if the texture type is not an array.
    pub destination_slice: usize,
}

unsafe impl Encode for MTL4CopySparseTextureMappingOperation {
    const ENCODING: Encoding = Encoding::Struct(
        "?",
        &[
            <MTLRegion>::ENCODING,
            <usize>::ENCODING,
            <usize>::ENCODING,
            <MTLOrigin>::ENCODING,
            <usize>::ENCODING,
            <usize>::ENCODING,
        ],
    );
}

unsafe impl RefEncode for MTL4CopySparseTextureMappingOperation {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
