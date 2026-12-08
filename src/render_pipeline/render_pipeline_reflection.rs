use objc2::{
    extern_class, extern_conformance, msg_send,
    rc::Retained,
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{NSArray, NSObjectProtocol};

use crate::{MTLArgument, MTLBinding};

extern_class!(
    /// Reflection information about the bindings of each stage of a render pipeline.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlrenderpipelinereflection?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLRenderPipelineReflection;
);

// SAFETY (Send + Sync): [Apple lists this class's conformances](https://developer.apple.com/documentation/metal/mtlrenderpipelinereflection):
//
// > `Sendable`
//
// This permits transferring and concurrently sharing instances of this reference type.
unsafe impl Send for MTLRenderPipelineReflection {}
unsafe impl Sync for MTLRenderPipelineReflection {}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLRenderPipelineReflection {}
);

impl MTLRenderPipelineReflection {
    /// The bindings of the vertex function.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    pub fn vertex_bindings(&self) -> Box<[Retained<ProtocolObject<dyn MTLBinding>>]> {
        let bindings: Retained<NSArray<ProtocolObject<dyn MTLBinding>>> = unsafe { msg_send![self, vertexBindings] };
        bindings.to_vec().into_boxed_slice()
    }

    /// The bindings of the fragment function.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    pub fn fragment_bindings(&self) -> Box<[Retained<ProtocolObject<dyn MTLBinding>>]> {
        let bindings: Retained<NSArray<ProtocolObject<dyn MTLBinding>>> = unsafe { msg_send![self, fragmentBindings] };
        bindings.to_vec().into_boxed_slice()
    }

    /// The bindings of the tile function.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    pub fn tile_bindings(&self) -> Box<[Retained<ProtocolObject<dyn MTLBinding>>]> {
        let bindings: Retained<NSArray<ProtocolObject<dyn MTLBinding>>> = unsafe { msg_send![self, tileBindings] };
        bindings.to_vec().into_boxed_slice()
    }

    /// The bindings of the object function.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    pub fn object_bindings(&self) -> Box<[Retained<ProtocolObject<dyn MTLBinding>>]> {
        let bindings: Retained<NSArray<ProtocolObject<dyn MTLBinding>>> = unsafe { msg_send![self, objectBindings] };
        bindings.to_vec().into_boxed_slice()
    }

    /// The bindings of the mesh function.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    pub fn mesh_bindings(&self) -> Box<[Retained<ProtocolObject<dyn MTLBinding>>]> {
        let bindings: Retained<NSArray<ProtocolObject<dyn MTLBinding>>> = unsafe { msg_send![self, meshBindings] };
        bindings.to_vec().into_boxed_slice()
    }

    /// The arguments of the vertex function, or `None` if unavailable.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+; deprecated in macOS 13.0, iOS 16.0
    #[deprecated(note = "use vertex_bindings")]
    pub fn vertex_arguments(&self) -> Option<Box<[Retained<MTLArgument>]>> {
        let arguments: Option<Retained<NSArray<MTLArgument>>> = unsafe { msg_send![self, vertexArguments] };
        arguments.map(|arguments| arguments.to_vec().into_boxed_slice())
    }

    /// The arguments of the fragment function, or `None` if unavailable.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+; deprecated in macOS 13.0, iOS 16.0
    #[deprecated(note = "use fragment_bindings")]
    pub fn fragment_arguments(&self) -> Option<Box<[Retained<MTLArgument>]>> {
        let arguments: Option<Retained<NSArray<MTLArgument>>> = unsafe { msg_send![self, fragmentArguments] };
        arguments.map(|arguments| arguments.to_vec().into_boxed_slice())
    }

    /// The arguments of the tile function, or `None` if unavailable.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+; deprecated in macOS 13.0, Mac Catalyst 16.0, iOS 16.0, tvOS 16.0
    #[deprecated(note = "use tile_bindings")]
    pub fn tile_arguments(&self) -> Option<Box<[Retained<MTLArgument>]>> {
        let arguments: Option<Retained<NSArray<MTLArgument>>> = unsafe { msg_send![self, tileArguments] };
        arguments.map(|arguments| arguments.to_vec().into_boxed_slice())
    }
}
