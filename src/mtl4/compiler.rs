use std::path::Path;

use objc2::{
    Message, extern_class, extern_conformance, extern_methods, extern_protocol, msg_send,
    rc::{Allocated, Retained},
    runtime::ProtocolObject,
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSObject, NSObjectProtocol, NSString};

use crate::{
    CallbackBlock, MTL4Archive, MTL4BinaryFunction, MTL4BinaryFunctionDescriptor, MTL4CompilerTask,
    MTL4ComputePipelineDescriptor, MTL4LibraryDescriptor, MTL4MachineLearningPipelineDescriptor,
    MTL4MachineLearningPipelineState, MTL4NewBinaryFunctionCompletionHandler,
    MTL4NewMachineLearningPipelineStateCompletionHandler, MTL4PipelineDataSetSerializer, MTL4PipelineDescriptor,
    MTL4PipelineStageDynamicLinkingDescriptor, MTL4RenderPipelineDynamicLinkingDescriptor, MTLComputePipelineState,
    MTLDevice, MTLDynamicLibrary, MTLLibrary, MTLNewComputePipelineStateCompletionHandler,
    MTLNewDynamicLibraryCompletionHandler, MTLNewLibraryCompletionHandler, MTLNewRenderPipelineStateCompletionHandler,
    MTLRenderPipelineState, MetalError, MetalErrorBridge,
};

extern_class!(
    /// Groups together properties for creating a compiler context.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4compilerdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4CompilerDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4CompilerDescriptor {}
);

unsafe impl CopyingHelper for MTL4CompilerDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4CompilerDescriptor {}
);

impl MTL4CompilerDescriptor {
    extern_methods!(
        /// The pipeline data set serializer into which this compiler stores data for all pipelines it creates.
        #[unsafe(method(pipelineDataSetSerializer))]
        #[unsafe(method_family = none)]
        pub fn pipeline_data_set_serializer(
            &self
        ) -> Option<Retained<ProtocolObject<dyn MTL4PipelineDataSetSerializer>>>;

        /// Setter for [`pipeline_data_set_serializer`][Self::pipeline_data_set_serializer].
        #[unsafe(method(setPipelineDataSetSerializer:))]
        #[unsafe(method_family = none)]
        pub fn set_pipeline_data_set_serializer(
            &self,
            pipeline_data_set_serializer: Option<&ProtocolObject<dyn MTL4PipelineDataSetSerializer>>,
        );
    );

    /// An optional label for the compiler, for debugging purposes.
    pub fn label(&self) -> Option<String> {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }

    /// Setter for [`label`][Self::label].
    pub fn set_label(
        &self,
        label: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTL4CompilerDescriptor {
    extern_methods!(
        /// Initializes an allocated descriptor with default property values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a descriptor with default property values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

extern_class!(
    /// The configuration options that control the behavior of a compilation task for a Metal 4 compiler instance.
    ///
    /// You can configure task-specific settings that affect a compilation task by creating an instance of this
    /// class, setting its properties, and passing it to one of the applicable methods of an [`MTL4Compiler`]
    /// instance, such as [`MTL4CompilerExt::new_compute_pipeline_state`].
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4compilertaskoptions?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4CompilerTaskOptions;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4CompilerTaskOptions {}
);

unsafe impl CopyingHelper for MTL4CompilerTaskOptions {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4CompilerTaskOptions {}
);

impl MTL4CompilerTaskOptions {
    /// Archive instances that can potentially accelerate a compilation task.
    ///
    /// The compiler can reduce the runtime of a compilation task if it finds an entry that matches a function
    /// description within any of these archives. The compiler searches the archives in order.
    ///
    /// Consider adding archives in scenarios that can benefit from the runtime savings, such as repeat builds
    /// or when your app can share compilation results across multiple contexts.
    ///
    /// Only add [`MTL4Archive`] instances that are compatible with the Metal device.
    pub fn lookup_archives(&self) -> Option<Box<[Retained<ProtocolObject<dyn MTL4Archive>>]>> {
        let archives: Option<Retained<NSArray<ProtocolObject<dyn MTL4Archive>>>> =
            unsafe { msg_send![self, lookupArchives] };
        archives.map(|archives| archives.to_vec().into_boxed_slice())
    }

    /// Setter for [`lookup_archives`][Self::lookup_archives].
    pub fn set_lookup_archives(
        &self,
        lookup_archives: Option<&[&ProtocolObject<dyn MTL4Archive>]>,
    ) {
        let lookup_archives = lookup_archives.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setLookupArchives: lookup_archives.as_deref()];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTL4CompilerTaskOptions {
    extern_methods!(
        /// Initializes allocated options with default property values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates options with default property values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

extern_protocol!(
    /// An abstraction for a pipeline state and shader function compiler.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4compiler?language=objc)
    ///
    /// # Safety
    ///
    /// Implementors must be valid Objective-C objects that conform to the
    /// `MTL4Compiler` protocol. Metal declares this protocol sendable.
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtl4compiler):
    ///
    /// > `protocol MTL4Compiler : NSObjectProtocol, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTL4Compiler: NSObjectProtocol + Send + Sync {
        /// The device that this compiler belongs to.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// The pipeline data set serializer into which this compiler stores data for all pipelines it creates.
        #[unsafe(method(pipelineDataSetSerializer))]
        #[unsafe(method_family = none)]
        fn pipeline_data_set_serializer(&self) -> Option<Retained<ProtocolObject<dyn MTL4PipelineDataSetSerializer>>>;
    }
);

/// Rust-native methods of [`MTL4Compiler`].
pub trait MTL4CompilerExt: MTL4Compiler + Message {
    /// The optional label you specify at creation time with [`MTL4CompilerDescriptor::set_label`].
    fn label(&self) -> Option<String>
    where
        Self: Sized,
    {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }

    /// Creates a Metal library synchronously.
    ///
    /// `descriptor` describes the library to create.
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it can't create the library.
    fn new_library(
        &self,
        descriptor: &MTL4LibraryDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLLibrary>>, MetalError>
    where
        Self: Sized,
    {
        unsafe { msg_send![self, newLibraryWithDescriptor: descriptor, error: _] }.map_err(MetalError::from_nserror)
    }

    /// Creates a dynamic library synchronously from a library containing Metal IR code.
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it can't create the dynamic library.
    fn new_dynamic_library(
        &self,
        library: &ProtocolObject<dyn MTLLibrary>,
    ) -> Result<Retained<ProtocolObject<dyn MTLDynamicLibrary>>, MetalError>
    where
        Self: Sized,
    {
        unsafe { msg_send![self, newDynamicLibrary: library, error: _] }.map_err(MetalError::from_nserror)
    }

    /// Creates a dynamic library synchronously from the contents of the file at `path`.
    ///
    /// # Errors
    ///
    /// Returns an error if `path` can't be represented as a file URL, or the error Metal reports when it
    /// can't create the dynamic library.
    fn new_dynamic_library_with_path(
        &self,
        path: &Path,
    ) -> Result<Retained<ProtocolObject<dyn MTLDynamicLibrary>>, MetalError>
    where
        Self: Sized,
    {
        let url = crate::util::file_url(path, "newDynamicLibraryWithURL:error:")?;
        unsafe { msg_send![self, newDynamicLibraryWithURL: &*url, error: _] }.map_err(MetalError::from_nserror)
    }

    /// Creates a compute pipeline state synchronously.
    ///
    /// # Arguments
    ///
    /// * `descriptor` - Describes the compute pipeline to create.
    /// * `dynamic_linking_descriptor` - Optional additional configuration for linking the pipeline state.
    /// * `compiler_task_options` - Optional parameters that influence the compilation process.
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it can't create the pipeline state.
    fn new_compute_pipeline_state(
        &self,
        descriptor: &MTL4ComputePipelineDescriptor,
        dynamic_linking_descriptor: Option<&MTL4PipelineStageDynamicLinkingDescriptor>,
        compiler_task_options: Option<&MTL4CompilerTaskOptions>,
    ) -> Result<Retained<ProtocolObject<dyn MTLComputePipelineState>>, MetalError>
    where
        Self: Sized,
    {
        unsafe {
            msg_send![
                self,
                newComputePipelineStateWithDescriptor: descriptor,
                dynamicLinkingDescriptor: dynamic_linking_descriptor,
                compilerTaskOptions: compiler_task_options,
                error: _
            ]
        }
        .map_err(MetalError::from_nserror)
    }

    /// Creates a render pipeline state synchronously.
    ///
    /// Use this method to build any render pipeline type, including render, tile, and mesh render pipeline
    /// states. The type of `descriptor` indicates the pipeline type this method builds.
    ///
    /// # Arguments
    ///
    /// * `descriptor` - A render, tile, or mesh pipeline descriptor that describes the pipeline to create.
    /// * `dynamic_linking_descriptor` - Optional additional configuration for linking the pipeline state.
    /// * `compiler_task_options` - Optional parameters that influence the compilation process.
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it can't create the pipeline state, including when `descriptor`
    /// is a compute pipeline descriptor.
    fn new_render_pipeline_state(
        &self,
        descriptor: &MTL4PipelineDescriptor,
        dynamic_linking_descriptor: Option<&MTL4RenderPipelineDynamicLinkingDescriptor>,
        compiler_task_options: Option<&MTL4CompilerTaskOptions>,
    ) -> Result<Retained<ProtocolObject<dyn MTLRenderPipelineState>>, MetalError>
    where
        Self: Sized,
    {
        unsafe {
            msg_send![
                self,
                newRenderPipelineStateWithDescriptor: descriptor,
                dynamicLinkingDescriptor: dynamic_linking_descriptor,
                compilerTaskOptions: compiler_task_options,
                error: _
            ]
        }
        .map_err(MetalError::from_nserror)
    }

    /// Creates a fully specialized render pipeline state synchronously from a previously unspecialized one.
    ///
    /// Metal specializes `pipeline` with the state values `descriptor` provides, observing these rules:
    /// * The compiler only updates properties that were originally specified as *unspecialized*. It doesn't
    ///   modify other, already-specialized properties.
    /// * The compiler sets to their default behavior any unspecialized properties that `descriptor` doesn't
    ///   specialize.
    ///
    /// Metal can't specialize a pipeline if the original pipeline state doesn't have any unspecialized
    /// properties, and you can't re-specialize a previously specialized pipeline state.
    ///
    /// # Arguments
    ///
    /// * `descriptor` - A render pipeline descriptor of any type: default, tile, or mesh.
    /// * `pipeline` - A render pipeline state containing unspecialized substate.
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it can't specialize the pipeline state.
    fn new_render_pipeline_state_by_specialization(
        &self,
        descriptor: &MTL4PipelineDescriptor,
        pipeline: &ProtocolObject<dyn MTLRenderPipelineState>,
    ) -> Result<Retained<ProtocolObject<dyn MTLRenderPipelineState>>, MetalError>
    where
        Self: Sized,
    {
        unsafe {
            msg_send![
                self,
                newRenderPipelineStateBySpecializationWithDescriptor: descriptor,
                pipeline: pipeline,
                error: _
            ]
        }
        .map_err(MetalError::from_nserror)
    }

    /// Creates a binary visible or intersection function synchronously.
    ///
    /// # Arguments
    ///
    /// * `descriptor` - The binary function descriptor to create the binary function from.
    /// * `compiler_task_options` - Optional parameters that influence the compilation process.
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it can't create the binary function.
    fn new_binary_function(
        &self,
        descriptor: &MTL4BinaryFunctionDescriptor,
        compiler_task_options: Option<&MTL4CompilerTaskOptions>,
    ) -> Result<Retained<ProtocolObject<dyn MTL4BinaryFunction>>, MetalError>
    where
        Self: Sized,
    {
        unsafe {
            msg_send![
                self,
                newBinaryFunctionWithDescriptor: descriptor,
                compilerTaskOptions: compiler_task_options,
                error: _
            ]
        }
        .map_err(MetalError::from_nserror)
    }

    /// Creates a machine learning pipeline state synchronously.
    ///
    /// `descriptor` describes the machine learning pipeline state to create.
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it can't create the pipeline state.
    fn new_machine_learning_pipeline_state(
        &self,
        descriptor: &MTL4MachineLearningPipelineDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTL4MachineLearningPipelineState>>, MetalError>
    where
        Self: Sized,
    {
        unsafe { msg_send![self, newMachineLearningPipelineStateWithDescriptor: descriptor, error: _] }
            .map_err(MetalError::from_nserror)
    }

    /// Creates a Metal library asynchronously.
    ///
    /// Metal calls `completion_handler` when it finishes the build task. Returns the compiler task that
    /// represents the asynchronous compilation.
    fn new_library_completion_handler(
        &self,
        descriptor: &MTL4LibraryDescriptor,
        completion_handler: MTLNewLibraryCompletionHandler,
    ) -> Retained<ProtocolObject<dyn MTL4CompilerTask>>
    where
        Self: Sized,
    {
        unsafe {
            msg_send![
                self,
                newLibraryWithDescriptor: descriptor,
                completionHandler: completion_handler.as_block()
            ]
        }
    }

    /// Creates a dynamic library asynchronously from a library containing Metal IR code.
    ///
    /// Metal calls `completion_handler` when it finishes the build task. Returns the compiler task that
    /// represents the asynchronous compilation.
    fn new_dynamic_library_completion_handler(
        &self,
        library: &ProtocolObject<dyn MTLLibrary>,
        completion_handler: MTLNewDynamicLibraryCompletionHandler,
    ) -> Retained<ProtocolObject<dyn MTL4CompilerTask>>
    where
        Self: Sized,
    {
        unsafe {
            msg_send![
                self,
                newDynamicLibrary: library,
                completionHandler: completion_handler.as_block()
            ]
        }
    }

    /// Creates a dynamic library asynchronously from the contents of the file at `path`.
    ///
    /// Metal calls `completion_handler` when it finishes the build task. Returns the compiler task that
    /// represents the asynchronous compilation.
    ///
    /// # Errors
    ///
    /// Returns an error if `path` can't be represented as a file URL; Metal then doesn't start a task.
    fn new_dynamic_library_with_path_completion_handler(
        &self,
        path: &Path,
        completion_handler: MTLNewDynamicLibraryCompletionHandler,
    ) -> Result<Retained<ProtocolObject<dyn MTL4CompilerTask>>, MetalError>
    where
        Self: Sized,
    {
        let url = crate::util::file_url(path, "newDynamicLibraryWithURL:completionHandler:")?;
        Ok(unsafe {
            msg_send![
                self,
                newDynamicLibraryWithURL: &*url,
                completionHandler: completion_handler.as_block()
            ]
        })
    }

    /// Creates a compute pipeline state asynchronously.
    ///
    /// Takes the same arguments as [`new_compute_pipeline_state`][Self::new_compute_pipeline_state]. Metal
    /// calls `completion_handler` when it finishes the build task. Returns the compiler task that represents
    /// the asynchronous compilation.
    fn new_compute_pipeline_state_completion_handler(
        &self,
        descriptor: &MTL4ComputePipelineDescriptor,
        dynamic_linking_descriptor: Option<&MTL4PipelineStageDynamicLinkingDescriptor>,
        compiler_task_options: Option<&MTL4CompilerTaskOptions>,
        completion_handler: MTLNewComputePipelineStateCompletionHandler,
    ) -> Retained<ProtocolObject<dyn MTL4CompilerTask>>
    where
        Self: Sized,
    {
        unsafe {
            msg_send![
                self,
                newComputePipelineStateWithDescriptor: descriptor,
                dynamicLinkingDescriptor: dynamic_linking_descriptor,
                compilerTaskOptions: compiler_task_options,
                completionHandler: completion_handler.as_block()
            ]
        }
    }

    /// Creates a render pipeline state asynchronously.
    ///
    /// Takes the same arguments as [`new_render_pipeline_state`][Self::new_render_pipeline_state]. Metal
    /// calls `completion_handler` when it finishes the build task. Returns the compiler task that represents
    /// the asynchronous compilation.
    fn new_render_pipeline_state_completion_handler(
        &self,
        descriptor: &MTL4PipelineDescriptor,
        dynamic_linking_descriptor: Option<&MTL4RenderPipelineDynamicLinkingDescriptor>,
        compiler_task_options: Option<&MTL4CompilerTaskOptions>,
        completion_handler: MTLNewRenderPipelineStateCompletionHandler,
    ) -> Retained<ProtocolObject<dyn MTL4CompilerTask>>
    where
        Self: Sized,
    {
        unsafe {
            msg_send![
                self,
                newRenderPipelineStateWithDescriptor: descriptor,
                dynamicLinkingDescriptor: dynamic_linking_descriptor,
                compilerTaskOptions: compiler_task_options,
                completionHandler: completion_handler.as_block()
            ]
        }
    }

    /// Creates a render pipeline state asynchronously from a previously unspecialized one.
    ///
    /// Follows the same rules as
    /// [`new_render_pipeline_state_by_specialization`][Self::new_render_pipeline_state_by_specialization].
    /// Metal calls `completion_handler` when it finishes the build task. Returns the compiler task that
    /// represents the asynchronous compilation.
    fn new_render_pipeline_state_by_specialization_completion_handler(
        &self,
        descriptor: &MTL4PipelineDescriptor,
        pipeline: &ProtocolObject<dyn MTLRenderPipelineState>,
        completion_handler: MTLNewRenderPipelineStateCompletionHandler,
    ) -> Retained<ProtocolObject<dyn MTL4CompilerTask>>
    where
        Self: Sized,
    {
        unsafe {
            msg_send![
                self,
                newRenderPipelineStateBySpecializationWithDescriptor: descriptor,
                pipeline: pipeline,
                completionHandler: completion_handler.as_block()
            ]
        }
    }

    /// Creates a binary version of a GPU visible function or GPU intersection function asynchronously.
    ///
    /// `descriptor` tells the method which GPU function to make into a binary function and which options to
    /// apply when compiling it. Metal calls `completion_handler` when it finishes compiling the binary
    /// function. Returns the compiler task that represents the asynchronous compilation.
    fn new_binary_function_completion_handler(
        &self,
        descriptor: &MTL4BinaryFunctionDescriptor,
        compiler_task_options: Option<&MTL4CompilerTaskOptions>,
        completion_handler: MTL4NewBinaryFunctionCompletionHandler,
    ) -> Retained<ProtocolObject<dyn MTL4CompilerTask>>
    where
        Self: Sized,
    {
        unsafe {
            msg_send![
                self,
                newBinaryFunctionWithDescriptor: descriptor,
                compilerTaskOptions: compiler_task_options,
                completionHandler: completion_handler.as_block()
            ]
        }
    }

    /// Creates a machine learning pipeline state asynchronously.
    ///
    /// Metal calls `completion_handler` when it finishes the build task. Returns the compiler task that
    /// represents the asynchronous compilation.
    fn new_machine_learning_pipeline_state_completion_handler(
        &self,
        descriptor: &MTL4MachineLearningPipelineDescriptor,
        completion_handler: MTL4NewMachineLearningPipelineStateCompletionHandler,
    ) -> Retained<ProtocolObject<dyn MTL4CompilerTask>>
    where
        Self: Sized,
    {
        unsafe {
            msg_send![
                self,
                newMachineLearningPipelineStateWithDescriptor: descriptor,
                completionHandler: completion_handler.as_block()
            ]
        }
    }
}

impl<T: MTL4Compiler + Message> MTL4CompilerExt for T {}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTL4CompilerDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        pipeline_data_set_serializer: Option<&ProtocolObject<dyn MTL4PipelineDataSetSerializer>>,
        label: Option<&str>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(pipeline_data_set_serializer) = pipeline_data_set_serializer {
            descriptor.set_pipeline_data_set_serializer(Some(pipeline_data_set_serializer));
        }
        if let Some(label) = label {
            descriptor.set_label(Some(label));
        }
        descriptor
    }
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTL4CompilerTaskOptions {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(lookup_archives: Option<&[&ProtocolObject<dyn MTL4Archive>]>) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(lookup_archives) = lookup_archives {
            descriptor.set_lookup_archives(Some(lookup_archives));
        }
        descriptor
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use objc2::runtime::ProtocolObject;
    use objc2_foundation::{NSError, NSString};

    use crate::{
        CallbackBlock, MTL4BinaryFunction, MTL4NewBinaryFunctionCompletionHandler,
        MTL4NewMachineLearningPipelineStateCompletionHandler,
    };

    #[test]
    fn compilation_callbacks_forward_null_results() {
        let calls = Arc::new(Mutex::new(0));
        let binary_calls = Arc::clone(&calls);
        let binary_handler = MTL4NewBinaryFunctionCompletionHandler::new(move |function, error| {
            assert!(function.is_none());
            assert!(error.is_none());
            *binary_calls.lock().unwrap() += 1;
        });
        let machine_learning_calls = Arc::clone(&calls);
        let machine_learning_handler =
            MTL4NewMachineLearningPipelineStateCompletionHandler::new(move |pipeline, error| {
                assert!(pipeline.is_none());
                assert!(error.is_none());
                *machine_learning_calls.lock().unwrap() += 1;
            });

        binary_handler.as_block().call((core::ptr::null_mut(), core::ptr::null_mut()));
        machine_learning_handler.as_block().call((core::ptr::null_mut(), core::ptr::null_mut()));

        assert_eq!(*calls.lock().unwrap(), 2);
    }

    #[test]
    fn borrowed_callback_error_is_retained_for_the_safe_handler() {
        let received = Arc::new(Mutex::new(None));
        let received_by_handler = Arc::clone(&received);
        let handler = MTL4NewBinaryFunctionCompletionHandler::new(move |function, error| {
            assert!(function.is_none());
            *received_by_handler.lock().unwrap() = error;
        });
        let domain = NSString::from_str("mtl-rs.MTL4CompilerTests");
        let error = unsafe { NSError::errorWithDomain_code_userInfo(&domain, 27, None) };

        handler.as_block().call((
            core::ptr::null_mut::<ProtocolObject<dyn MTL4BinaryFunction>>(),
            (&*error as *const NSError).cast_mut(),
        ));

        let received = received.lock().unwrap().take().unwrap();
        assert_eq!(received.code(), 27);
        drop(received);
        assert_eq!(error.code(), 27);
    }
}
