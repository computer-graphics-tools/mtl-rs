use objc2::{Encode, Encoding, RefEncode};

/// Describes how a command encoder executes dispatched work.
///
/// Availability: macOS 10.14+, iOS 12.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtldispatchtype?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLDispatchType(pub u64);

impl MTLDispatchType {
    /// Command encoder dispatches are executed in dispatched order.
    pub const SERIAL: Self = Self(0);
    /// Command encoder dispatches are executed in parallel with each other.
    pub const CONCURRENT: Self = Self(1);
}

unsafe impl Encode for MTLDispatchType {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLDispatchType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
