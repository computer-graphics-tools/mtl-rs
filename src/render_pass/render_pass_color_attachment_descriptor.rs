#[cfg(feature = "bon")]
use objc2::runtime::ProtocolObject;
use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::{MTLClearColor, MTLRenderPassAttachmentDescriptor};
#[cfg(feature = "bon")]
use crate::{MTLLoadAction, MTLStoreAction, MTLTexture};

extern_class!(
    /// A color attachment of a render pass.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlrenderpasscolorattachmentdescriptor?language=objc)
    #[unsafe(super(MTLRenderPassAttachmentDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLRenderPassColorAttachmentDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLRenderPassColorAttachmentDescriptor {}
);

unsafe impl CopyingHelper for MTLRenderPassColorAttachmentDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLRenderPassColorAttachmentDescriptor {}
);

impl MTLRenderPassColorAttachmentDescriptor {
    extern_methods!(
        /// The clear color used if the load action is [`MTLLoadAction::CLEAR`](crate::MTLLoadAction::CLEAR).
        #[unsafe(method(clearColor))]
        #[unsafe(method_family = none)]
        pub fn clear_color(&self) -> MTLClearColor;

        /// Setter for [`clear_color`][Self::clear_color].
        #[unsafe(method(setClearColor:))]
        #[unsafe(method_family = none)]
        pub fn set_clear_color(
            &self,
            clear_color: MTLClearColor,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLRenderPassColorAttachmentDescriptor {
    extern_methods!(
        /// Initializes a newly allocated color attachment descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a color attachment descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLRenderPassColorAttachmentDescriptor {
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
        clear_color: Option<MTLClearColor>,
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
        if let Some(clear_color) = clear_color {
            descriptor.set_clear_color(clear_color);
        }
        descriptor
    }
}
