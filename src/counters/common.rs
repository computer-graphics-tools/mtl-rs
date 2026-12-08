use objc2_foundation::NSString;

use crate::util::weak_symbol;

/// A common counter that, when present, is expected to have a similar meaning across implementations.
///
/// Availability: macOS 10.15+, iOS 14.0+
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MTLCommonCounter {
    /// The GPU time when the sample is taken.
    Timestamp,
    /// The number of patches input to the tessellator.
    TessellationInputPatches,
    /// The number of times the vertex shader was invoked.
    VertexInvocations,
    /// The number of times the post-tessellation vertex shader was invoked.
    PostTessellationVertexInvocations,
    /// The number of primitives passed to the clipper.
    ClipperInvocations,
    /// The number of primitives output from the clipper.
    ClipperPrimitivesOut,
    /// The number of times the fragment shader was invoked.
    FragmentInvocations,
    /// The number of fragments that passed depth, stencil, and scissor tests.
    FragmentsPassed,
    /// The number of times the compute kernel was invoked.
    ComputeKernelInvocations,
    /// The total number of cycles.
    TotalCycles,
    /// The number of cycles the vertex shader was running.
    VertexCycles,
    /// The number of cycles spent in the tessellator.
    TessellationCycles,
    /// The number of cycles the post-tessellation vertex shader was running.
    PostTessellationVertexCycles,
    /// The number of cycles the fragment shader was running.
    FragmentCycles,
    /// The number of cycles spent writing to the render targets.
    RenderTargetWriteCycles,
}

impl MTLCommonCounter {
    /// Returns Metal's name string for this counter, as reported by
    /// [`MTLCounterExt::name`](crate::MTLCounterExt::name), or `None` when the running OS predates it.
    pub fn name(self) -> Option<String> {
        let symbol = match self {
            Self::Timestamp => c"MTLCommonCounterTimestamp",
            Self::TessellationInputPatches => c"MTLCommonCounterTessellationInputPatches",
            Self::VertexInvocations => c"MTLCommonCounterVertexInvocations",
            Self::PostTessellationVertexInvocations => c"MTLCommonCounterPostTessellationVertexInvocations",
            Self::ClipperInvocations => c"MTLCommonCounterClipperInvocations",
            Self::ClipperPrimitivesOut => c"MTLCommonCounterClipperPrimitivesOut",
            Self::FragmentInvocations => c"MTLCommonCounterFragmentInvocations",
            Self::FragmentsPassed => c"MTLCommonCounterFragmentsPassed",
            Self::ComputeKernelInvocations => c"MTLCommonCounterComputeKernelInvocations",
            Self::TotalCycles => c"MTLCommonCounterTotalCycles",
            Self::VertexCycles => c"MTLCommonCounterVertexCycles",
            Self::TessellationCycles => c"MTLCommonCounterTessellationCycles",
            Self::PostTessellationVertexCycles => c"MTLCommonCounterPostTessellationVertexCycles",
            Self::FragmentCycles => c"MTLCommonCounterFragmentCycles",
            Self::RenderTargetWriteCycles => c"MTLCommonCounterRenderTargetWriteCycles",
        };
        unsafe { weak_symbol::<&&NSString>(symbol) }.map(|name| name.to_string())
    }
}

/// A common counter set name.
///
/// Each common counter set has a defined result structure type. Implementations may omit some of
/// the counters from these sets.
///
/// Availability: macOS 10.15+, iOS 14.0+
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MTLCommonCounterSet {
    /// A counter set containing only the timestamp; see [`MTLCounterResultTimestamp`](crate::MTLCounterResultTimestamp).
    Timestamp,
    /// A counter set containing utilization per stage; see
    /// [`MTLCounterResultStageUtilization`](crate::MTLCounterResultStageUtilization).
    StageUtilization,
    /// A counter set containing various statistics; see
    /// [`MTLCounterResultStatistic`](crate::MTLCounterResultStatistic).
    Statistic,
}

impl MTLCommonCounterSet {
    /// Returns Metal's name string for this counter set, as reported by
    /// [`MTLCounterSetExt::name`](crate::MTLCounterSetExt::name), or `None` when the running OS
    /// predates it.
    pub fn name(self) -> Option<String> {
        let symbol = match self {
            Self::Timestamp => c"MTLCommonCounterSetTimestamp",
            Self::StageUtilization => c"MTLCommonCounterSetStageUtilization",
            Self::Statistic => c"MTLCommonCounterSetStatistic",
        };
        unsafe { weak_symbol::<&&NSString>(symbol) }.map(|name| name.to_string())
    }
}
