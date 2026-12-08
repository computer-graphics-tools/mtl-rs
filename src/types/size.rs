use objc2::{Encode, Encoding, RefEncode};

/// A set of dimensions that declares the size of an object, such as an image, texture,
/// threadgroup, or grid.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlsize?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MTLSize {
    /// The width.
    pub width: usize,
    /// The height.
    pub height: usize,
    /// The depth.
    pub depth: usize,
}

unsafe impl Encode for MTLSize {
    const ENCODING: Encoding = Encoding::Struct("?", &[usize::ENCODING, usize::ENCODING, usize::ENCODING]);
}

unsafe impl RefEncode for MTLSize {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

impl MTLSize {
    /// Creates a size with the given dimensions.
    ///
    /// This is the Rust equivalent of Metal's `MTLSizeMake` inline helper.
    pub const fn new(
        width: usize,
        height: usize,
        depth: usize,
    ) -> Self {
        Self {
            width,
            height,
            depth,
        }
    }
}
