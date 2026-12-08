use objc2::{Encode, Encoding, RefEncode};

/// Options that control a blit operation.
///
/// Availability: macOS 10.11+, iOS 9.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlblitoption?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLBlitOption(pub usize);

bitflags::bitflags! {
    impl MTLBlitOption: usize {
        /// Copies only the depth component of a combined depth/stencil texture.
        const DEPTH_FROM_DEPTH_STENCIL = 1<<0;
        /// Copies only the stencil component of a combined depth/stencil texture.
        const STENCIL_FROM_DEPTH_STENCIL = 1<<1;
        /// Copies PVRTC data between a texture and a buffer in row-linear order.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 9.0+
        const ROW_LINEAR_PVRTC = 1<<2;
    }
}

unsafe impl Encode for MTLBlitOption {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLBlitOption {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
