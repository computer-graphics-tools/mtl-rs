use objc2::{Encode, Encoding, RefEncode};

/// Identifies a sample within a pixel.
///
/// The origin is the top-left corner, and both `x` and `y` range over `0.0..1.0`.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlsampleposition?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTLSamplePosition {
    /// The horizontal position.
    pub x: f32,
    /// The vertical position.
    pub y: f32,
}

impl MTLSamplePosition {
    /// Creates a sample position or two-dimensional coordinate.
    ///
    /// This is the Rust equivalent of Metal's `MTLSamplePositionMake` and
    /// `MTLCoordinate2DMake` inline helpers.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    pub const fn new(
        x: f32,
        y: f32,
    ) -> Self {
        Self {
            x,
            y,
        }
    }
}

unsafe impl Encode for MTLSamplePosition {
    const ENCODING: Encoding = Encoding::Struct("?", &[f32::ENCODING, f32::ENCODING]);
}

unsafe impl RefEncode for MTLSamplePosition {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
