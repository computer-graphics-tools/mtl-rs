use objc2::{Encode, Encoding, RefEncode};

/// Options that modify a store action.
///
/// Metal deprecates this type because store action options have no effect on
/// Apple silicon.
///
/// Availability: macOS 10.13+, iOS 11.0+; deprecated in macOS 27.0, iOS 27.0
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlstoreactionoptions?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLStoreActionOptions(pub u64);

bitflags::bitflags! {
    impl MTLStoreActionOptions: u64 {
        /// No options.
        const None = 0;
        /// The store action uses the custom sample positions of the render pass.
        const CustomSamplePositions = 1<<0;
    }
}

unsafe impl Encode for MTLStoreActionOptions {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLStoreActionOptions {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
