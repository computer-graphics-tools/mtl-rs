use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::{
    MTLAccelerationStructureDescriptor, MTLAccelerationStructureInstanceDescriptorType, MTLBuffer, MTLMatrixLayout,
    MTLTransformType,
};

extern_class!(
    /// Descriptor for an instance acceleration structure built with an indirected buffer of instances.
    ///
    /// Availability: macOS 14.0+, iOS 17.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlindirectinstanceaccelerationstructuredescriptor?language=objc)
    #[unsafe(super(MTLAccelerationStructureDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLIndirectInstanceAccelerationStructureDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLIndirectInstanceAccelerationStructureDescriptor {}
);

unsafe impl CopyingHelper for MTLIndirectInstanceAccelerationStructureDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLIndirectInstanceAccelerationStructureDescriptor {}
);

impl MTLIndirectInstanceAccelerationStructureDescriptor {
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

        /// Maximum number of instance descriptors.
        #[unsafe(method(maxInstanceCount))]
        #[unsafe(method_family = none)]
        pub fn max_instance_count(&self) -> usize;

        /// Sets [`max_instance_count`][Self::max_instance_count].
        #[unsafe(method(setMaxInstanceCount:))]
        #[unsafe(method_family = none)]
        pub fn set_max_instance_count(
            &self,
            max_instance_count: usize,
        );

        /// Buffer containing the instance count as a `u32` value.
        ///
        /// Value at build time must be less than or equal to
        /// [`max_instance_count`][Self::max_instance_count].
        #[unsafe(method(instanceCountBuffer))]
        #[unsafe(method_family = none)]
        pub fn instance_count_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// Sets [`instance_count_buffer`][Self::instance_count_buffer].
        #[unsafe(method(setInstanceCountBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_instance_count_buffer(
            &self,
            instance_count_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        );

        /// Offset into the instance count buffer.
        ///
        /// Must be a multiple of 4 bytes and must be aligned to the platform's buffer offset alignment.
        #[unsafe(method(instanceCountBufferOffset))]
        #[unsafe(method_family = none)]
        pub fn instance_count_buffer_offset(&self) -> usize;

        /// Sets [`instance_count_buffer_offset`][Self::instance_count_buffer_offset].
        #[unsafe(method(setInstanceCountBufferOffset:))]
        #[unsafe(method_family = none)]
        pub fn set_instance_count_buffer_offset(
            &self,
            instance_count_buffer_offset: usize,
        );

        /// Type of instance descriptor in the instance descriptor buffer.
        ///
        /// Defaults to
        /// [`MTLAccelerationStructureInstanceDescriptorType::Indirect`](crate::MTLAccelerationStructureInstanceDescriptorType::Indirect).
        /// Must be
        /// [`MTLAccelerationStructureInstanceDescriptorType::Indirect`](crate::MTLAccelerationStructureInstanceDescriptorType::Indirect)
        /// or
        /// [`MTLAccelerationStructureInstanceDescriptorType::IndirectMotion`](crate::MTLAccelerationStructureInstanceDescriptorType::IndirectMotion).
        #[unsafe(method(instanceDescriptorType))]
        #[unsafe(method_family = none)]
        pub fn instance_descriptor_type(&self) -> MTLAccelerationStructureInstanceDescriptorType;

        /// Sets [`instance_descriptor_type`][Self::instance_descriptor_type].
        #[unsafe(method(setInstanceDescriptorType:))]
        #[unsafe(method_family = none)]
        pub fn set_instance_descriptor_type(
            &self,
            instance_descriptor_type: MTLAccelerationStructureInstanceDescriptorType,
        );

        /// Buffer containing transformation information for motion.
        #[unsafe(method(motionTransformBuffer))]
        #[unsafe(method_family = none)]
        pub fn motion_transform_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// Sets [`motion_transform_buffer`][Self::motion_transform_buffer].
        #[unsafe(method(setMotionTransformBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_transform_buffer(
            &self,
            motion_transform_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        );

        /// Offset into the instance motion descriptor buffer.
        ///
        /// Must be a multiple of 64 bytes and must be aligned to the platform's buffer offset alignment.
        #[unsafe(method(motionTransformBufferOffset))]
        #[unsafe(method_family = none)]
        pub fn motion_transform_buffer_offset(&self) -> usize;

        /// Sets [`motion_transform_buffer_offset`][Self::motion_transform_buffer_offset].
        #[unsafe(method(setMotionTransformBufferOffset:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_transform_buffer_offset(
            &self,
            motion_transform_buffer_offset: usize,
        );

        /// Maximum number of motion transforms.
        #[unsafe(method(maxMotionTransformCount))]
        #[unsafe(method_family = none)]
        pub fn max_motion_transform_count(&self) -> usize;

        /// Sets [`max_motion_transform_count`][Self::max_motion_transform_count].
        #[unsafe(method(setMaxMotionTransformCount:))]
        #[unsafe(method_family = none)]
        pub fn set_max_motion_transform_count(
            &self,
            max_motion_transform_count: usize,
        );

        /// Buffer containing the motion transform count as a `u32` value.
        ///
        /// Value at build time must be less than or equal to
        /// [`max_motion_transform_count`][Self::max_motion_transform_count].
        #[unsafe(method(motionTransformCountBuffer))]
        #[unsafe(method_family = none)]
        pub fn motion_transform_count_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// Sets [`motion_transform_count_buffer`][Self::motion_transform_count_buffer].
        #[unsafe(method(setMotionTransformCountBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_transform_count_buffer(
            &self,
            motion_transform_count_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        );

        /// Offset into the motion transform count buffer.
        ///
        /// Must be a multiple of 4 bytes and must be aligned to the platform's buffer offset alignment.
        #[unsafe(method(motionTransformCountBufferOffset))]
        #[unsafe(method_family = none)]
        pub fn motion_transform_count_buffer_offset(&self) -> usize;

        /// Sets [`motion_transform_count_buffer_offset`][Self::motion_transform_count_buffer_offset].
        #[unsafe(method(setMotionTransformCountBufferOffset:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_transform_count_buffer_offset(
            &self,
            motion_transform_count_buffer_offset: usize,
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
}

/// Methods declared on superclass `NSObject`.
impl MTLIndirectInstanceAccelerationStructureDescriptor {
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
