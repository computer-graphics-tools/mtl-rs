use bitflags::bitflags;
use objc2::{Encode, Encoding, RefEncode};

bitflags! {
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
    /// The contexts in which you can use a tensor.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltensorusage?language=objc)
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub struct MTLTensorUsage: usize {
        /// A tensor context that applies to compute encoders.
        ///
        /// You can use tensors with this context in [`MTL4ComputeCommandEncoder`](crate::MTL4ComputeCommandEncoder)
        /// or [`MTLComputeCommandEncoder`](crate::MTLComputeCommandEncoder) instances.
        const COMPUTE = 1 << 0;
        /// A tensor context that applies to render encoders.
        ///
        /// You can use tensors with this context in [`MTL4RenderCommandEncoder`](crate::MTL4RenderCommandEncoder)
        /// or [`MTLRenderCommandEncoder`](crate::MTLRenderCommandEncoder) instances.
        const RENDER  = 1 << 1;
        /// A tensor context that applies to machine learning encoders.
        ///
        /// You can use tensors with this context in
        /// [`MTL4MachineLearningCommandEncoder`](crate::MTL4MachineLearningCommandEncoder) instances.
        const MACHINE_LEARNING = 1 << 2;
    }
}

unsafe impl Encode for MTLTensorUsage {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLTensorUsage {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
