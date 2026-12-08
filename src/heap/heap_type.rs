use objc2::{Encode, Encoding, RefEncode};

/// Describes the mode of operation for an [`MTLHeap`](crate::MTLHeap) (from `MTLHeapType`).
///
/// Availability: macOS 10.15+, iOS 13.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlheaptype?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLHeapType(pub isize);

impl MTLHeapType {
    /// In this mode, resources are placed in the heap automatically.
    ///
    /// Automatically placed resources have optimal GPU-specific layout, and may perform better than
    /// [`MTLHeapType::PLACEMENT`]. This heap type is recommended when the heap primarily contains temporary
    /// write-often resources.
    pub const AUTOMATIC: Self = Self(0);
    /// In this mode, the app places resources in the heap.
    ///
    /// Manually placed resources allow the app to control memory usage and heap fragmentation directly.
    /// This heap type is recommended when the heap primarily contains persistent write-rarely resources.
    pub const PLACEMENT: Self = Self(1);
    /// A sparse heap, for placement sparse resources.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    pub const SPARSE: Self = Self(2);
}

unsafe impl Encode for MTLHeapType {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTLHeapType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
