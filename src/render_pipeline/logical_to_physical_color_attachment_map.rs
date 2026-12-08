use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

extern_class!(
    /// A remapping of color attachments from logical shader output indices to physical render pass indices.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtllogicaltophysicalcolorattachmentmap?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLLogicalToPhysicalColorAttachmentMap;
);

extern_conformance!(
    unsafe impl NSCopying for MTLLogicalToPhysicalColorAttachmentMap {}
);

unsafe impl CopyingHelper for MTLLogicalToPhysicalColorAttachmentMap {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLLogicalToPhysicalColorAttachmentMap {}
);

impl MTLLogicalToPhysicalColorAttachmentMap {
    extern_methods!(
        /// Maps the logical color attachment index `logical_index` to the physical index `physical_index`.
        #[unsafe(method(setPhysicalIndex:forLogicalIndex:))]
        #[unsafe(method_family = none)]
        pub fn set_physical_index(
            &self,
            physical_index: usize,
            logical_index: usize,
        );

        /// Returns the physical color attachment index that corresponds to `logical_index`.
        #[unsafe(method(getPhysicalIndexForLogicalIndex:))]
        #[unsafe(method_family = none)]
        pub fn physical_index(
            &self,
            logical_index: usize,
        ) -> usize;

        /// Resets the map to its default state.
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        pub fn reset(&self);
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLLogicalToPhysicalColorAttachmentMap {
    extern_methods!(
        /// Initializes a newly allocated map in its default state.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a map in its default state.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}
