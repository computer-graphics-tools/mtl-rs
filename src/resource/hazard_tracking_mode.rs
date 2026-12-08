use objc2::{Encode, Encoding, RefEncode};

/// Describes how hazard tracking is performed (from `MTLHazardTrackingMode`).
///
/// Availability: macOS 10.15+, iOS 13.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlhazardtrackingmode?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLHazardTrackingMode(pub usize);

impl MTLHazardTrackingMode {
    /// The default hazard tracking mode for the context. Refer to the usage of the field for semantics.
    pub const DEFAULT: Self = Self(0);
    /// Do not perform hazard tracking.
    pub const UNTRACKED: Self = Self(1);
    /// Perform hazard tracking.
    pub const TRACKED: Self = Self(2);
}

unsafe impl Encode for MTLHazardTrackingMode {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLHazardTrackingMode {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
