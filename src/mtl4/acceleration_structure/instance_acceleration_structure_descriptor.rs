use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObject, NSObjectProtocol};

use crate::{
    MTL4AccelerationStructureDescriptor, MTL4BufferRange, MTLAccelerationStructureDescriptor,
    MTLAccelerationStructureInstanceDescriptorType, MTLMatrixLayout, MTLTransformType,
};

extern_class!(
    /// Descriptor for an instance acceleration structure.
    ///
    /// An instance acceleration structure references other acceleration structures, and provides the ability
    /// to "instantiate" them multiple times, each one with potentially a different transformation matrix.
    ///
    /// You specify the properties of the instances in the acceleration structure this descriptor builds by
    /// providing a buffer of structs via its
    /// [`instance_descriptor_buffer`][Self::instance_descriptor_buffer] property.
    ///
    /// Use a [`MTLResidencySet`](crate::MTLResidencySet) to mark residency of all buffers and acceleration
    /// structures this descriptor references when you build this acceleration structure.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4instanceaccelerationstructuredescriptor?language=objc)
    #[unsafe(super(MTL4AccelerationStructureDescriptor, MTLAccelerationStructureDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4InstanceAccelerationStructureDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4InstanceAccelerationStructureDescriptor {}
);

unsafe impl CopyingHelper for MTL4InstanceAccelerationStructureDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4InstanceAccelerationStructureDescriptor {}
);

impl MTL4InstanceAccelerationStructureDescriptor {
    extern_methods!(
        /// Assigns a reference to a buffer containing instance descriptors for acceleration structures to
        /// reference.
        ///
        /// This buffer conceptually represents an array of instance data. The specific format for the structs
        /// that comprise each entry depends on the value of the
        /// [`instance_descriptor_type`][Self::instance_descriptor_type] property.
        ///
        /// You are responsible for ensuring the buffer address the range contains is not zero.
        #[unsafe(method(instanceDescriptorBuffer))]
        #[unsafe(method_family = none)]
        pub fn instance_descriptor_buffer(&self) -> MTL4BufferRange;

        /// Sets [`instance_descriptor_buffer`][Self::instance_descriptor_buffer].
        #[unsafe(method(setInstanceDescriptorBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_instance_descriptor_buffer(
            &self,
            instance_descriptor_buffer: MTL4BufferRange,
        );

        /// Sets the stride, in bytes, between instance descriptors the instance descriptor buffer references.
        ///
        /// You are responsible for ensuring this stride is at least the size of the structure type
        /// corresponding to the instance descriptor type and a multiple of 4 bytes.
        ///
        /// Defaults to `0`, indicating the instance descriptors are tightly packed.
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

        /// Controls the number of instance descriptors in the instance descriptor buffer references.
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

        /// Sets the type of instance descriptor that the instance descriptor buffer references.
        ///
        /// This value determines the layout Metal expects for the structs the instance descriptor buffer
        /// contains.
        ///
        /// Defaults to
        /// [`MTLAccelerationStructureInstanceDescriptorType::Indirect`](crate::MTLAccelerationStructureInstanceDescriptorType::Indirect).
        /// Valid values for this property are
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

        /// A buffer containing transformation information for instance motion keyframes, formatted according
        /// to the motion transform type.
        ///
        /// Each instance can have a different number of keyframes that you configure via individual instance
        /// descriptors.
        ///
        /// You are responsible for ensuring the buffer address the range references is not zero when using
        /// motion instance descriptors.
        #[unsafe(method(motionTransformBuffer))]
        #[unsafe(method_family = none)]
        pub fn motion_transform_buffer(&self) -> MTL4BufferRange;

        /// Sets [`motion_transform_buffer`][Self::motion_transform_buffer].
        #[unsafe(method(setMotionTransformBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_transform_buffer(
            &self,
            motion_transform_buffer: MTL4BufferRange,
        );

        /// Controls the total number of motion transforms in the motion transform buffer.
        #[unsafe(method(motionTransformCount))]
        #[unsafe(method_family = none)]
        pub fn motion_transform_count(&self) -> usize;

        /// Sets [`motion_transform_count`][Self::motion_transform_count].
        #[unsafe(method(setMotionTransformCount:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_transform_count(
            &self,
            motion_transform_count: usize,
        );

        /// Specifies the layout for the transformation matrices in the instance descriptor buffer and the
        /// motion transformation matrix buffer.
        ///
        /// Metal interprets the value of this property as the layout for the buffers that both
        /// [`instance_descriptor_buffer`][Self::instance_descriptor_buffer] and
        /// [`motion_transform_buffer`][Self::motion_transform_buffer] reference.
        ///
        /// Defaults to [`MTLMatrixLayout::ColumnMajor`](crate::MTLMatrixLayout::ColumnMajor).
        #[unsafe(method(instanceTransformationMatrixLayout))]
        #[unsafe(method_family = none)]
        pub fn instance_transformation_matrix_layout(&self) -> MTLMatrixLayout;

        /// Sets [`instance_transformation_matrix_layout`][Self::instance_transformation_matrix_layout].
        #[unsafe(method(setInstanceTransformationMatrixLayout:))]
        #[unsafe(method_family = none)]
        pub fn set_instance_transformation_matrix_layout(
            &self,
            instance_transformation_matrix_layout: MTLMatrixLayout,
        );

        /// Controls the type of motion transforms, either as a matrix or individual components.
        ///
        /// Defaults to [`MTLTransformType::PackedFloat4x3`](crate::MTLTransformType::PackedFloat4x3). Using a
        /// [`MTLTransformType::Component`](crate::MTLTransformType::Component) allows you to represent the
        /// rotation by a quaternion (instead as of part of the matrix), allowing for correct motion
        /// interpolation.
        #[unsafe(method(motionTransformType))]
        #[unsafe(method_family = none)]
        pub fn motion_transform_type(&self) -> MTLTransformType;

        /// Sets [`motion_transform_type`][Self::motion_transform_type].
        #[unsafe(method(setMotionTransformType:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_transform_type(
            &self,
            motion_transform_type: MTLTransformType,
        );

        /// Specify the stride for motion transform.
        ///
        /// Defaults to `0`, indicating that transforms are tightly packed according to the motion transform
        /// type.
        #[unsafe(method(motionTransformStride))]
        #[unsafe(method_family = none)]
        pub fn motion_transform_stride(&self) -> usize;

        /// Sets [`motion_transform_stride`][Self::motion_transform_stride].
        #[unsafe(method(setMotionTransformStride:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_transform_stride(
            &self,
            motion_transform_stride: usize,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTL4InstanceAccelerationStructureDescriptor {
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
impl MTL4InstanceAccelerationStructureDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        usage: Option<crate::MTLAccelerationStructureUsage>,
        instance_descriptor_buffer: Option<MTL4BufferRange>,
        instance_descriptor_stride: Option<usize>,
        instance_count: Option<usize>,
        instance_descriptor_type: Option<MTLAccelerationStructureInstanceDescriptorType>,
        motion_transform_buffer: Option<MTL4BufferRange>,
        motion_transform_count: Option<usize>,
        instance_transformation_matrix_layout: Option<MTLMatrixLayout>,
        motion_transform_type: Option<MTLTransformType>,
        motion_transform_stride: Option<usize>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(usage) = usage {
            descriptor.set_usage(usage);
        }
        if let Some(instance_descriptor_buffer) = instance_descriptor_buffer {
            descriptor.set_instance_descriptor_buffer(instance_descriptor_buffer);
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
            descriptor.set_motion_transform_buffer(motion_transform_buffer);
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
        descriptor
    }
}
