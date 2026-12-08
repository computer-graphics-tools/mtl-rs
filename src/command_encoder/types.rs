use objc2::{Encode, Encoding, RefEncode};

/// Describes how a resource will be used by a shader through an argument buffer.
///
/// Availability: macOS 10.13+, iOS 11.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlresourceusage?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLResourceUsage(pub usize);
bitflags::bitflags! {
    impl MTLResourceUsage: usize {
        /// The shader reads the resource.
        const Read = 1<<0;
        /// The shader writes the resource.
        const Write = 1<<1;
        /// The shader samples the resource.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+; deprecated in macOS 13.0, iOS 16.0
        #[deprecated(note = "use MTLResourceUsage::Read")]
        const Sample = 1<<2;
    }
}

unsafe impl Encode for MTLResourceUsage {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLResourceUsage {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// Describes the types of resources that a barrier operates on.
///
/// Availability: macOS 10.14+, iOS 12.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlbarrierscope?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLBarrierScope(pub usize);
bitflags::bitflags! {
    impl MTLBarrierScope: usize {
        /// The barrier applies to buffers.
        const Buffers = 1<<0;
        /// The barrier applies to textures.
        const Textures = 1<<1;
        /// The barrier applies to render targets.
        ///
        /// Availability: macOS 10.14+, Mac Catalyst 13.0+; unavailable on iOS
        #[cfg(any(target_os = "macos", target_abi = "macabi"))]
        const RenderTargets = 1<<2;
    }
}

unsafe impl Encode for MTLBarrierScope {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLBarrierScope {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// Describes stages of GPU work.
///
/// All commands you encode into command buffers relate to one or more shader stages; for example, a
/// compute dispatch command from a compute command encoder relates to [`MTLStages::Dispatch`].
///
/// Use these stages to issue barriers between shader stages to ensure Metal correctly synchronizes
/// GPU commands.
///
/// Availability: macOS 26.0+, iOS 26.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlstages?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLStages(pub usize);
bitflags::bitflags! {
    impl MTLStages: usize {
        /// All vertex shader stage work in a render pass.
        const Vertex = 1<<0;
        /// All fragment shader stage work in a render pass.
        const Fragment = 1<<1;
        /// All tile shading stage work in a render pass.
        const Tile = 1<<2;
        /// All object shader stage work in a render pass.
        const Object = 1<<3;
        /// All mesh shader stage work in a render pass.
        const Mesh = 1<<4;
        /// All sparse and placement sparse resource mapping updates.
        const ResourceState = 1<<26;
        /// All compute dispatches in a compute pass.
        const Dispatch = 1<<27;
        /// All blit operations in a pass.
        const Blit = 1<<28;
        /// All acceleration structure operations.
        const AccelerationStructure = 1<<29;
        /// All machine learning network dispatch operations.
        const MachineLearning = 1<<30;
        /// All stages of GPU work.
        const All = isize::MAX as usize;
    }
}

unsafe impl Encode for MTLStages {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLStages {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
