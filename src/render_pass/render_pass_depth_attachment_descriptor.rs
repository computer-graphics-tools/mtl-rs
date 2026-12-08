use objc2::{
    Encode, Encoding, RefEncode, extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::MTLRenderPassAttachmentDescriptor;

/// Controls the MSAA depth resolve operation.
///
/// Supported on iOS GPU family 3 and later.
///
/// Availability: macOS 10.14+, iOS 9.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlmultisampledepthresolvefilter?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLMultisampleDepthResolveFilter(pub usize);

impl MTLMultisampleDepthResolveFilter {
    /// Resolves to the depth of sample 0.
    pub const SAMPLE0: Self = Self(0);
    /// Resolves to the minimum depth of all samples.
    pub const MIN: Self = Self(1);
    /// Resolves to the maximum depth of all samples.
    pub const MAX: Self = Self(2);
}

unsafe impl Encode for MTLMultisampleDepthResolveFilter {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLMultisampleDepthResolveFilter {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

extern_class!(
    /// The depth attachment of a render pass.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlrenderpassdepthattachmentdescriptor?language=objc)
    #[unsafe(super(MTLRenderPassAttachmentDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLRenderPassDepthAttachmentDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLRenderPassDepthAttachmentDescriptor {}
);

unsafe impl CopyingHelper for MTLRenderPassDepthAttachmentDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLRenderPassDepthAttachmentDescriptor {}
);

impl MTLRenderPassDepthAttachmentDescriptor {
    extern_methods!(
        /// The clear depth value used if the load action is [`MTLLoadAction::CLEAR`](crate::MTLLoadAction::CLEAR).
        #[unsafe(method(clearDepth))]
        #[unsafe(method_family = none)]
        pub fn clear_depth(&self) -> f64;

        /// Setter for [`clear_depth`][Self::clear_depth].
        #[unsafe(method(setClearDepth:))]
        #[unsafe(method_family = none)]
        pub fn set_clear_depth(
            &self,
            clear_depth: f64,
        );

        /// The filter used for depth multisample resolve. Defaults to [`MTLMultisampleDepthResolveFilter::SAMPLE0`].
        ///
        /// Availability: macOS 10.14+, iOS 9.0+
        #[unsafe(method(depthResolveFilter))]
        #[unsafe(method_family = none)]
        pub fn depth_resolve_filter(&self) -> MTLMultisampleDepthResolveFilter;

        /// Setter for [`depth_resolve_filter`][Self::depth_resolve_filter].
        ///
        /// Availability: macOS 10.14+, iOS 9.0+
        #[unsafe(method(setDepthResolveFilter:))]
        #[unsafe(method_family = none)]
        pub fn set_depth_resolve_filter(
            &self,
            filter: MTLMultisampleDepthResolveFilter,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLRenderPassDepthAttachmentDescriptor {
    extern_methods!(
        /// Initializes a newly allocated depth attachment descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a depth attachment descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}
