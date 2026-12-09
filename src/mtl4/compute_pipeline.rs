use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObject, NSObjectProtocol};

use crate::*;

extern_class!(
    /// Describes a compute pipeline state.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4computepipelinedescriptor?language=objc)
    #[unsafe(super(MTL4PipelineDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4ComputePipelineDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4ComputePipelineDescriptor {}
);

unsafe impl CopyingHelper for MTL4ComputePipelineDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4ComputePipelineDescriptor {}
);

impl MTL4ComputePipelineDescriptor {
    extern_methods!(
        /// A descriptor representing the compute pipeline's function.
        ///
        /// You don't assign instances of [`MTL4FunctionDescriptor`] to this property directly, instead
        /// assign an instance of one of its subclasses, such as [`MTL4LibraryFunctionDescriptor`], which
        /// represents a function from a Metal library.
        #[unsafe(method(computeFunctionDescriptor))]
        #[unsafe(method_family = none)]
        pub fn compute_function_descriptor(&self) -> Option<Retained<MTL4FunctionDescriptor>>;

        /// Setter for [`compute_function_descriptor`][Self::compute_function_descriptor].
        ///
        /// This is [copied][objc2_foundation::NSCopying::copy] when set.
        #[unsafe(method(setComputeFunctionDescriptor:))]
        #[unsafe(method_family = none)]
        pub fn set_compute_function_descriptor(
            &self,
            compute_function_descriptor: Option<&MTL4FunctionDescriptor>,
        );

        /// A boolean value indicating whether each dimension of the threadgroup size is a multiple of its
        /// corresponding thread execution width.
        #[unsafe(method(threadGroupSizeIsMultipleOfThreadExecutionWidth))]
        #[unsafe(method_family = none)]
        pub fn thread_group_size_is_multiple_of_thread_execution_width(&self) -> bool;

        /// Setter for [`thread_group_size_is_multiple_of_thread_execution_width`][Self::thread_group_size_is_multiple_of_thread_execution_width].
        #[unsafe(method(setThreadGroupSizeIsMultipleOfThreadExecutionWidth:))]
        #[unsafe(method_family = none)]
        pub fn set_thread_group_size_is_multiple_of_thread_execution_width(
            &self,
            thread_group_size_is_multiple_of_thread_execution_width: bool,
        );

        /// The maximum total number of threads that Metal can execute in a single threadgroup for the
        /// compute function.
        #[unsafe(method(maxTotalThreadsPerThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn max_total_threads_per_threadgroup(&self) -> usize;

        /// Setter for [`max_total_threads_per_threadgroup`][Self::max_total_threads_per_threadgroup].
        #[unsafe(method(setMaxTotalThreadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_max_total_threads_per_threadgroup(
            &self,
            max_total_threads_per_threadgroup: usize,
        );

        /// The required number of threads per threadgroup for compute dispatches.
        ///
        /// When you set this value, you are responsible for ensuring that the `threads_per_threadgroup` argument of any compute
        /// dispatch matches it.
        ///
        /// Setting this property is optional, except in cases where the pipeline uses *CooperativeTensors*.
        ///
        /// This property's default value is `0`, which disables its effect.
        #[unsafe(method(requiredThreadsPerThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn required_threads_per_threadgroup(&self) -> MTLSize;

        /// Setter for [`required_threads_per_threadgroup`][Self::required_threads_per_threadgroup].
        #[unsafe(method(setRequiredThreadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_required_threads_per_threadgroup(
            &self,
            required_threads_per_threadgroup: MTLSize,
        );

        /// A boolean value indicating whether the compute pipeline supports linking binary functions.
        #[unsafe(method(supportBinaryLinking))]
        #[unsafe(method_family = none)]
        pub fn support_binary_linking(&self) -> bool;

        /// Setter for [`support_binary_linking`][Self::support_binary_linking].
        #[unsafe(method(setSupportBinaryLinking:))]
        #[unsafe(method_family = none)]
        pub fn set_support_binary_linking(
            &self,
            support_binary_linking: bool,
        );

        /// An object that contains information about functions to link to the compute pipeline.
        #[unsafe(method(staticLinkingDescriptor))]
        #[unsafe(method_family = none)]
        pub fn static_linking_descriptor(&self) -> Option<Retained<MTL4StaticLinkingDescriptor>>;

        /// Setter for [`static_linking_descriptor`][Self::static_linking_descriptor].
        ///
        /// This is [copied][objc2_foundation::NSCopying::copy] when set.
        #[unsafe(method(setStaticLinkingDescriptor:))]
        #[unsafe(method_family = none)]
        pub fn set_static_linking_descriptor(
            &self,
            static_linking_descriptor: Option<&MTL4StaticLinkingDescriptor>,
        );

        /// A value indicating whether the pipeline supports Metal indirect command buffers.
        #[unsafe(method(supportIndirectCommandBuffers))]
        #[unsafe(method_family = none)]
        pub fn support_indirect_command_buffers(&self) -> MTL4IndirectCommandBufferSupportState;

        /// Setter for [`support_indirect_command_buffers`][Self::support_indirect_command_buffers].
        #[unsafe(method(setSupportIndirectCommandBuffers:))]
        #[unsafe(method_family = none)]
        pub fn set_support_indirect_command_buffers(
            &self,
            support_indirect_command_buffers: MTL4IndirectCommandBufferSupportState,
        );

        /// The forward progress guarantee, as an [`MTLForwardProgressUsage`], that the pipeline requires.
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        #[unsafe(method(forwardProgressUsage))]
        #[unsafe(method_family = none)]
        pub fn forward_progress_usage(&self) -> MTLForwardProgressUsage;

        /// Setter for [`forward_progress_usage`][Self::forward_progress_usage].
        #[unsafe(method(setForwardProgressUsage:))]
        #[unsafe(method_family = none)]
        pub fn set_forward_progress_usage(
            &self,
            forward_progress_usage: MTLForwardProgressUsage,
        );

        /// The contention relief mode ([`MTLContentionRelief`]) for the pipeline.
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        #[unsafe(method(contentionRelief))]
        #[unsafe(method_family = none)]
        pub fn contention_relief(&self) -> MTLContentionRelief;

        /// Setter for [`contention_relief`][Self::contention_relief].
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

        /// Setter for [`optimize_for_persistent_kernel`][Self::optimize_for_persistent_kernel].
        #[unsafe(method(setOptimizeForPersistentKernel:))]
        #[unsafe(method_family = none)]
        pub fn set_optimize_for_persistent_kernel(
            &self,
            optimize_for_persistent_kernel: bool,
        );

        /// Resets the descriptor to its default values.
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        pub fn reset(&self);
    );
}

/// Methods declared on superclass `NSObject`.
impl MTL4ComputePipelineDescriptor {
    extern_methods!(
        /// Initializes a newly allocated instance with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates an instance with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTL4ComputePipelineDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        options: Option<&MTL4PipelineOptions>,
        label: Option<&str>,
        compute_function_descriptor: Option<&MTL4FunctionDescriptor>,
        thread_group_size_is_multiple_of_thread_execution_width: Option<bool>,
        max_total_threads_per_threadgroup: Option<usize>,
        required_threads_per_threadgroup: Option<MTLSize>,
        support_binary_linking: Option<bool>,
        static_linking_descriptor: Option<&MTL4StaticLinkingDescriptor>,
        support_indirect_command_buffers: Option<MTL4IndirectCommandBufferSupportState>,
        forward_progress_usage: Option<MTLForwardProgressUsage>,
        contention_relief: Option<MTLContentionRelief>,
        optimize_for_persistent_kernel: Option<bool>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(options) = options {
            descriptor.set_options(Some(options));
        }
        if let Some(label) = label {
            descriptor.set_label(Some(label));
        }
        if let Some(compute_function_descriptor) = compute_function_descriptor {
            descriptor.set_compute_function_descriptor(Some(compute_function_descriptor));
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
        if let Some(required_threads_per_threadgroup) = required_threads_per_threadgroup {
            descriptor.set_required_threads_per_threadgroup(required_threads_per_threadgroup);
        }
        if let Some(support_binary_linking) = support_binary_linking {
            descriptor.set_support_binary_linking(support_binary_linking);
        }
        if let Some(static_linking_descriptor) = static_linking_descriptor {
            descriptor.set_static_linking_descriptor(Some(static_linking_descriptor));
        }
        if let Some(support_indirect_command_buffers) = support_indirect_command_buffers {
            descriptor.set_support_indirect_command_buffers(support_indirect_command_buffers);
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
        descriptor
    }
}
