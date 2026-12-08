use objc2::{
    AnyThread, extern_class, extern_conformance, extern_methods, msg_send,
    rc::Retained,
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSObjectProtocol, NSString};

use crate::{MTLFunctionStitchingAttribute, MTLFunctionStitchingFunctionNode};

extern_class!(
    /// A function graph that describes a directed acyclic graph.
    ///
    /// The return value of the output node is the return value of the final stitched function.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlfunctionstitchinggraph?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLFunctionStitchingGraph;
);

extern_conformance!(
    unsafe impl NSCopying for MTLFunctionStitchingGraph {}
);

unsafe impl CopyingHelper for MTLFunctionStitchingGraph {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLFunctionStitchingGraph {}
);

impl MTLFunctionStitchingGraph {
    extern_methods!(
        /// The node whose return value is the stitched function's return value.
        #[unsafe(method(outputNode))]
        #[unsafe(method_family = none)]
        pub fn output_node(&self) -> Option<Retained<MTLFunctionStitchingFunctionNode>>;

        /// Sets [`output_node`][Self::output_node].
        #[unsafe(method(setOutputNode:))]
        #[unsafe(method_family = none)]
        pub fn set_output_node(
            &self,
            output_node: Option<&MTLFunctionStitchingFunctionNode>,
        );
    );

    /// Creates a graph for the stitched function named `function_name`.
    pub fn new(
        function_name: &str,
        nodes: &[&MTLFunctionStitchingFunctionNode],
        output_node: Option<&MTLFunctionStitchingFunctionNode>,
        attributes: &[&ProtocolObject<dyn MTLFunctionStitchingAttribute>],
    ) -> Retained<Self> {
        let function_name = NSString::from_str(function_name);
        let nodes = NSArray::from_slice(nodes);
        let attributes = NSArray::from_slice(attributes);
        unsafe {
            msg_send![
                Self::alloc(),
                initWithFunctionName: &*function_name,
                nodes: &*nodes,
                outputNode: output_node,
                attributes: &*attributes
            ]
        }
    }

    /// The name of the stitched function.
    pub fn function_name(&self) -> String {
        let name: Retained<NSString> = unsafe { msg_send![self, functionName] };
        name.to_string()
    }

    /// Sets [`function_name`][Self::function_name].
    pub fn set_function_name(
        &self,
        name: &str,
    ) {
        unsafe {
            let _: () = msg_send![self, setFunctionName: &*NSString::from_str(name)];
        }
    }

    /// The function nodes of the graph.
    pub fn nodes(&self) -> Box<[Retained<MTLFunctionStitchingFunctionNode>]> {
        let nodes: Retained<NSArray<MTLFunctionStitchingFunctionNode>> = unsafe { msg_send![self, nodes] };
        nodes.to_vec().into_boxed_slice()
    }

    /// Sets [`nodes`][Self::nodes].
    pub fn set_nodes(
        &self,
        nodes: &[&MTLFunctionStitchingFunctionNode],
    ) {
        let nodes = NSArray::from_slice(nodes);
        unsafe {
            let _: () = msg_send![self, setNodes: &*nodes];
        }
    }

    /// The attributes applied to the stitched function.
    pub fn attributes(&self) -> Box<[Retained<ProtocolObject<dyn MTLFunctionStitchingAttribute>>]> {
        let attributes: Retained<NSArray<ProtocolObject<dyn MTLFunctionStitchingAttribute>>> =
            unsafe { msg_send![self, attributes] };
        attributes.to_vec().into_boxed_slice()
    }

    /// Sets [`attributes`][Self::attributes].
    pub fn set_attributes(
        &self,
        attributes: &[&ProtocolObject<dyn MTLFunctionStitchingAttribute>],
    ) {
        let attributes = NSArray::from_slice(attributes);
        unsafe {
            let _: () = msg_send![self, setAttributes: &*attributes];
        }
    }
}
