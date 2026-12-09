use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSObjectProtocol};

use crate::MTLFunction;

extern_class!(
    /// The additional binary functions used to incrementally create a render pipeline state.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlrenderpipelinefunctionsdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLRenderPipelineFunctionsDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLRenderPipelineFunctionsDescriptor {}
);

unsafe impl CopyingHelper for MTLRenderPipelineFunctionsDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLRenderPipelineFunctionsDescriptor {}
);

impl MTLRenderPipelineFunctionsDescriptor {
    /// The additional binary functions accessed from the vertex function in an incrementally created pipeline
    /// state.
    pub fn vertex_additional_binary_functions(&self) -> Option<Box<[Retained<ProtocolObject<dyn MTLFunction>>]>> {
        let functions: Option<Retained<NSArray<ProtocolObject<dyn MTLFunction>>>> =
            unsafe { msg_send![self, vertexAdditionalBinaryFunctions] };
        functions.map(|functions| functions.to_vec().into_boxed_slice())
    }

    /// Setter for [`vertex_additional_binary_functions`][Self::vertex_additional_binary_functions].
    pub fn set_vertex_additional_binary_functions(
        &self,
        functions: Option<&[&ProtocolObject<dyn MTLFunction>]>,
    ) {
        let functions = functions.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setVertexAdditionalBinaryFunctions: functions.as_deref()];
        }
    }

    /// The additional binary functions accessed from the fragment function in an incrementally created pipeline
    /// state.
    pub fn fragment_additional_binary_functions(&self) -> Option<Box<[Retained<ProtocolObject<dyn MTLFunction>>]>> {
        let functions: Option<Retained<NSArray<ProtocolObject<dyn MTLFunction>>>> =
            unsafe { msg_send![self, fragmentAdditionalBinaryFunctions] };
        functions.map(|functions| functions.to_vec().into_boxed_slice())
    }

    /// Setter for [`fragment_additional_binary_functions`][Self::fragment_additional_binary_functions].
    pub fn set_fragment_additional_binary_functions(
        &self,
        functions: Option<&[&ProtocolObject<dyn MTLFunction>]>,
    ) {
        let functions = functions.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setFragmentAdditionalBinaryFunctions: functions.as_deref()];
        }
    }

    /// The additional binary functions accessed from the tile function in an incrementally created pipeline
    /// state.
    pub fn tile_additional_binary_functions(&self) -> Option<Box<[Retained<ProtocolObject<dyn MTLFunction>>]>> {
        let functions: Option<Retained<NSArray<ProtocolObject<dyn MTLFunction>>>> =
            unsafe { msg_send![self, tileAdditionalBinaryFunctions] };
        functions.map(|functions| functions.to_vec().into_boxed_slice())
    }

    /// Setter for [`tile_additional_binary_functions`][Self::tile_additional_binary_functions].
    pub fn set_tile_additional_binary_functions(
        &self,
        functions: Option<&[&ProtocolObject<dyn MTLFunction>]>,
    ) {
        let functions = functions.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setTileAdditionalBinaryFunctions: functions.as_deref()];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTLRenderPipelineFunctionsDescriptor {
    extern_methods!(
        /// Initializes a newly allocated functions descriptor with no functions.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a functions descriptor with no functions.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLRenderPipelineFunctionsDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        vertex_additional_binary_functions: Option<&[&ProtocolObject<dyn MTLFunction>]>,
        fragment_additional_binary_functions: Option<&[&ProtocolObject<dyn MTLFunction>]>,
        tile_additional_binary_functions: Option<&[&ProtocolObject<dyn MTLFunction>]>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(vertex_additional_binary_functions) = vertex_additional_binary_functions {
            descriptor.set_vertex_additional_binary_functions(Some(vertex_additional_binary_functions));
        }
        if let Some(fragment_additional_binary_functions) = fragment_additional_binary_functions {
            descriptor.set_fragment_additional_binary_functions(Some(fragment_additional_binary_functions));
        }
        if let Some(tile_additional_binary_functions) = tile_additional_binary_functions {
            descriptor.set_tile_additional_binary_functions(Some(tile_additional_binary_functions));
        }
        descriptor
    }
}
