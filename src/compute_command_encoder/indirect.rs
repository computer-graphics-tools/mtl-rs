use objc2::{Encode, Encoding, RefEncode};

/// The layout of the arguments the GPU reads for
/// [`dispatch_threadgroups_indirect`](crate::MTLComputeCommandEncoder::dispatch_threadgroups_indirect).
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtldispatchthreadgroupsindirectarguments?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTLDispatchThreadgroupsIndirectArguments {
    /// The number of threadgroups in each dimension of the grid.
    pub threadgroups_per_grid: [u32; 3],
}

unsafe impl Encode for MTLDispatchThreadgroupsIndirectArguments {
    const ENCODING: Encoding = Encoding::Struct("?", &[<[u32; 3]>::ENCODING]);
}

unsafe impl RefEncode for MTLDispatchThreadgroupsIndirectArguments {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// The layout of the arguments for an indirect dispatch of an arbitrarily sized grid of threads.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtldispatchthreadsindirectarguments?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTLDispatchThreadsIndirectArguments {
    /// The number of threads in each dimension of the grid.
    pub threads_per_grid: [u32; 3],
    /// The number of threads in each dimension of a threadgroup.
    pub threads_per_threadgroup: [u32; 3],
}

unsafe impl Encode for MTLDispatchThreadsIndirectArguments {
    const ENCODING: Encoding = Encoding::Struct("?", &[<[u32; 3]>::ENCODING, <[u32; 3]>::ENCODING]);
}

unsafe impl RefEncode for MTLDispatchThreadsIndirectArguments {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// The layout of the arguments the GPU reads for
/// [`set_stage_in_region_indirect`](crate::MTLComputeCommandEncoder::set_stage_in_region_indirect).
///
/// Availability: macOS 10.14+, iOS 12.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlstageinregionindirectarguments?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTLStageInRegionIndirectArguments {
    /// The origin of the stage-in region in each dimension.
    pub stage_in_origin: [u32; 3],
    /// The size of the stage-in region in each dimension.
    pub stage_in_size: [u32; 3],
}

unsafe impl Encode for MTLStageInRegionIndirectArguments {
    const ENCODING: Encoding = Encoding::Struct("?", &[<[u32; 3]>::ENCODING, <[u32; 3]>::ENCODING]);
}

unsafe impl RefEncode for MTLStageInRegionIndirectArguments {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
