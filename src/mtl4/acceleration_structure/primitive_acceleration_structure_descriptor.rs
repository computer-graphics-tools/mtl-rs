use core::ffi::c_float;

use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSObject, NSObjectProtocol};

use crate::{
    MTL4AccelerationStructureDescriptor, MTL4AccelerationStructureGeometryDescriptor,
    MTLAccelerationStructureDescriptor, MTLMotionBorderMode,
};

extern_class!(
    /// Descriptor for a primitive acceleration structure that directly references geometric shapes, such as
    /// triangles and bounding boxes.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4primitiveaccelerationstructuredescriptor?language=objc)
    #[unsafe(super(MTL4AccelerationStructureDescriptor, MTLAccelerationStructureDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4PrimitiveAccelerationStructureDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4PrimitiveAccelerationStructureDescriptor {}
);

unsafe impl CopyingHelper for MTL4PrimitiveAccelerationStructureDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4PrimitiveAccelerationStructureDescriptor {}
);

impl MTL4PrimitiveAccelerationStructureDescriptor {
    extern_methods!(
        /// Configures the behavior when the ray-tracing system samples the acceleration structure before the
        /// motion start time.
        ///
        /// Use this property to control the behavior when the ray-tracing system samples the acceleration
        /// structure at a time prior to the one you set for [`motion_start_time`][Self::motion_start_time].
        ///
        /// The default value of this property is
        /// [`MTLMotionBorderMode::CLAMP`](crate::MTLMotionBorderMode::CLAMP).
        #[unsafe(method(motionStartBorderMode))]
        #[unsafe(method_family = none)]
        pub fn motion_start_border_mode(&self) -> MTLMotionBorderMode;

        /// Sets [`motion_start_border_mode`][Self::motion_start_border_mode].
        #[unsafe(method(setMotionStartBorderMode:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_start_border_mode(
            &self,
            motion_start_border_mode: MTLMotionBorderMode,
        );

        /// Configures the motion border mode.
        ///
        /// This property controls what happens if Metal samples the acceleration structure after
        /// [`motion_end_time`][Self::motion_end_time].
        ///
        /// Its default value is [`MTLMotionBorderMode::CLAMP`](crate::MTLMotionBorderMode::CLAMP).
        #[unsafe(method(motionEndBorderMode))]
        #[unsafe(method_family = none)]
        pub fn motion_end_border_mode(&self) -> MTLMotionBorderMode;

        /// Sets [`motion_end_border_mode`][Self::motion_end_border_mode].
        #[unsafe(method(setMotionEndBorderMode:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_end_border_mode(
            &self,
            motion_end_border_mode: MTLMotionBorderMode,
        );

        /// Configures the motion start time for this geometry.
        ///
        /// The default value of this property is `0.0`.
        #[unsafe(method(motionStartTime))]
        #[unsafe(method_family = none)]
        pub fn motion_start_time(&self) -> c_float;

        /// Sets [`motion_start_time`][Self::motion_start_time].
        #[unsafe(method(setMotionStartTime:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_start_time(
            &self,
            motion_start_time: c_float,
        );

        /// Configures the motion end time for this geometry.
        ///
        /// The default value of this property is `1.0`.
        #[unsafe(method(motionEndTime))]
        #[unsafe(method_family = none)]
        pub fn motion_end_time(&self) -> c_float;

        /// Sets [`motion_end_time`][Self::motion_end_time].
        #[unsafe(method(setMotionEndTime:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_end_time(
            &self,
            motion_end_time: c_float,
        );

        /// Sets the motion keyframe count.
        ///
        /// This property's default is `1`, indicating no motion.
        #[unsafe(method(motionKeyframeCount))]
        #[unsafe(method_family = none)]
        pub fn motion_keyframe_count(&self) -> usize;

        /// Sets [`motion_keyframe_count`][Self::motion_keyframe_count].
        #[unsafe(method(setMotionKeyframeCount:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_keyframe_count(
            &self,
            motion_keyframe_count: usize,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTL4PrimitiveAccelerationStructureDescriptor {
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

impl MTL4PrimitiveAccelerationStructureDescriptor {
    /// Associates the array of geometry descriptors that comprise this primitive acceleration structure.
    ///
    /// If you enable keyframe motion by setting [`motion_keyframe_count`][Self::motion_keyframe_count]
    /// to a value greater than `1`, all geometry descriptors in this array need to be motion geometry
    /// descriptors with `motion_keyframe_count` primitive buffers, such as
    /// [`MTL4AccelerationStructureMotionTriangleGeometryDescriptor`](crate::MTL4AccelerationStructureMotionTriangleGeometryDescriptor),
    /// [`MTL4AccelerationStructureMotionBoundingBoxGeometryDescriptor`](crate::MTL4AccelerationStructureMotionBoundingBoxGeometryDescriptor)
    /// or [`MTL4AccelerationStructureMotionCurveGeometryDescriptor`](crate::MTL4AccelerationStructureMotionCurveGeometryDescriptor).
    pub fn geometry_descriptors(&self) -> Option<Box<[Retained<MTL4AccelerationStructureGeometryDescriptor>]>> {
        let arr: Option<Retained<NSArray<MTL4AccelerationStructureGeometryDescriptor>>> =
            unsafe { msg_send![self, geometryDescriptors] };
        arr.map(|a| a.to_vec().into_boxed_slice())
    }

    /// Sets [`geometry_descriptors`][Self::geometry_descriptors].
    pub fn set_geometry_descriptors(
        &self,
        geometry_descriptors: Option<&[&MTL4AccelerationStructureGeometryDescriptor]>,
    ) {
        let ns_array = geometry_descriptors.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setGeometryDescriptors: ns_array.as_deref()];
        }
    }
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTL4PrimitiveAccelerationStructureDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        usage: Option<crate::MTLAccelerationStructureUsage>,
        motion_start_border_mode: Option<MTLMotionBorderMode>,
        motion_end_border_mode: Option<MTLMotionBorderMode>,
        motion_start_time: Option<c_float>,
        motion_end_time: Option<c_float>,
        motion_keyframe_count: Option<usize>,
        geometry_descriptors: Option<&[&MTL4AccelerationStructureGeometryDescriptor]>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(usage) = usage {
            descriptor.set_usage(usage);
        }
        if let Some(motion_start_border_mode) = motion_start_border_mode {
            descriptor.set_motion_start_border_mode(motion_start_border_mode);
        }
        if let Some(motion_end_border_mode) = motion_end_border_mode {
            descriptor.set_motion_end_border_mode(motion_end_border_mode);
        }
        if let Some(motion_start_time) = motion_start_time {
            descriptor.set_motion_start_time(motion_start_time);
        }
        if let Some(motion_end_time) = motion_end_time {
            descriptor.set_motion_end_time(motion_end_time);
        }
        if let Some(motion_keyframe_count) = motion_keyframe_count {
            descriptor.set_motion_keyframe_count(motion_keyframe_count);
        }
        if let Some(geometry_descriptors) = geometry_descriptors {
            descriptor.set_geometry_descriptors(Some(geometry_descriptors));
        }
        descriptor
    }
}
