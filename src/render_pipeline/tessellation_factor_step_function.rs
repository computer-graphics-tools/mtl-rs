use objc2::{Encode, Encoding, RefEncode};

/// How the tessellator steps through the tessellation factor buffer.
///
/// Availability: macOS 10.12+, iOS 10.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltessellationfactorstepfunction?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLTessellationFactorStepFunction(pub usize);

impl MTLTessellationFactorStepFunction {
    /// All patches in all instances use the same factors.
    pub const CONSTANT: Self = Self(0);
    /// Each patch uses its own factors; all instances share them.
    pub const PER_PATCH: Self = Self(1);
    /// Each instance uses its own factors; all patches in an instance share them.
    pub const PER_INSTANCE: Self = Self(2);
    /// Each patch in each instance uses its own factors.
    pub const PER_PATCH_AND_PER_INSTANCE: Self = Self(3);
}

unsafe impl Encode for MTLTessellationFactorStepFunction {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLTessellationFactorStepFunction {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
