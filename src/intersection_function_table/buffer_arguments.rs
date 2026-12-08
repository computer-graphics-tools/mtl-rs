use objc2::{Encode, Encoding, RefEncode};

/// Arguments for intersection function buffers.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlintersectionfunctionbufferarguments?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTLIntersectionFunctionBufferArguments {
    /// The GPU resource ID of the buffer containing intersection-function handles.
    ///
    /// Required to be aligned to 8 bytes.
    pub intersection_function_buffer: u64,
    /// The maximum range in bytes of [`intersection_function_buffer`][Self::intersection_function_buffer]
    /// that can be used for ray tracing.
    pub intersection_function_buffer_size: u64,
    /// The stride between intersection function entries in
    /// [`intersection_function_buffer`][Self::intersection_function_buffer].
    ///
    /// The stride needs to be either 0 or aligned to 8 bytes. Only the first 12 bits of this value are used by
    /// Metal.
    pub intersection_function_stride: u64,
}

unsafe impl Encode for MTLIntersectionFunctionBufferArguments {
    const ENCODING: Encoding = Encoding::Struct("?", &[u64::ENCODING, u64::ENCODING, u64::ENCODING]);
}

unsafe impl RefEncode for MTLIntersectionFunctionBufferArguments {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

#[cfg(test)]
mod tests {
    use core::mem::{align_of, size_of};

    use super::MTLIntersectionFunctionBufferArguments;

    #[test]
    fn buffer_arguments_match_the_metal_abi() {
        assert_eq!(size_of::<MTLIntersectionFunctionBufferArguments>(), 24);
        assert_eq!(align_of::<MTLIntersectionFunctionBufferArguments>(), 8);
    }
}
