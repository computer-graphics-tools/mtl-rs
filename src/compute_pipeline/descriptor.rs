use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSObjectProtocol, NSString};

#[cfg(feature = "bon")]
use crate::MTLPipelineBufferDescriptor;
use crate::{
    MTLBinaryArchive, MTLContentionRelief, MTLDynamicLibrary, MTLForwardProgressUsage, MTLLinkedFunctions,
    MTLPipelineBufferDescriptorArray, MTLShaderValidation, MTLSize, MTLStageInputOutputDescriptor,
    library::MTLFunction,
};

extern_class!(
    /// Configures a compute pipeline state.
    ///
    /// Availability: macOS 10.11+, iOS 9.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlcomputepipelinedescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLComputePipelineDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLComputePipelineDescriptor {}
);

unsafe impl CopyingHelper for MTLComputePipelineDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLComputePipelineDescriptor {}
);

impl MTLComputePipelineDescriptor {
    extern_methods!(
        /// The function to use with the compute pipeline state.
        #[unsafe(method(computeFunction))]
        #[unsafe(method_family = none)]
        pub fn compute_function(&self) -> Option<Retained<ProtocolObject<dyn MTLFunction>>>;

        /// Sets [`compute_function`][Self::compute_function].
        #[unsafe(method(setComputeFunction:))]
        #[unsafe(method_family = none)]
        pub fn set_compute_function(
            &self,
            compute_function: Option<&ProtocolObject<dyn MTLFunction>>,
        );

        /// An optimization flag, set if the threadgroup size is always a multiple of the thread execution width.
        #[unsafe(method(threadGroupSizeIsMultipleOfThreadExecutionWidth))]
        #[unsafe(method_family = none)]
        pub fn thread_group_size_is_multiple_of_thread_execution_width(&self) -> bool;

        /// Sets [`thread_group_size_is_multiple_of_thread_execution_width`][Self::thread_group_size_is_multiple_of_thread_execution_width].
        #[unsafe(method(setThreadGroupSizeIsMultipleOfThreadExecutionWidth:))]
        #[unsafe(method_family = none)]
        pub fn set_thread_group_size_is_multiple_of_thread_execution_width(
            &self,
            value: bool,
        );

        /// The maximum total number of threads per threadgroup, or zero if it is not set.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(maxTotalThreadsPerThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn max_total_threads_per_threadgroup(&self) -> usize;

        /// Sets [`max_total_threads_per_threadgroup`][Self::max_total_threads_per_threadgroup].
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(setMaxTotalThreadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_max_total_threads_per_threadgroup(
            &self,
            value: usize,
        );

        /// A stage-input descriptor that fetches data from buffers.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(stageInputDescriptor))]
        #[unsafe(method_family = none)]
        pub fn stage_input_descriptor(&self) -> Option<Retained<MTLStageInputOutputDescriptor>>;

        /// Sets [`stage_input_descriptor`][Self::stage_input_descriptor]; the descriptor is copied.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(setStageInputDescriptor:))]
        #[unsafe(method_family = none)]
        pub fn set_stage_input_descriptor(
            &self,
            descriptor: Option<&MTLStageInputOutputDescriptor>,
        );

        /// Optional properties for each buffer binding used by the compute function.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(buffers))]
        #[unsafe(method_family = none)]
        pub fn buffers(&self) -> Retained<MTLPipelineBufferDescriptorArray>;

        /// Whether the pipeline is usable with indirect command buffers.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+
        #[unsafe(method(supportIndirectCommandBuffers))]
        #[unsafe(method_family = none)]
        pub fn support_indirect_command_buffers(&self) -> bool;

        /// Sets [`support_indirect_command_buffers`][Self::support_indirect_command_buffers].
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+
        #[unsafe(method(setSupportIndirectCommandBuffers:))]
        #[unsafe(method_family = none)]
        pub fn set_support_indirect_command_buffers(
            &self,
            enabled: bool,
        );

        /// The functions linked with the pipeline state and accessed from the compute function.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+
        #[unsafe(method(linkedFunctions))]
        #[unsafe(method_family = none)]
        pub fn linked_functions(&self) -> Option<Retained<MTLLinkedFunctions>>;

        /// Sets [`linked_functions`][Self::linked_functions]; the value is copied.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+
        #[unsafe(method(setLinkedFunctions:))]
        #[unsafe(method_family = none)]
        pub fn set_linked_functions(
            &self,
            linked: Option<&MTLLinkedFunctions>,
        );

        /// Whether the pipeline supports creating a new pipeline by adding binary functions.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(supportAddingBinaryFunctions))]
        #[unsafe(method_family = none)]
        pub fn support_adding_binary_functions(&self) -> bool;

        /// Sets [`support_adding_binary_functions`][Self::support_adding_binary_functions].
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(setSupportAddingBinaryFunctions:))]
        #[unsafe(method_family = none)]
        pub fn set_support_adding_binary_functions(
            &self,
            supported: bool,
        );

        /// The maximum depth of the call stack in stack frames from the kernel. Defaults to 1 additional stack
        /// frame.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(maxCallStackDepth))]
        #[unsafe(method_family = none)]
        pub fn max_call_stack_depth(&self) -> usize;

        /// Sets [`max_call_stack_depth`][Self::max_call_stack_depth].
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(setMaxCallStackDepth:))]
        #[unsafe(method_family = none)]
        pub fn set_max_call_stack_depth(
            &self,
            depth: usize,
        );

        /// Restores all compute pipeline descriptor properties to their default values.
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        pub fn reset(&self);

        /// Whether Metal Shader Validation is enabled or disabled for the pipeline.
        ///
        /// The `MTL_SHADER_VALIDATION_ENABLE_PIPELINES` and `MTL_SHADER_VALIDATION_DISABLE_PIPELINES`
        /// environment variables can override the value.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(shaderValidation))]
        #[unsafe(method_family = none)]
        pub fn shader_validation(&self) -> MTLShaderValidation;

        /// Sets [`shader_validation`][Self::shader_validation].
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(setShaderValidation:))]
        #[unsafe(method_family = none)]
        pub fn set_shader_validation(
            &self,
            value: MTLShaderValidation,
        );

        /// The required threads per threadgroup during dispatches.
        ///
        /// The `threads_per_threadgroup` argument of any dispatch must match this value if it is set. A size of
        /// 0 in every dimension disables this property.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(requiredThreadsPerThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn required_threads_per_threadgroup(&self) -> MTLSize;

        /// Sets [`required_threads_per_threadgroup`][Self::required_threads_per_threadgroup].
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setRequiredThreadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_required_threads_per_threadgroup(
            &self,
            size: MTLSize,
        );

        /// The forward progress guarantee the pipeline requires.
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        #[unsafe(method(forwardProgressUsage))]
        #[unsafe(method_family = none)]
        pub fn forward_progress_usage(&self) -> MTLForwardProgressUsage;

        /// Sets [`forward_progress_usage`][Self::forward_progress_usage].
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        #[unsafe(method(setForwardProgressUsage:))]
        #[unsafe(method_family = none)]
        pub fn set_forward_progress_usage(
            &self,
            forward_progress_usage: MTLForwardProgressUsage,
        );

        /// The contention relief mode for the pipeline.
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        #[unsafe(method(contentionRelief))]
        #[unsafe(method_family = none)]
        pub fn contention_relief(&self) -> MTLContentionRelief;

        /// Sets [`contention_relief`][Self::contention_relief].
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        #[unsafe(method(setContentionRelief:))]
        #[unsafe(method_family = none)]
        pub fn set_contention_relief(
            &self,
            contention_relief: MTLContentionRelief,
        );

        /// Whether to optimize the pipeline for persistent kernels.
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        #[unsafe(method(optimizeForPersistentKernel))]
        #[unsafe(method_family = none)]
        pub fn optimize_for_persistent_kernel(&self) -> bool;

        /// Sets [`optimize_for_persistent_kernel`][Self::optimize_for_persistent_kernel].
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        #[unsafe(method(setOptimizeForPersistentKernel:))]
        #[unsafe(method_family = none)]
        pub fn set_optimize_for_persistent_kernel(
            &self,
            optimize_for_persistent_kernel: bool,
        );
    );
}

impl MTLComputePipelineDescriptor {
    extern_methods!(
        /// Initializes an allocated descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

impl MTLComputePipelineDescriptor {
    /// The dynamic libraries used to resolve external symbols before considering symbols from dependent
    /// dynamic libraries.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+; deprecated in macOS 12.0, iOS 15.0
    #[deprecated(note = "use preloaded_libraries")]
    pub fn insert_libraries(&self) -> Option<Box<[Retained<ProtocolObject<dyn MTLDynamicLibrary>>]>> {
        let libraries: Option<Retained<NSArray<ProtocolObject<dyn MTLDynamicLibrary>>>> =
            unsafe { msg_send![self, insertLibraries] };
        libraries.map(|libraries| libraries.to_vec().into_boxed_slice())
    }

    /// Sets [`insert_libraries`][Self::insert_libraries].
    ///
    /// Availability: macOS 11.0+, iOS 14.0+; deprecated in macOS 12.0, iOS 15.0
    #[deprecated(note = "use set_preloaded_libraries")]
    pub fn set_insert_libraries(
        &self,
        libraries: Option<&[&ProtocolObject<dyn MTLDynamicLibrary>]>,
    ) {
        let libraries = libraries.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setInsertLibraries: libraries.as_deref()];
        }
    }

    /// The dynamic libraries used to resolve external symbols before considering symbols from dependent
    /// dynamic libraries.
    ///
    /// Typical workflows record dependent libraries at compile time with
    /// [`MTLCompileOptions::libraries`](crate::MTLCompileOptions::libraries) instead. This property can
    /// override symbols from dependent libraries, for experimentation or to evaluate alternative
    /// implementations. It can also provide dynamic libraries created at runtime (for example, from source)
    /// that have no stable install name to load them from the file system.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    pub fn preloaded_libraries(&self) -> Box<[Retained<ProtocolObject<dyn MTLDynamicLibrary>>]> {
        let libraries: Retained<NSArray<ProtocolObject<dyn MTLDynamicLibrary>>> =
            unsafe { msg_send![self, preloadedLibraries] };
        libraries.to_vec().into_boxed_slice()
    }

    /// Sets [`preloaded_libraries`][Self::preloaded_libraries].
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    pub fn set_preloaded_libraries(
        &self,
        libraries: &[&ProtocolObject<dyn MTLDynamicLibrary>],
    ) {
        let libraries = NSArray::from_slice(libraries);
        unsafe {
            let _: () = msg_send![self, setPreloadedLibraries: &*libraries];
        }
    }

    /// The binary archives to search for compiled code when creating the pipeline state.
    ///
    /// Archives of compiled code accelerate pipeline state creation, so that no compilation needs to happen
    /// on the fast path.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    pub fn binary_archives(&self) -> Option<Box<[Retained<ProtocolObject<dyn MTLBinaryArchive>>]>> {
        let archives: Option<Retained<NSArray<ProtocolObject<dyn MTLBinaryArchive>>>> =
            unsafe { msg_send![self, binaryArchives] };
        archives.map(|archives| archives.to_vec().into_boxed_slice())
    }

    /// Sets [`binary_archives`][Self::binary_archives].
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    pub fn set_binary_archives(
        &self,
        archives: Option<&[&ProtocolObject<dyn MTLBinaryArchive>]>,
    ) {
        let archives = archives.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setBinaryArchives: archives.as_deref()];
        }
    }

    /// A string to help identify this object.
    pub fn label(&self) -> Option<String> {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|s| s.to_string())
    }

    /// Sets [`label`][Self::label].
    pub fn set_label(
        &self,
        label: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLComputePipelineDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        compute_function: Option<&ProtocolObject<dyn MTLFunction>>,
        thread_group_size_is_multiple_of_thread_execution_width: Option<bool>,
        max_total_threads_per_threadgroup: Option<usize>,
        stage_input_descriptor: Option<&MTLStageInputOutputDescriptor>,
        support_indirect_command_buffers: Option<bool>,
        linked_functions: Option<&MTLLinkedFunctions>,
        support_adding_binary_functions: Option<bool>,
        max_call_stack_depth: Option<usize>,
        shader_validation: Option<MTLShaderValidation>,
        required_threads_per_threadgroup: Option<MTLSize>,
        forward_progress_usage: Option<MTLForwardProgressUsage>,
        contention_relief: Option<MTLContentionRelief>,
        optimize_for_persistent_kernel: Option<bool>,
        preloaded_libraries: Option<&[&ProtocolObject<dyn MTLDynamicLibrary>]>,
        binary_archives: Option<&[&ProtocolObject<dyn MTLBinaryArchive>]>,
        label: Option<&str>,
        buffers: Option<&[&MTLPipelineBufferDescriptor]>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(compute_function) = compute_function {
            descriptor.set_compute_function(Some(compute_function));
        }
        if let Some(thread_group_size_is_multiple_of_thread_execution_width) =
            thread_group_size_is_multiple_of_thread_execution_width
        {
            descriptor.set_thread_group_size_is_multiple_of_thread_execution_width(
                thread_group_size_is_multiple_of_thread_execution_width,
            );
        }
        if let Some(max_total_threads_per_threadgroup) = max_total_threads_per_threadgroup {
            descriptor.set_max_total_threads_per_threadgroup(max_total_threads_per_threadgroup);
        }
        if let Some(stage_input_descriptor) = stage_input_descriptor {
            descriptor.set_stage_input_descriptor(Some(stage_input_descriptor));
        }
        if let Some(support_indirect_command_buffers) = support_indirect_command_buffers {
            descriptor.set_support_indirect_command_buffers(support_indirect_command_buffers);
        }
        if let Some(linked_functions) = linked_functions {
            descriptor.set_linked_functions(Some(linked_functions));
        }
        if let Some(support_adding_binary_functions) = support_adding_binary_functions {
            descriptor.set_support_adding_binary_functions(support_adding_binary_functions);
        }
        if let Some(max_call_stack_depth) = max_call_stack_depth {
            descriptor.set_max_call_stack_depth(max_call_stack_depth);
        }
        if let Some(shader_validation) = shader_validation {
            descriptor.set_shader_validation(shader_validation);
        }
        if let Some(required_threads_per_threadgroup) = required_threads_per_threadgroup {
            descriptor.set_required_threads_per_threadgroup(required_threads_per_threadgroup);
        }
        if let Some(forward_progress_usage) = forward_progress_usage {
            descriptor.set_forward_progress_usage(forward_progress_usage);
        }
        if let Some(contention_relief) = contention_relief {
            descriptor.set_contention_relief(contention_relief);
        }
        if let Some(optimize_for_persistent_kernel) = optimize_for_persistent_kernel {
            descriptor.set_optimize_for_persistent_kernel(optimize_for_persistent_kernel);
        }
        if let Some(preloaded_libraries) = preloaded_libraries {
            descriptor.set_preloaded_libraries(preloaded_libraries);
        }
        if let Some(binary_archives) = binary_archives {
            descriptor.set_binary_archives(Some(binary_archives));
        }
        if let Some(label) = label {
            descriptor.set_label(Some(label));
        }
        if let Some(buffers) = buffers {
            for (index, buffer) in buffers.iter().enumerate() {
                descriptor.buffers().set(index, Some(buffer));
            }
        }
        descriptor
    }
}
