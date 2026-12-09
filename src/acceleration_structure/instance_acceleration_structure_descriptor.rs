use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSObjectProtocol};

#[cfg(feature = "bon")]
use crate::MTLAccelerationStructureUsage;
use crate::{
    MTLAccelerationStructure, MTLAccelerationStructureDescriptor, MTLAccelerationStructureInstanceDescriptorType,
    MTLBuffer, MTLMatrixLayout, MTLTransformType,
};

extern_class!(
    /// Descriptor for an instance acceleration structure.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlinstanceaccelerationstructuredescriptor?language=objc)
    #[unsafe(super(MTLAccelerationStructureDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLInstanceAccelerationStructureDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLInstanceAccelerationStructureDescriptor {}
);

unsafe impl CopyingHelper for MTLInstanceAccelerationStructureDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLInstanceAccelerationStructureDescriptor {}
);

impl MTLInstanceAccelerationStructureDescriptor {
    extern_methods!(
        /// Buffer containing instance descriptors of the type specified by the
        /// [`instance_descriptor_type`][Self::instance_descriptor_type] property.
        #[unsafe(method(instanceDescriptorBuffer))]
        #[unsafe(method_family = none)]
        pub fn instance_descriptor_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// Sets [`instance_descriptor_buffer`][Self::instance_descriptor_buffer].
        #[unsafe(method(setInstanceDescriptorBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_instance_descriptor_buffer(
            &self,
            instance_descriptor_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        );

        /// Offset into the instance descriptor buffer.
        ///
        /// Must be a multiple of 64 bytes and must be aligned to the platform's buffer offset alignment.
        #[unsafe(method(instanceDescriptorBufferOffset))]
        #[unsafe(method_family = none)]
        pub fn instance_descriptor_buffer_offset(&self) -> usize;

        /// Sets [`instance_descriptor_buffer_offset`][Self::instance_descriptor_buffer_offset].
        #[unsafe(method(setInstanceDescriptorBufferOffset:))]
        #[unsafe(method_family = none)]
        pub fn set_instance_descriptor_buffer_offset(
            &self,
            instance_descriptor_buffer_offset: usize,
        );

        /// Stride, in bytes, between instance descriptors in the instance descriptor buffer.
        ///
        /// Must be at least the size of the instance descriptor type and must be a multiple of 4 bytes.
        /// Defaults to the size of the instance descriptor type.
        #[unsafe(method(instanceDescriptorStride))]
        #[unsafe(method_family = none)]
        pub fn instance_descriptor_stride(&self) -> usize;

        /// Sets [`instance_descriptor_stride`][Self::instance_descriptor_stride].
        #[unsafe(method(setInstanceDescriptorStride:))]
        #[unsafe(method_family = none)]
        pub fn set_instance_descriptor_stride(
            &self,
            instance_descriptor_stride: usize,
        );

        /// Number of instance descriptors.
        #[unsafe(method(instanceCount))]
        #[unsafe(method_family = none)]
        pub fn instance_count(&self) -> usize;

        /// Sets [`instance_count`][Self::instance_count].
        #[unsafe(method(setInstanceCount:))]
        #[unsafe(method_family = none)]
        pub fn set_instance_count(
            &self,
            instance_count: usize,
        );

        /// Type of instance descriptor in the instance descriptor buffer.
        ///
        /// Defaults to
        /// [`MTLAccelerationStructureInstanceDescriptorType::Default`](crate::MTLAccelerationStructureInstanceDescriptorType::Default).
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(instanceDescriptorType))]
        #[unsafe(method_family = none)]
        pub fn instance_descriptor_type(&self) -> MTLAccelerationStructureInstanceDescriptorType;

        /// Sets [`instance_descriptor_type`][Self::instance_descriptor_type].
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setInstanceDescriptorType:))]
        #[unsafe(method_family = none)]
        pub fn set_instance_descriptor_type(
            &self,
            instance_descriptor_type: MTLAccelerationStructureInstanceDescriptorType,
        );

        /// Buffer containing transformation information for motion.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(motionTransformBuffer))]
        #[unsafe(method_family = none)]
        pub fn motion_transform_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// Sets [`motion_transform_buffer`][Self::motion_transform_buffer].
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setMotionTransformBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_transform_buffer(
            &self,
            motion_transform_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        );

        /// Offset into the instance motion descriptor buffer.
        ///
        /// Must be a multiple of 64 bytes and must be aligned to the platform's buffer offset alignment.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(motionTransformBufferOffset))]
        #[unsafe(method_family = none)]
        pub fn motion_transform_buffer_offset(&self) -> usize;

        /// Sets [`motion_transform_buffer_offset`][Self::motion_transform_buffer_offset].
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setMotionTransformBufferOffset:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_transform_buffer_offset(
            &self,
            motion_transform_buffer_offset: usize,
        );

        /// Number of motion transforms.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(motionTransformCount))]
        #[unsafe(method_family = none)]
        pub fn motion_transform_count(&self) -> usize;

        /// Sets [`motion_transform_count`][Self::motion_transform_count].
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setMotionTransformCount:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_transform_count(
            &self,
            motion_transform_count: usize,
        );

        /// Matrix layout of the transformation matrices in the instance descriptors in the instance
        /// descriptor buffer and the transformation matrices in the transformation matrix buffer.
        ///
        /// Defaults to [`MTLMatrixLayout::ColumnMajor`](crate::MTLMatrixLayout::ColumnMajor).
        ///
        /// Availability: macOS 15.0+, iOS 18.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(instanceTransformationMatrixLayout))]
        #[unsafe(method_family = none)]
        pub fn instance_transformation_matrix_layout(&self) -> MTLMatrixLayout;

        /// Sets [`instance_transformation_matrix_layout`][Self::instance_transformation_matrix_layout].
        ///
        /// Availability: macOS 15.0+, iOS 18.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(setInstanceTransformationMatrixLayout:))]
        #[unsafe(method_family = none)]
        pub fn set_instance_transformation_matrix_layout(
            &self,
            instance_transformation_matrix_layout: MTLMatrixLayout,
        );

        /// Type of motion transforms.
        ///
        /// Defaults to [`MTLTransformType::PackedFloat4x3`](crate::MTLTransformType::PackedFloat4x3).
        ///
        /// Availability: macOS 15.0+, iOS 18.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(motionTransformType))]
        #[unsafe(method_family = none)]
        pub fn motion_transform_type(&self) -> MTLTransformType;

        /// Sets [`motion_transform_type`][Self::motion_transform_type].
        ///
        /// Availability: macOS 15.0+, iOS 18.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(setMotionTransformType:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_transform_type(
            &self,
            motion_transform_type: MTLTransformType,
        );

        /// Motion transform stride.
        ///
        /// Defaults to 0, indicating that transforms are tightly packed according to the motion transform
        /// type.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(motionTransformStride))]
        #[unsafe(method_family = none)]
        pub fn motion_transform_stride(&self) -> usize;

        /// Sets [`motion_transform_stride`][Self::motion_transform_stride].
        ///
        /// Availability: macOS 15.0+, iOS 18.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(setMotionTransformStride:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_transform_stride(
            &self,
            motion_transform_stride: usize,
        );

        /// Creates a descriptor with default property values.
        #[unsafe(method(descriptor))]
        #[unsafe(method_family = none)]
        pub fn descriptor() -> Retained<Self>;
    );

    /// Acceleration structures to be instanced.
    pub fn instanced_acceleration_structures(
        &self
    ) -> Option<Box<[Retained<ProtocolObject<dyn MTLAccelerationStructure>>]>> {
        let structures: Option<Retained<NSArray<ProtocolObject<dyn MTLAccelerationStructure>>>> =
            unsafe { msg_send![self, instancedAccelerationStructures] };
        structures.map(|structures| structures.to_vec().into_boxed_slice())
    }

    /// Sets [`instanced_acceleration_structures`][Self::instanced_acceleration_structures].
    pub fn set_instanced_acceleration_structures(
        &self,
        instanced_acceleration_structures: Option<&[&ProtocolObject<dyn MTLAccelerationStructure>]>,
    ) {
        let structures = instanced_acceleration_structures.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setInstancedAccelerationStructures: structures.as_deref()];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTLInstanceAccelerationStructureDescriptor {
    extern_methods!(
        /// Initializes an allocated instance with default property values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates an instance with default property values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLInstanceAccelerationStructureDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        usage: Option<MTLAccelerationStructureUsage>,
        instance_descriptor_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        instance_descriptor_buffer_offset: Option<usize>,
        instance_descriptor_stride: Option<usize>,
        instance_count: Option<usize>,
        instance_descriptor_type: Option<MTLAccelerationStructureInstanceDescriptorType>,
        motion_transform_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        motion_transform_buffer_offset: Option<usize>,
        motion_transform_count: Option<usize>,
        instance_transformation_matrix_layout: Option<MTLMatrixLayout>,
        motion_transform_type: Option<MTLTransformType>,
        motion_transform_stride: Option<usize>,
        instanced_acceleration_structures: Option<&[&ProtocolObject<dyn MTLAccelerationStructure>]>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(usage) = usage {
            descriptor.set_usage(usage);
        }
        if let Some(instance_descriptor_buffer) = instance_descriptor_buffer {
            descriptor.set_instance_descriptor_buffer(Some(instance_descriptor_buffer));
        }
        if let Some(instance_descriptor_buffer_offset) = instance_descriptor_buffer_offset {
            descriptor.set_instance_descriptor_buffer_offset(instance_descriptor_buffer_offset);
        }
        if let Some(instance_descriptor_stride) = instance_descriptor_stride {
            descriptor.set_instance_descriptor_stride(instance_descriptor_stride);
        }
        if let Some(instance_count) = instance_count {
            descriptor.set_instance_count(instance_count);
        }
        if let Some(instance_descriptor_type) = instance_descriptor_type {
            descriptor.set_instance_descriptor_type(instance_descriptor_type);
        }
        if let Some(motion_transform_buffer) = motion_transform_buffer {
            descriptor.set_motion_transform_buffer(Some(motion_transform_buffer));
        }
        if let Some(motion_transform_buffer_offset) = motion_transform_buffer_offset {
            descriptor.set_motion_transform_buffer_offset(motion_transform_buffer_offset);
        }
        if let Some(motion_transform_count) = motion_transform_count {
            descriptor.set_motion_transform_count(motion_transform_count);
        }
        if let Some(instance_transformation_matrix_layout) = instance_transformation_matrix_layout {
            descriptor.set_instance_transformation_matrix_layout(instance_transformation_matrix_layout);
        }
        if let Some(motion_transform_type) = motion_transform_type {
            descriptor.set_motion_transform_type(motion_transform_type);
        }
        if let Some(motion_transform_stride) = motion_transform_stride {
            descriptor.set_motion_transform_stride(motion_transform_stride);
        }
        if let Some(instanced_acceleration_structures) = instanced_acceleration_structures {
            descriptor.set_instanced_acceleration_structures(Some(instanced_acceleration_structures));
        }
        descriptor
    }
}
