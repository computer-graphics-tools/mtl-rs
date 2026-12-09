use core::ops::Range;

use objc2::{
    Message, extern_class, extern_conformance, extern_methods, extern_protocol, msg_send,
    rc::{Allocated, Retained},
    runtime::{AnyObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSNull, NSObject, NSObjectProtocol, NSString};

use crate::{util::checked_range, *};

extern_class!(
    /// Description for a machine learning pipeline state.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4machinelearningpipelinedescriptor?language=objc)
    #[unsafe(super(MTL4PipelineDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4MachineLearningPipelineDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4MachineLearningPipelineDescriptor {}
);

unsafe impl CopyingHelper for MTL4MachineLearningPipelineDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4MachineLearningPipelineDescriptor {}
);

impl MTL4MachineLearningPipelineDescriptor {
    extern_methods!(
        /// Assigns the function that the machine learning pipeline you create from this descriptor executes.
        #[unsafe(method(machineLearningFunctionDescriptor))]
        #[unsafe(method_family = none)]
        pub fn machine_learning_function_descriptor(&self) -> Option<Retained<MTL4FunctionDescriptor>>;

        /// Setter for [`machine_learning_function_descriptor`][Self::machine_learning_function_descriptor].
        ///
        /// This is [copied][objc2_foundation::NSCopying::copy] when set.
        #[unsafe(method(setMachineLearningFunctionDescriptor:))]
        #[unsafe(method_family = none)]
        pub fn set_machine_learning_function_descriptor(
            &self,
            machine_learning_function_descriptor: Option<&MTL4FunctionDescriptor>,
        );

        /// Sets the dimensions of the input tensor at `buffer_index`.
        ///
        /// When the compiled model declares the input as unranked (unknown rank), any concrete `dimensions` are
        /// accepted. Otherwise the rank of `dimensions` must equal the model's input rank, and each static (non `-1`)
        /// dimension must match. Pass `None` to leave the input's dimensions unspecified.
        #[unsafe(method(setInputDimensions:atBufferIndex:))]
        #[unsafe(method_family = none)]
        pub fn set_input_dimensions(
            &self,
            dimensions: Option<&MTLTensorExtents>,
            buffer_index: isize,
        );

        /// Resets the descriptor to its default values.
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        pub fn reset(&self);
    );

    /// Obtains the dimensions of the input tensor at `buffer_index`.
    ///
    /// Returns `None` if the dimensions are unset or unspecified.
    ///
    /// # Panics
    ///
    /// Panics if Metal returns an object that is neither [`MTLTensorExtents`] nor `NSNull`.
    pub fn input_dimensions(
        &self,
        buffer_index: isize,
    ) -> Option<Retained<MTLTensorExtents>> {
        // Metal hands back the `NSNull` placeholder stored by `set_input_dimensions_with_range`.
        let dimensions: Option<Retained<AnyObject>> =
            unsafe { msg_send![self, inputDimensionsAtBufferIndex: buffer_index] };
        let dimensions = dimensions?;
        if dimensions.downcast_ref::<NSNull>().is_some() {
            return None;
        }
        Some(dimensions.downcast().expect("inputDimensionsAtBufferIndex: returned neither MTLTensorExtents nor NSNull"))
    }

    /// Sets the dimensions of multiple input tensors on a range of buffer bindings.
    ///
    /// Use this method to specify the dimensions of multiple input tensors at a range of indices in a single call.
    /// A `None` entry leaves the dimensions of the tensor at that index unspecified.
    ///
    /// # Panics
    ///
    /// Panics if `range.len()` differs from `dimensions.len()`.
    pub fn set_input_dimensions_with_range(
        &self,
        dimensions: &[Option<&MTLTensorExtents>],
        range: Range<usize>,
    ) {
        let range = checked_range(range, dimensions.len());
        let null = NSNull::null();
        let dimensions: Vec<&AnyObject> =
            dimensions.iter().map(|extents| extents.map_or(null.as_ref(), |extents| extents.as_ref())).collect();
        let dimensions = NSArray::from_slice(&dimensions);
        unsafe {
            let _: () = msg_send![self, setInputDimensions: &*dimensions, withRange: range];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTL4MachineLearningPipelineDescriptor {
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
impl MTL4MachineLearningPipelineDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        options: Option<&MTL4PipelineOptions>,
        label: Option<&str>,
        machine_learning_function_descriptor: Option<&MTL4FunctionDescriptor>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(options) = options {
            descriptor.set_options(Some(options));
        }
        if let Some(label) = label {
            descriptor.set_label(Some(label));
        }
        if let Some(machine_learning_function_descriptor) = machine_learning_function_descriptor {
            descriptor.set_machine_learning_function_descriptor(Some(machine_learning_function_descriptor));
        }
        descriptor
    }
}

extern_class!(
    /// Represents reflection information for a machine learning pipeline state.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4machinelearningpipelinereflection?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4MachineLearningPipelineReflection;
);

// SAFETY (Send + Sync): [Apple lists this class's conformances](https://developer.apple.com/documentation/metal/mtl4machinelearningpipelinereflection):
//
// > `Sendable`
//
// This permits transferring and concurrently sharing instances of this reference type.
unsafe impl Send for MTL4MachineLearningPipelineReflection {}
unsafe impl Sync for MTL4MachineLearningPipelineReflection {}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4MachineLearningPipelineReflection {}
);

impl MTL4MachineLearningPipelineReflection {
    /// Describes every input and output of the pipeline.
    pub fn bindings(&self) -> Box<[Retained<ProtocolObject<dyn MTLBinding>>]> {
        let bindings: Retained<NSArray<ProtocolObject<dyn MTLBinding>>> = unsafe { msg_send![self, bindings] };
        bindings.to_vec().into_boxed_slice()
    }
}

/// Methods declared on superclass `NSObject`.
impl MTL4MachineLearningPipelineReflection {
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

extern_protocol!(
    /// A pipeline state that you can use with machine-learning encoder instances.
    ///
    /// See [`MTL4MachineLearningCommandEncoder`] for more information.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4machinelearningpipelinestate?language=objc)
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtl4machinelearningpipelinestate):
    ///
    /// > `protocol MTL4MachineLearningPipelineState : MTLAllocation, Sendable`
    ///
    /// `Send` and `Sync` come from [`MTLAllocation`].
    pub unsafe trait MTL4MachineLearningPipelineState: MTLAllocation + NSObjectProtocol {
        /// Returns the device the pipeline state belongs to.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// Returns reflection information for this machine learning pipeline state.
        #[unsafe(method(reflection))]
        #[unsafe(method_family = none)]
        fn reflection(&self) -> Option<Retained<MTL4MachineLearningPipelineReflection>>;

        /// Obtain the size of the heap, in bytes, this pipeline requires during the execution.
        ///
        /// Use this value to allocate a [`MTLHeap`] instance of sufficient size that you can then provide to
        /// [`MTL4MachineLearningCommandEncoder::dispatch_network`].
        ///
        /// Metal uses this heap to store intermediate data as it executes the pipeline. It is your responsibility to provide
        /// a heap at least as large as this property requests.
        #[unsafe(method(intermediatesHeapSize))]
        #[unsafe(method_family = none)]
        fn intermediates_heap_size(&self) -> usize;
    }
);

/// Rust-native accessors for [`MTL4MachineLearningPipelineState`] that convert Foundation types.
pub trait MTL4MachineLearningPipelineStateExt: MTL4MachineLearningPipelineState + Message {
    /// Queries the string that helps identify this object.
    fn label(&self) -> Option<String> {
        let s: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        s.map(|v| v.to_string())
    }
}

impl<T: MTL4MachineLearningPipelineState + Message> MTL4MachineLearningPipelineStateExt for T {}

#[cfg(test)]
mod tests {
    use crate::{MTL4MachineLearningPipelineDescriptor, MTLTensorExtents};

    #[test]
    fn set_input_dimensions_with_range_leaves_none_entries_unspecified() {
        let descriptor = MTL4MachineLearningPipelineDescriptor::new();
        let extents = MTLTensorExtents::with_values(&[2, 3]).unwrap();
        descriptor.set_input_dimensions_with_range(&[Some(&extents), None], 0..2);
        assert_eq!(descriptor.input_dimensions(0).map(|extents| extents.rank()), Some(2));
        assert!(descriptor.input_dimensions(1).is_none());
    }
}
