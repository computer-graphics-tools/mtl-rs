use objc2::{
    AnyThread, extern_class, extern_conformance, extern_methods, extern_protocol, msg_send, rc::Retained,
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

extern_protocol!(
    /// A node used in a graph for stitching.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlfunctionstitchingnode?language=objc)
    ///
    /// # Safety
    ///
    /// Implementors must be valid Objective-C objects that conform to the
    /// `MTLFunctionStitchingNode` protocol, including its `NSCopying`
    /// contract.
    #[expect(
        clippy::missing_safety_doc,
        reason = "extern_protocol does not attach this safety section to its generated unsafe trait"
    )]
    pub unsafe trait MTLFunctionStitchingNode: NSObjectProtocol + NSCopying {}
);

extern_class!(
    /// An indexed input node of the produced stitched function.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlfunctionstitchinginputnode?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLFunctionStitchingInputNode;
);

extern_conformance!(
    unsafe impl MTLFunctionStitchingNode for MTLFunctionStitchingInputNode {}
);

extern_conformance!(
    unsafe impl NSCopying for MTLFunctionStitchingInputNode {}
);

unsafe impl CopyingHelper for MTLFunctionStitchingInputNode {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLFunctionStitchingInputNode {}
);

impl MTLFunctionStitchingInputNode {
    extern_methods!(
        /// The index of the stitched function's argument this node reads.
        #[unsafe(method(argumentIndex))]
        #[unsafe(method_family = none)]
        pub fn argument_index(&self) -> usize;

        /// Sets [`argument_index`][Self::argument_index].
        #[unsafe(method(setArgumentIndex:))]
        #[unsafe(method_family = none)]
        pub fn set_argument_index(
            &self,
            argument_index: usize,
        );
    );

    /// Creates an input node for the stitched function's argument at `argument_index`.
    pub fn new(argument_index: usize) -> Retained<Self> {
        unsafe { msg_send![Self::alloc(), initWithArgumentIndex: argument_index] }
    }
}
