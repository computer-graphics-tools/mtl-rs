use objc2::{Encode, Encoding, RefEncode};

/// The resolved sample layout of [`MTLCommonCounterSet::Timestamp`](crate::MTLCommonCounterSet::Timestamp).
///
/// Availability: macOS 10.15+, iOS 14.0+
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTLCounterResultTimestamp {
    /// The GPU time when the sample was taken.
    pub timestamp: u64,
}

unsafe impl Encode for MTLCounterResultTimestamp {
    const ENCODING: Encoding = Encoding::Struct("?", &[<u64>::ENCODING]);
}

unsafe impl RefEncode for MTLCounterResultTimestamp {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// The resolved sample layout of
/// [`MTLCommonCounterSet::StageUtilization`](crate::MTLCommonCounterSet::StageUtilization).
///
/// Availability: macOS 10.15+, iOS 14.0+
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTLCounterResultStageUtilization {
    /// The total number of cycles.
    pub total_cycles: u64,
    /// The number of cycles the vertex shader was running.
    pub vertex_cycles: u64,
    /// The number of cycles spent in the tessellator.
    pub tessellation_cycles: u64,
    /// The number of cycles the post-tessellation vertex shader was running.
    pub post_tessellation_vertex_cycles: u64,
    /// The number of cycles the fragment shader was running.
    pub fragment_cycles: u64,
    /// The number of cycles spent writing to the render targets.
    pub render_target_cycles: u64,
}

unsafe impl Encode for MTLCounterResultStageUtilization {
    const ENCODING: Encoding = Encoding::Struct(
        "?",
        &[<u64>::ENCODING, <u64>::ENCODING, <u64>::ENCODING, <u64>::ENCODING, <u64>::ENCODING, <u64>::ENCODING],
    );
}

unsafe impl RefEncode for MTLCounterResultStageUtilization {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// The resolved sample layout of [`MTLCommonCounterSet::Statistic`](crate::MTLCommonCounterSet::Statistic).
///
/// Availability: macOS 10.15+, iOS 14.0+
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTLCounterResultStatistic {
    /// The number of patches input to the tessellator.
    pub tessellation_input_patches: u64,
    /// The number of times the vertex shader was invoked.
    pub vertex_invocations: u64,
    /// The number of times the post-tessellation vertex shader was invoked.
    pub post_tessellation_vertex_invocations: u64,
    /// The number of primitives passed to the clipper.
    pub clipper_invocations: u64,
    /// The number of primitives output from the clipper.
    pub clipper_primitives_out: u64,
    /// The number of times the fragment shader was invoked.
    pub fragment_invocations: u64,
    /// The number of fragments that passed depth, stencil, and scissor tests.
    pub fragments_passed: u64,
    /// The number of times the compute kernel was invoked.
    pub compute_kernel_invocations: u64,
}

unsafe impl Encode for MTLCounterResultStatistic {
    const ENCODING: Encoding = Encoding::Struct(
        "?",
        &[
            <u64>::ENCODING,
            <u64>::ENCODING,
            <u64>::ENCODING,
            <u64>::ENCODING,
            <u64>::ENCODING,
            <u64>::ENCODING,
            <u64>::ENCODING,
            <u64>::ENCODING,
        ],
    );
}

unsafe impl RefEncode for MTLCounterResultStatistic {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
