use objc2::{Encode, Encoding, RefEncode};

/// The kinds of counter sampling points a device supports.
///
/// Availability: macOS 11.0+, iOS 14.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlcountersamplingpoint?language=objc)
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLCounterSamplingPoint {
    /// Counter sampling at render, compute, and blit command encoder stage boundaries.
    AtStageBoundary = 0,
    /// Counter sampling at draw boundaries, using the render encoder's counter sampling method.
    AtDrawBoundary = 1,
    /// Counter sampling at compute dispatch boundaries, using the compute encoder's counter
    /// sampling method.
    AtDispatchBoundary = 2,
    /// Counter sampling at tile shader dispatch boundaries.
    AtTileDispatchBoundary = 3,
    /// Counter sampling at blit boundaries, using the blit encoder's counter sampling method.
    AtBlitBoundary = 4,
}

unsafe impl Encode for MTLCounterSamplingPoint {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLCounterSamplingPoint {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
