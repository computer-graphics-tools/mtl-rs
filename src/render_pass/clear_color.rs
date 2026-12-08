use objc2::{Encode, Encoding, RefEncode};

/// An RGBA color that a color attachment is cleared to when its load action is [`MTLLoadAction::CLEAR`].
///
/// [`MTLLoadAction::CLEAR`]: crate::MTLLoadAction::CLEAR
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlclearcolor?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTLClearColor {
    /// The red component.
    pub red: f64,
    /// The green component.
    pub green: f64,
    /// The blue component.
    pub blue: f64,
    /// The alpha component.
    pub alpha: f64,
}

impl MTLClearColor {
    /// Creates a clear color with the given red, green, blue, and alpha components.
    ///
    /// This is the Rust equivalent of Metal's `MTLClearColorMake` inline helper.
    pub const fn new(
        red: f64,
        green: f64,
        blue: f64,
        alpha: f64,
    ) -> Self {
        Self {
            red,
            green,
            blue,
            alpha,
        }
    }
}

unsafe impl Encode for MTLClearColor {
    const ENCODING: Encoding = Encoding::Struct("?", &[f64::ENCODING, f64::ENCODING, f64::ENCODING, f64::ENCODING]);
}

unsafe impl RefEncode for MTLClearColor {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
