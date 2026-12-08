use objc2::{Encode, Encoding, RefEncode};

/// The format of the tessellation factors in the tessellation factor buffer.
///
/// Availability: macOS 10.12+, iOS 10.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltessellationfactorformat?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLTessellationFactorFormat(pub usize);

impl MTLTessellationFactorFormat {
    /// 16-bit half-precision floating-point factors.
    pub const HALF: Self = Self(0);
}

unsafe impl Encode for MTLTessellationFactorFormat {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLTessellationFactorFormat {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
