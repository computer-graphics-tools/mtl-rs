use objc2::{Encode, Encoding, RefEncode};

use crate::{MTLAccelerationStructureInstanceOptions, MTLMotionBorderMode, MTLResourceID};

/// Motion instance descriptor with a resource handle for the instanced acceleration structure.
///
/// Availability: macOS 14.0+, iOS 17.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlindirectaccelerationstructuremotioninstancedescriptor?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTLIndirectAccelerationStructureMotionInstanceDescriptor {
    /// Instance options.
    pub options: MTLAccelerationStructureInstanceOptions,
    /// Instance mask used to ignore geometry during ray tracing.
    pub mask: u32,
    /// Used to index into intersection function tables.
    pub intersection_function_table_offset: u32,
    /// User-assigned instance ID to help identify this instance in an application-defined way.
    pub user_id: u32,
    /// Acceleration structure resource handle to use for this instance.
    pub acceleration_structure_id: MTLResourceID,
    /// The index of the first set of transforms describing one keyframe of the animation.
    ///
    /// These transforms are stored in a separate buffer and they are uniformly distributed over the time span
    /// of the motion.
    pub motion_transforms_start_index: u32,
    /// The count of motion transforms belonging to this motion, which are stored in consecutive memory
    /// addresses in the separate motion transforms buffer.
    pub motion_transforms_count: u32,
    /// Motion border mode describing what happens if the acceleration structure is sampled before
    /// [`motion_start_time`][Self::motion_start_time].
    pub motion_start_border_mode: MTLMotionBorderMode,
    /// Motion border mode describing what happens if the acceleration structure is sampled after
    /// [`motion_end_time`][Self::motion_end_time].
    pub motion_end_border_mode: MTLMotionBorderMode,
    /// Motion start time of this instance.
    pub motion_start_time: f32,
    /// Motion end time of this instance.
    pub motion_end_time: f32,
}

unsafe impl Encode for MTLIndirectAccelerationStructureMotionInstanceDescriptor {
    const ENCODING: Encoding = Encoding::Struct(
        "?",
        &[
            <MTLAccelerationStructureInstanceOptions>::ENCODING,
            <u32>::ENCODING,
            <u32>::ENCODING,
            <u32>::ENCODING,
            <MTLResourceID>::ENCODING,
            <u32>::ENCODING,
            <u32>::ENCODING,
            <MTLMotionBorderMode>::ENCODING,
            <MTLMotionBorderMode>::ENCODING,
            <f32>::ENCODING,
            <f32>::ENCODING,
        ],
    );
}

unsafe impl RefEncode for MTLIndirectAccelerationStructureMotionInstanceDescriptor {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
