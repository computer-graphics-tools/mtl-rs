use objc2::{Encode, Encoding, RefEncode};

/// Actions for visibility results between render passes.
///
/// Set it through [`MTLRenderPassDescriptor::set_visibility_result_type`] for an
/// [`MTLRenderCommandEncoder`], or through
/// [`MTL4RenderPassDescriptor::set_visibility_result_type`](crate::MTL4RenderPassDescriptor::set_visibility_result_type)
/// for an [`MTL4RenderCommandEncoder`](crate::MTL4RenderCommandEncoder).
///
/// [`MTLRenderPassDescriptor::set_visibility_result_type`]: crate::MTLRenderPassDescriptor::set_visibility_result_type
/// [`MTLRenderCommandEncoder`]: crate::MTLRenderCommandEncoder
///
/// Availability: macOS 26.0+, iOS 26.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlvisibilityresulttype?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLVisibilityResultType(pub isize);

impl MTLVisibilityResultType {
    /// Resets visibility result data when you create a render command encoder.
    pub const RESET: Self = Self(0);
    /// Accumulates visibility result data across multiple render passes.
    pub const ACCUMULATE: Self = Self(1);
}

unsafe impl Encode for MTLVisibilityResultType {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTLVisibilityResultType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
