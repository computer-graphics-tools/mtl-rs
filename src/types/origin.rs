use objc2::{Encode, Encoding, RefEncode};

/// Identifies a pixel in an image, usually the upper-left corner of a region of a texture.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlorigin?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MTLOrigin {
    /// The x coordinate.
    pub x: usize,
    /// The y coordinate.
    pub y: usize,
    /// The z coordinate.
    pub z: usize,
}

impl MTLOrigin {
    /// Creates an origin with the given coordinates.
    ///
    /// This is the Rust equivalent of Metal's `MTLOriginMake` inline helper.
    pub const fn new(
        x: usize,
        y: usize,
        z: usize,
    ) -> Self {
        Self {
            x,
            y,
            z,
        }
    }
}

unsafe impl Encode for MTLOrigin {
    const ENCODING: Encoding = Encoding::Struct("?", &[usize::ENCODING, usize::ENCODING, usize::ENCODING]);
}

unsafe impl RefEncode for MTLOrigin {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
