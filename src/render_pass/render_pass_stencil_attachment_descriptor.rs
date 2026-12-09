#[cfg(feature = "bon")]
use objc2::runtime::ProtocolObject;
use objc2::{
    Encode, Encoding, RefEncode, extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::MTLRenderPassAttachmentDescriptor;
#[cfg(feature = "bon")]
use crate::{MTLLoadAction, MTLStoreAction, MTLTexture};

/// Controls the MSAA stencil resolve operation.
///
/// Availability: macOS 10.14+, iOS 12.0+, tvOS 14.5+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlmultisamplestencilresolvefilter?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLMultisampleStencilResolveFilter(pub usize);

impl MTLMultisampleStencilResolveFilter {
    /// The stencil sample corresponding to sample 0. This is the default behavior.
    pub const SAMPLE0: Self = Self(0);
    /// The stencil sample corresponding to whichever depth sample the depth resolve filter selects.
    ///
    /// If depth resolve is not enabled, the stencil sample is chosen based on what a depth resolve filter would
    /// have selected.
    pub const DEPTH_RESOLVED_SAMPLE: Self = Self(1);
}

unsafe impl Encode for MTLMultisampleStencilResolveFilter {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLMultisampleStencilResolveFilter {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

extern_class!(
    /// The stencil attachment of a render pass.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlrenderpassstencilattachmentdescriptor?language=objc)
    #[unsafe(super(MTLRenderPassAttachmentDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLRenderPassStencilAttachmentDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLRenderPassStencilAttachmentDescriptor {}
);

unsafe impl CopyingHelper for MTLRenderPassStencilAttachmentDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLRenderPassStencilAttachmentDescriptor {}
);

impl MTLRenderPassStencilAttachmentDescriptor {
    extern_methods!(
        /// The clear stencil value used if the load action is [`MTLLoadAction::CLEAR`](crate::MTLLoadAction::CLEAR).
        #[unsafe(method(clearStencil))]
        #[unsafe(method_family = none)]
        pub fn clear_stencil(&self) -> u32;

        /// Setter for [`clear_stencil`][Self::clear_stencil].
        #[unsafe(method(setClearStencil:))]
        #[unsafe(method_family = none)]
        pub fn set_clear_stencil(
            &self,
            clear_stencil: u32,
        );

        /// The filter used for stencil multisample resolve.
        /// Defaults to [`MTLMultisampleStencilResolveFilter::SAMPLE0`].
        ///
        /// Availability: macOS 10.14+, iOS 12.0+, tvOS 14.5+
        #[unsafe(method(stencilResolveFilter))]
        #[unsafe(method_family = none)]
        pub fn stencil_resolve_filter(&self) -> MTLMultisampleStencilResolveFilter;

        /// Setter for [`stencil_resolve_filter`][Self::stencil_resolve_filter].
        ///
        /// Availability: macOS 10.14+, iOS 12.0+, tvOS 14.5+
        #[unsafe(method(setStencilResolveFilter:))]
        #[unsafe(method_family = none)]
        pub fn set_stencil_resolve_filter(
            &self,
            filter: MTLMultisampleStencilResolveFilter,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLRenderPassStencilAttachmentDescriptor {
    extern_methods!(
        /// Initializes a newly allocated stencil attachment descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a stencil attachment descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLRenderPassStencilAttachmentDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        texture: Option<&ProtocolObject<dyn MTLTexture>>,
        level: Option<usize>,
        slice: Option<usize>,
        depth_plane: Option<usize>,
        resolve_texture: Option<&ProtocolObject<dyn MTLTexture>>,
        resolve_level: Option<usize>,
        resolve_slice: Option<usize>,
        resolve_depth_plane: Option<usize>,
        load_action: Option<MTLLoadAction>,
        store_action: Option<MTLStoreAction>,
        clear_stencil: Option<u32>,
        stencil_resolve_filter: Option<MTLMultisampleStencilResolveFilter>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(texture) = texture {
            descriptor.set_texture(Some(texture));
        }
        if let Some(level) = level {
            descriptor.set_level(level);
        }
        if let Some(slice) = slice {
            descriptor.set_slice(slice);
        }
        if let Some(depth_plane) = depth_plane {
            descriptor.set_depth_plane(depth_plane);
        }
        if let Some(resolve_texture) = resolve_texture {
            descriptor.set_resolve_texture(Some(resolve_texture));
        }
        if let Some(resolve_level) = resolve_level {
            descriptor.set_resolve_level(resolve_level);
        }
        if let Some(resolve_slice) = resolve_slice {
            descriptor.set_resolve_slice(resolve_slice);
        }
        if let Some(resolve_depth_plane) = resolve_depth_plane {
            descriptor.set_resolve_depth_plane(resolve_depth_plane);
        }
        if let Some(load_action) = load_action {
            descriptor.set_load_action(load_action);
        }
        if let Some(store_action) = store_action {
            descriptor.set_store_action(store_action);
        }
        if let Some(clear_stencil) = clear_stencil {
            descriptor.set_clear_stencil(clear_stencil);
        }
        if let Some(stencil_resolve_filter) = stencil_resolve_filter {
            descriptor.set_stencil_resolve_filter(stencil_resolve_filter);
        }
        descriptor
    }
}
