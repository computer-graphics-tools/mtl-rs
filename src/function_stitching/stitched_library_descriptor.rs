use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSObjectProtocol};

use super::{MTLFunctionStitchingGraph, MTLStitchedLibraryOptions};
use crate::{MTLBinaryArchive, library::MTLFunction};

extern_class!(
    /// A container for the graphs and functions needed to create the stitched functions the graphs describe.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlstitchedlibrarydescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLStitchedLibraryDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLStitchedLibraryDescriptor {}
);

unsafe impl CopyingHelper for MTLStitchedLibraryDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLStitchedLibraryDescriptor {}
);

impl MTLStitchedLibraryDescriptor {
    extern_methods!(
        /// The options to use for the new library.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(options))]
        #[unsafe(method_family = none)]
        pub fn options(&self) -> MTLStitchedLibraryOptions;

        /// Sets [`options`][Self::options].
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(setOptions:))]
        #[unsafe(method_family = none)]
        pub fn set_options(
            &self,
            options: MTLStitchedLibraryOptions,
        );

        /// Initializes an allocated descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );

    /// The graphs describing the stitched functions.
    pub fn function_graphs(&self) -> Box<[Retained<MTLFunctionStitchingGraph>]> {
        let function_graphs: Retained<NSArray<MTLFunctionStitchingGraph>> = unsafe { msg_send![self, functionGraphs] };
        function_graphs.to_vec().into_boxed_slice()
    }

    /// Sets [`function_graphs`][Self::function_graphs].
    pub fn set_function_graphs(
        &self,
        function_graphs: &[&MTLFunctionStitchingGraph],
    ) {
        let function_graphs = NSArray::from_slice(function_graphs);
        unsafe {
            let _: () = msg_send![self, setFunctionGraphs: &*function_graphs];
        }
    }

    /// The functions the graphs call.
    pub fn functions(&self) -> Box<[Retained<ProtocolObject<dyn MTLFunction>>]> {
        let functions: Retained<NSArray<ProtocolObject<dyn MTLFunction>>> = unsafe { msg_send![self, functions] };
        functions.to_vec().into_boxed_slice()
    }

    /// Sets [`functions`][Self::functions].
    pub fn set_functions(
        &self,
        functions: &[&ProtocolObject<dyn MTLFunction>],
    ) {
        let functions = NSArray::from_slice(functions);
        unsafe {
            let _: () = msg_send![self, setFunctions: &*functions];
        }
    }

    /// The binary archives to search for precompiled stitched libraries during the compilation of this
    /// library.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    pub fn binary_archives(&self) -> Box<[Retained<ProtocolObject<dyn MTLBinaryArchive>>]> {
        let binary_archives: Retained<NSArray<ProtocolObject<dyn MTLBinaryArchive>>> =
            unsafe { msg_send![self, binaryArchives] };
        binary_archives.to_vec().into_boxed_slice()
    }

    /// Sets [`binary_archives`][Self::binary_archives].
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    pub fn set_binary_archives(
        &self,
        binary_archives: &[&ProtocolObject<dyn MTLBinaryArchive>],
    ) {
        let binary_archives = NSArray::from_slice(binary_archives);
        unsafe {
            let _: () = msg_send![self, setBinaryArchives: &*binary_archives];
        }
    }
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLStitchedLibraryDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        options: Option<MTLStitchedLibraryOptions>,
        function_graphs: Option<&[&MTLFunctionStitchingGraph]>,
        functions: Option<&[&ProtocolObject<dyn MTLFunction>]>,
        binary_archives: Option<&[&ProtocolObject<dyn MTLBinaryArchive>]>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(options) = options {
            descriptor.set_options(options);
        }
        if let Some(function_graphs) = function_graphs {
            descriptor.set_function_graphs(function_graphs);
        }
        if let Some(functions) = functions {
            descriptor.set_functions(functions);
        }
        if let Some(binary_archives) = binary_archives {
            descriptor.set_binary_archives(binary_archives);
        }
        descriptor
    }
}
