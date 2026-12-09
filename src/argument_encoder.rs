use core::{ffi::c_void, ops::Range};

use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSString};

use crate::{
    MTLAccelerationStructure, MTLBuffer, MTLComputePipelineState, MTLDepthStencilState, MTLDevice,
    MTLIndirectCommandBuffer, MTLIntersectionFunctionTable, MTLRenderPipelineState, MTLSamplerState, MTLTexture,
    MTLVisibleFunctionTable,
    util::{associated_object, checked_range, opt_ref_slice_as_ptr, retain_associated},
};

/// The attribute stride to pass for binding points that do not use dynamic strides.
///
/// When calling functions with an `attribute_stride` parameter on a render or compute command
/// encoder, provide this value for binding points that are either not part of the set of
/// [`MTLBufferLayoutDescriptor`](crate::MTLBufferLayoutDescriptor)s, or whose stride in the
/// descriptor is not [`MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC`](crate::MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC).
///
/// Availability: macOS 14.0+, iOS 17.0+
pub const MTL_ATTRIBUTE_STRIDE_STATIC: usize = usize::MAX;

extern_protocol!(
    /// Encodes buffer, texture, sampler, and constant data into a buffer.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlargumentencoder?language=objc)
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    ///
    /// # Safety
    ///
    /// Implementors must be Objective-C objects that conform to the
    /// `MTLArgumentEncoder` protocol.
    pub unsafe trait MTLArgumentEncoder: NSObjectProtocol {
        /// The device this argument encoder was created against.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// The number of bytes required to store the encoded resource bindings.
        #[unsafe(method(encodedLength))]
        #[unsafe(method_family = none)]
        fn encoded_length(&self) -> usize;

        /// The alignment in bytes required to store the encoded resource bindings.
        #[unsafe(method(alignment))]
        #[unsafe(method_family = none)]
        fn alignment(&self) -> usize;

        /// Returns a new argument encoder for the argument buffer associated with the given index.
        ///
        /// Returns `None` if the resource at `index` is not an argument buffer.
        #[unsafe(method(newArgumentEncoderForBufferAtIndex:))]
        #[unsafe(method_family = new)]
        fn new_argument_encoder_for_buffer(
            &self,
            index: usize,
        ) -> Option<Retained<ProtocolObject<dyn MTLArgumentEncoder>>>;
    }
);

/// Key under which an encoder retains its argument buffer.
static ARGUMENT_BUFFER_KEY: u8 = 0;

/// Panics unless `encoder` may write its encoded arguments into `buffer` at `offset` on the CPU.
fn assert_argument_buffer_fits(
    encoder: &(impl MTLArgumentEncoder + Message),
    buffer: &ProtocolObject<dyn MTLBuffer>,
    offset: usize,
) {
    let (length, alignment) = (encoder.encoded_length(), encoder.alignment());
    assert!(!buffer.contents().is_null(), "argument buffer must be CPU-accessible");
    assert!(offset.is_multiple_of(alignment), "offset {offset} is not a multiple of the {alignment}-byte alignment");
    assert!(
        offset.checked_add(length).is_some_and(|end| end <= buffer.length()),
        "{length} encoded bytes at offset {offset} overflow the {}-byte argument buffer",
        buffer.length()
    );
}

/// Panics unless `encoder` has an argument buffer to encode into.
fn assert_argument_buffer_set(encoder: &(impl MTLArgumentEncoder + Message)) {
    assert!(
        !associated_object(encoder, &ARGUMENT_BUFFER_KEY).is_null(),
        "set an argument buffer before encoding arguments"
    );
}

/// Encoding methods and Rust-native accessors for [`MTLArgumentEncoder`].
///
/// Every method that encodes into or points into the argument buffer panics until
/// [`set_argument_buffer`](Self::set_argument_buffer) or
/// [`set_argument_buffer_with_array_element`](Self::set_argument_buffer_with_array_element) sets one,
/// because Metal would write through a null base address.
pub trait MTLArgumentEncoderExt: MTLArgumentEncoder + Message {
    /// A string to help identify this object.
    fn label(&self) -> Option<String>
    where
        Self: Sized,
    {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }

    /// Sets the optional label, copying it into the encoder.
    fn set_label(
        &self,
        label: Option<&str>,
    ) where
        Self: Sized,
    {
        let label = label.map(NSString::from_str);
        unsafe {
            let _: () = msg_send![self, setLabel: label.as_deref()];
        }
    }

    /// Sets the destination buffer and offset at which the arguments will be encoded.
    ///
    /// The encoder retains `argument_buffer`, because later encoding calls write into it.
    ///
    /// # Panics
    ///
    /// Panics unless `argument_buffer` is CPU-accessible, `offset` is a multiple of
    /// [`alignment`](MTLArgumentEncoder::alignment), and
    /// [`encoded_length`](MTLArgumentEncoder::encoded_length) bytes fit in it from `offset`.
    fn set_argument_buffer(
        &self,
        argument_buffer: &ProtocolObject<dyn MTLBuffer>,
        offset: usize,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_fits(self, argument_buffer, offset);
        retain_associated(self, &ARGUMENT_BUFFER_KEY, Some(argument_buffer));
        unsafe {
            let _: () = msg_send![self, setArgumentBuffer: argument_buffer, offset: offset];
        }
    }

    /// Sets the destination buffer, starting offset, and element of an argument buffer array that
    /// arguments will be encoded into.
    ///
    /// The encoder retains `argument_buffer`, because later encoding calls write into it.
    ///
    /// # Panics
    ///
    /// Panics unless `argument_buffer` is CPU-accessible, `start_offset` is a multiple of
    /// [`alignment`](MTLArgumentEncoder::alignment), and element `array_element` fits in it.
    fn set_argument_buffer_with_array_element(
        &self,
        argument_buffer: &ProtocolObject<dyn MTLBuffer>,
        start_offset: usize,
        array_element: usize,
    ) where
        Self: Sized,
    {
        // The stride is a multiple of the alignment, so element offsets keep the start's alignment.
        let stride = self.encoded_length().next_multiple_of(self.alignment());
        let offset = array_element
            .checked_mul(stride)
            .and_then(|element_offset| element_offset.checked_add(start_offset))
            .expect("argument buffer element offset overflows usize");
        assert_argument_buffer_fits(self, argument_buffer, offset);
        retain_associated(self, &ARGUMENT_BUFFER_KEY, Some(argument_buffer));
        unsafe {
            let _: () = msg_send![
                self,
                setArgumentBuffer: argument_buffer,
                startOffset: start_offset,
                arrayElement: array_element
            ];
        }
    }

    /// Set a buffer at the given bind point index.
    fn set_buffer(
        &self,
        buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        offset: usize,
        index: usize,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        unsafe { msg_send![self, setBuffer: buffer, offset: offset, atIndex: index] }
    }

    /// Set a texture at the given bind point index.
    fn set_texture(
        &self,
        texture: Option<&ProtocolObject<dyn MTLTexture>>,
        index: usize,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        unsafe { msg_send![self, setTexture: texture, atIndex: index] }
    }

    /// Set a sampler at the given bind point index.
    fn set_sampler_state(
        &self,
        sampler: Option<&ProtocolObject<dyn MTLSamplerState>>,
        index: usize,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        unsafe { msg_send![self, setSamplerState: sampler, atIndex: index] }
    }

    /// Returns a pointer to the constant data at the given bind point index, inside the argument
    /// buffer.
    ///
    /// Writing through the pointer requires the argument buffer to be alive and the write to stay
    /// within the constant's size, which you get from reflection.
    fn constant_data(
        &self,
        index: usize,
    ) -> *mut c_void
    where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        unsafe { msg_send![self, constantDataAtIndex: index] }
    }

    /// Sets a render pipeline state at a given bind point index.
    ///
    /// Availability: macOS 10.14+, Mac Catalyst 13.0+, iOS 13.0+
    fn set_render_pipeline_state(
        &self,
        pipeline: Option<&ProtocolObject<dyn MTLRenderPipelineState>>,
        index: usize,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        unsafe { msg_send![self, setRenderPipelineState: pipeline, atIndex: index] }
    }

    /// Sets a compute pipeline state at a given bind point index.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+
    fn set_compute_pipeline_state(
        &self,
        pipeline: Option<&ProtocolObject<dyn MTLComputePipelineState>>,
        index: usize,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        unsafe { msg_send![self, setComputePipelineState: pipeline, atIndex: index] }
    }

    /// Sets an indirect command buffer at a given bind point index.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    fn set_indirect_command_buffer(
        &self,
        indirect_command_buffer: Option<&ProtocolObject<dyn MTLIndirectCommandBuffer>>,
        index: usize,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        unsafe { msg_send![self, setIndirectCommandBuffer: indirect_command_buffer, atIndex: index] }
    }

    /// Sets an acceleration structure at the given bind point index.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    fn set_acceleration_structure(
        &self,
        acceleration_structure: Option<&ProtocolObject<dyn MTLAccelerationStructure>>,
        index: usize,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        unsafe { msg_send![self, setAccelerationStructure: acceleration_structure, atIndex: index] }
    }

    /// Set a visible function table at the given buffer index.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    fn set_visible_function_table(
        &self,
        visible_function_table: Option<&ProtocolObject<dyn MTLVisibleFunctionTable>>,
        index: usize,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        unsafe { msg_send![self, setVisibleFunctionTable: visible_function_table, atIndex: index] }
    }

    /// Set an intersection function table at the given buffer index.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    fn set_intersection_function_table(
        &self,
        intersection_function_table: Option<&ProtocolObject<dyn MTLIntersectionFunctionTable>>,
        index: usize,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        unsafe { msg_send![self, setIntersectionFunctionTable: intersection_function_table, atIndex: index] }
    }

    /// Sets a depth stencil state at a given bind point index.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    fn set_depth_stencil_state(
        &self,
        depth_stencil_state: Option<&ProtocolObject<dyn MTLDepthStencilState>>,
        index: usize,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        unsafe { msg_send![self, setDepthStencilState: depth_stencil_state, atIndex: index] }
    }

    /// Set an array of buffers at the given bind point index range.
    ///
    /// # Panics
    ///
    /// Panics unless `buffers`, `offsets`, and `range` have the same length.
    fn set_buffers(
        &self,
        buffers: &[Option<&ProtocolObject<dyn MTLBuffer>>],
        offsets: &[usize],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        assert_eq!(buffers.len(), offsets.len(), "buffers and offsets must have equal lengths");
        let range = checked_range(range, buffers.len());
        let ptr = opt_ref_slice_as_ptr(buffers);
        unsafe { msg_send![self, setBuffers: ptr, offsets: offsets.as_ptr(), withRange: range] }
    }

    /// Set an array of textures at the given bind point index range.
    ///
    /// # Panics
    ///
    /// Panics unless `textures` and `range` have the same length.
    fn set_textures(
        &self,
        textures: &[Option<&ProtocolObject<dyn MTLTexture>>],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        let range = checked_range(range, textures.len());
        let ptr = opt_ref_slice_as_ptr(textures);
        unsafe { msg_send![self, setTextures: ptr, withRange: range] }
    }

    /// Set an array of samplers at the given bind point index range.
    ///
    /// # Panics
    ///
    /// Panics unless `samplers` and `range` have the same length.
    fn set_sampler_states(
        &self,
        samplers: &[Option<&ProtocolObject<dyn MTLSamplerState>>],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        let range = checked_range(range, samplers.len());
        let ptr = opt_ref_slice_as_ptr(samplers);
        unsafe { msg_send![self, setSamplerStates: ptr, withRange: range] }
    }

    /// Set an array of render pipeline states at a given bind point index range.
    ///
    /// Availability: macOS 10.14+, Mac Catalyst 13.0+, iOS 13.0+
    ///
    /// # Panics
    ///
    /// Panics unless `pipelines` and `range` have the same length.
    fn set_render_pipeline_states(
        &self,
        pipelines: &[Option<&ProtocolObject<dyn MTLRenderPipelineState>>],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        let range = checked_range(range, pipelines.len());
        let ptr = opt_ref_slice_as_ptr(pipelines);
        unsafe { msg_send![self, setRenderPipelineStates: ptr, withRange: range] }
    }

    /// Set an array of compute pipeline states at a given bind point index range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+
    ///
    /// # Panics
    ///
    /// Panics unless `pipelines` and `range` have the same length.
    fn set_compute_pipeline_states(
        &self,
        pipelines: &[Option<&ProtocolObject<dyn MTLComputePipelineState>>],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        let range = checked_range(range, pipelines.len());
        let ptr = opt_ref_slice_as_ptr(pipelines);
        unsafe { msg_send![self, setComputePipelineStates: ptr, withRange: range] }
    }

    /// Set an array of indirect command buffers at the given bind point index range.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    ///
    /// # Panics
    ///
    /// Panics unless `buffers` and `range` have the same length.
    fn set_indirect_command_buffers(
        &self,
        buffers: &[Option<&ProtocolObject<dyn MTLIndirectCommandBuffer>>],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        let range = checked_range(range, buffers.len());
        let ptr = opt_ref_slice_as_ptr(buffers);
        unsafe { msg_send![self, setIndirectCommandBuffers: ptr, withRange: range] }
    }

    /// Set visible function tables at the given buffer index range.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `tables` and `range` have the same length.
    fn set_visible_function_tables(
        &self,
        tables: &[Option<&ProtocolObject<dyn MTLVisibleFunctionTable>>],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        let range = checked_range(range, tables.len());
        let ptr = opt_ref_slice_as_ptr(tables);
        unsafe { msg_send![self, setVisibleFunctionTables: ptr, withRange: range] }
    }

    /// Set intersection function tables at the given buffer index range.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `tables` and `range` have the same length.
    fn set_intersection_function_tables(
        &self,
        tables: &[Option<&ProtocolObject<dyn MTLIntersectionFunctionTable>>],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        let range = checked_range(range, tables.len());
        let ptr = opt_ref_slice_as_ptr(tables);
        unsafe { msg_send![self, setIntersectionFunctionTables: ptr, withRange: range] }
    }

    /// Sets an array of depth stencil states at a given buffer index range.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Panics
    ///
    /// Panics unless `states` and `range` have the same length.
    fn set_depth_stencil_states(
        &self,
        states: &[Option<&ProtocolObject<dyn MTLDepthStencilState>>],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        assert_argument_buffer_set(self);
        let range = checked_range(range, states.len());
        let ptr = opt_ref_slice_as_ptr(states);
        unsafe { msg_send![self, setDepthStencilStates: ptr, withRange: range] }
    }
}

impl<T: MTLArgumentEncoder + Message> MTLArgumentEncoderExt for T {}

#[cfg(test)]
mod tests {
    use crate::{
        MTLArgumentDescriptor, MTLArgumentEncoderExt, MTLDataType, MTLDevice, MTLDeviceExt, MTLResourceOptions,
    };

    #[test]
    #[should_panic(expected = "set an argument buffer before encoding arguments")]
    fn encoding_without_an_argument_buffer_panics() {
        let device = <dyn MTLDevice>::system_default().expect("Metal device");
        let argument = MTLArgumentDescriptor::new();
        argument.set_data_type(MTLDataType::POINTER);
        let encoder = device.new_argument_encoder_with_arguments(&[&argument]).expect("argument encoder");
        let buffer = device.new_buffer(16, MTLResourceOptions::STORAGE_MODE_SHARED).expect("buffer");
        encoder.set_buffer(Some(&buffer), 0, 0);
    }
}
