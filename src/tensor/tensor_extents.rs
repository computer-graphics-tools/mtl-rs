use objc2::{
    ClassType, extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

/// The largest rank a tensor can have.
pub const MTL_TENSOR_MAX_RANK: usize = 16;

extern_class!(
    /// An integer array that holds per-dimension values such as tensor sizes, strides, or block factors.
    ///
    /// Supports a rank between `0` and [`MTL_TENSOR_MAX_RANK`].
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltensorextents?language=objc)
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this class `Sendable`, but its interface is read-only, so these
    /// bindings implement `Send + Sync`.
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLTensorExtents;
);

unsafe impl Send for MTLTensorExtents {}
unsafe impl Sync for MTLTensorExtents {}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLTensorExtents {}
);

extern_conformance!(
    unsafe impl NSCopying for MTLTensorExtents {}
);

unsafe impl CopyingHelper for MTLTensorExtents {
    type Result = Self;
}

impl MTLTensorExtents {
    extern_methods!(
        /// The number of values in the extents object.
        #[unsafe(method(rank))]
        #[unsafe(method_family = none)]
        pub fn rank(&self) -> usize;

        /// Returns the value at the specified dimension index.
        ///
        /// The first index corresponds to the innermost dimension. Returns `-1` if
        /// `dimension_index` is greater than or equal to [`rank`](Self::rank).
        #[unsafe(method(extentAtDimensionIndex:))]
        #[unsafe(method_family = none)]
        pub fn extent(
            &self,
            dimension_index: usize,
        ) -> isize;
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLTensorExtents {
    extern_methods!(
        /// Initializes an allocated extents object with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates an extents object with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

impl MTLTensorExtents {
    /// Creates an extents object with the values you provide, one per dimension.
    ///
    /// The rank is `values.len()`; an empty slice creates a scalar (rank-zero) extents.
    /// The first element corresponds to the innermost dimension.
    ///
    /// Returns `None` if the rank exceeds [`MTL_TENSOR_MAX_RANK`].
    pub fn with_values(values: &[isize]) -> Option<Retained<Self>> {
        let values_ptr: *const isize = if values.is_empty() {
            core::ptr::null()
        } else {
            values.as_ptr()
        };
        unsafe {
            let this: Allocated<Self> = msg_send![Self::class(), alloc];
            msg_send![this, initWithRank: values.len(), values: values_ptr]
        }
    }
}
