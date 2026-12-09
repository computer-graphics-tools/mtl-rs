use core::ffi::c_float;

use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSObjectProtocol};

#[cfg(feature = "bon")]
use crate::MTLAccelerationStructureUsage;
use crate::{MTLAccelerationStructureDescriptor, MTLAccelerationStructureGeometryDescriptor, MTLMotionBorderMode};

extern_class!(
    /// Descriptor for a primitive acceleration structure.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlprimitiveaccelerationstructuredescriptor?language=objc)
    #[unsafe(super(MTLAccelerationStructureDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLPrimitiveAccelerationStructureDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLPrimitiveAccelerationStructureDescriptor {}
);

unsafe impl CopyingHelper for MTLPrimitiveAccelerationStructureDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLPrimitiveAccelerationStructureDescriptor {}
);

impl MTLPrimitiveAccelerationStructureDescriptor {
    extern_methods!(
        /// Motion border mode describing what happens if the acceleration structure is sampled before
        /// [`motion_start_time`][Self::motion_start_time].
        ///
        /// Defaults to [`MTLMotionBorderMode::CLAMP`].
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(motionStartBorderMode))]
        #[unsafe(method_family = none)]
        pub fn motion_start_border_mode(&self) -> MTLMotionBorderMode;

        /// Sets [`motion_start_border_mode`][Self::motion_start_border_mode].
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setMotionStartBorderMode:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_start_border_mode(
            &self,
            motion_start_border_mode: MTLMotionBorderMode,
        );

        /// Motion border mode describing what happens if the acceleration structure is sampled after
        /// [`motion_end_time`][Self::motion_end_time].
        ///
        /// Defaults to [`MTLMotionBorderMode::CLAMP`].
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(motionEndBorderMode))]
        #[unsafe(method_family = none)]
        pub fn motion_end_border_mode(&self) -> MTLMotionBorderMode;

        /// Sets [`motion_end_border_mode`][Self::motion_end_border_mode].
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setMotionEndBorderMode:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_end_border_mode(
            &self,
            motion_end_border_mode: MTLMotionBorderMode,
        );

        /// Motion start time of this geometry.
        ///
        /// Defaults to `0.0`.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(motionStartTime))]
        #[unsafe(method_family = none)]
        pub fn motion_start_time(&self) -> c_float;

        /// Sets [`motion_start_time`][Self::motion_start_time].
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setMotionStartTime:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_start_time(
            &self,
            motion_start_time: c_float,
        );

        /// Motion end time of this geometry.
        ///
        /// Defaults to `1.0`.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(motionEndTime))]
        #[unsafe(method_family = none)]
        pub fn motion_end_time(&self) -> c_float;

        /// Sets [`motion_end_time`][Self::motion_end_time].
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setMotionEndTime:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_end_time(
            &self,
            motion_end_time: c_float,
        );

        /// Motion keyframe count.
        ///
        /// Defaults to 1, which means no motion.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(motionKeyframeCount))]
        #[unsafe(method_family = none)]
        pub fn motion_keyframe_count(&self) -> usize;

        /// Sets [`motion_keyframe_count`][Self::motion_keyframe_count].
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setMotionKeyframeCount:))]
        #[unsafe(method_family = none)]
        pub fn set_motion_keyframe_count(
            &self,
            motion_keyframe_count: usize,
        );

        /// Creates a descriptor with default property values.
        #[unsafe(method(descriptor))]
        #[unsafe(method_family = none)]
        pub fn descriptor() -> Retained<Self>;
    );

    /// Array of geometry descriptors.
    ///
    /// If [`motion_keyframe_count`][Self::motion_keyframe_count] is greater than one, all geometry
    /// descriptors must be motion versions and have `motion_keyframe_count` primitive buffers.
    pub fn geometry_descriptors(&self) -> Option<Box<[Retained<MTLAccelerationStructureGeometryDescriptor>]>> {
        let descriptors: Option<Retained<NSArray<MTLAccelerationStructureGeometryDescriptor>>> =
            unsafe { msg_send![self, geometryDescriptors] };
        descriptors.map(|descriptors| descriptors.to_vec().into_boxed_slice())
    }

    /// Sets [`geometry_descriptors`][Self::geometry_descriptors].
    pub fn set_geometry_descriptors(
        &self,
        geometry_descriptors: Option<&[&MTLAccelerationStructureGeometryDescriptor]>,
    ) {
        let descriptors = geometry_descriptors.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setGeometryDescriptors: descriptors.as_deref()];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTLPrimitiveAccelerationStructureDescriptor {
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
impl MTLPrimitiveAccelerationStructureDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        usage: Option<MTLAccelerationStructureUsage>,
        motion_start_border_mode: Option<MTLMotionBorderMode>,
        motion_end_border_mode: Option<MTLMotionBorderMode>,
        motion_start_time: Option<c_float>,
        motion_end_time: Option<c_float>,
        motion_keyframe_count: Option<usize>,
        geometry_descriptors: Option<&[&MTLAccelerationStructureGeometryDescriptor]>,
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
