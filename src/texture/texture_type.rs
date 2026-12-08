use objc2::{Encode, Encoding, RefEncode};

/// Describes the dimensionality of each image, and if multiple images are arranged into an array or cube
/// (from `MTLTextureType`).
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltexturetype?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLTextureType(pub usize);

impl MTLTextureType {
    /// A one-dimensional texture image.
    pub const TYPE_1D: Self = Self(0);
    /// An array of one-dimensional texture images.
    pub const TYPE_1D_ARRAY: Self = Self(1);
    /// A two-dimensional texture image.
    pub const TYPE_2D: Self = Self(2);
    /// An array of two-dimensional texture images.
    pub const TYPE_2D_ARRAY: Self = Self(3);
    /// A two-dimensional texture image that uses more than one sample for each pixel.
    pub const TYPE_2D_MULTISAMPLE: Self = Self(4);
    /// A cube texture with six two-dimensional images.
    pub const TYPE_CUBE: Self = Self(5);
    /// An array of cube textures, each with six two-dimensional images.
    ///
    /// Availability: macOS 10.11+, iOS 11.0+
    pub const TYPE_CUBE_ARRAY: Self = Self(6);
    /// A three-dimensional texture image.
    pub const TYPE_3D: Self = Self(7);
    /// An array of two-dimensional texture images that use more than one sample for each pixel.
    ///
    /// Availability: macOS 10.14+, iOS 14.0+, tvOS 16.0+
    pub const TYPE_2D_MULTISAMPLE_ARRAY: Self = Self(8);
    /// A texture buffer.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    pub const TEXTURE_BUFFER: Self = Self(9);
}

unsafe impl Encode for MTLTextureType {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLTextureType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
