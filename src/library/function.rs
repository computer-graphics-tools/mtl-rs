use std::collections::HashMap;

use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSArray, NSDictionary, NSObjectProtocol, NSString};

use crate::{
    MTLArgument, MTLArgumentEncoder, MTLAttribute, MTLDevice, MTLFunctionConstant, MTLFunctionOptions, MTLFunctionType,
    MTLPatchType, MTLVertexAttribute,
};

extern_protocol!(
    /// A handle to intermediate code used as input for a compute or render pipeline state.
    ///
    /// A function is a single vertex shader, fragment shader, or compute function. It can only be used with the
    /// device that it was created against.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlfunction?language=objc)
    ///
    /// # Safety
    ///
    /// Implementors must be Objective-C objects that conform to the
    /// `MTLFunction` protocol.
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtlfunction):
    ///
    /// > `protocol MTLFunction : NSObjectProtocol, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTLFunction: NSObjectProtocol + Send + Sync {
        /// The device this resource was created against. This resource can only be used with this device.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// The overall kind of entry point: compute, vertex, or fragment.
        #[unsafe(method(functionType))]
        #[unsafe(method_family = none)]
        fn function_type(&self) -> MTLFunctionType;

        /// The patch type, or [`MTLPatchType::NONE`] if this is not a post-tessellation vertex shader.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(patchType))]
        #[unsafe(method_family = none)]
        fn patch_type(&self) -> MTLPatchType;

        /// The number of patch control points if the shader specifies it, otherwise `-1`.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(patchControlPointCount))]
        #[unsafe(method_family = none)]
        fn patch_control_point_count(&self) -> isize;

        /// Creates an argument encoder for the argument buffer at the bind point `buffer_index`.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(newArgumentEncoderWithBufferIndex:))]
        #[unsafe(method_family = new)]
        fn new_argument_encoder(
            &self,
            buffer_index: usize,
        ) -> Retained<ProtocolObject<dyn MTLArgumentEncoder>>;

        /// The options this function was created with.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(options))]
        #[unsafe(method_family = none)]
        fn options(&self) -> MTLFunctionOptions;
    }
);

/// Methods of [`MTLFunction`] that convert Foundation types to Rust types.
pub trait MTLFunctionExt: MTLFunction + Message {
    /// A string to help identify this object.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    fn label(&self) -> Option<String>;

    /// Sets the string that helps identify this object.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    fn set_label(
        &self,
        label: Option<&str>,
    );

    /// The function's vertex attributes.
    fn vertex_attributes(&self) -> Option<Box<[Retained<MTLVertexAttribute>]>>;

    /// An array describing the function's stage-input attributes.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    fn stage_input_attributes(&self) -> Option<Box<[Retained<MTLAttribute>]>>;

    /// The name of the function in the shading language.
    fn name(&self) -> String;

    /// Information about all function constants, keyed by constant name.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    fn function_constants_dictionary(&self) -> HashMap<String, Retained<MTLFunctionConstant>>;

    /// Creates an argument encoder for the argument buffer at the bind point `buffer_index`, and returns it
    /// with the buffer's argument reflection.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+; deprecated in macOS 13.0, iOS 16.0
    #[deprecated(note = "use MTLDevice::new_argument_encoder_with_buffer_binding instead")]
    fn new_argument_encoder_with_reflection(
        &self,
        buffer_index: usize,
    ) -> (Retained<ProtocolObject<dyn MTLArgumentEncoder>>, Option<Retained<MTLArgument>>);
}

impl<T> MTLFunctionExt for T
where
    T: MTLFunction + Message + ?Sized,
{
    fn label(&self) -> Option<String> {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }

    fn set_label(
        &self,
        label: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }

    fn vertex_attributes(&self) -> Option<Box<[Retained<MTLVertexAttribute>]>> {
        let attributes: Option<Retained<NSArray<MTLVertexAttribute>>> = unsafe { msg_send![self, vertexAttributes] };
        attributes.map(|attributes| attributes.to_vec().into_boxed_slice())
    }

    fn stage_input_attributes(&self) -> Option<Box<[Retained<MTLAttribute>]>> {
        let attributes: Option<Retained<NSArray<MTLAttribute>>> = unsafe { msg_send![self, stageInputAttributes] };
        attributes.map(|attributes| attributes.to_vec().into_boxed_slice())
    }

    fn name(&self) -> String {
        let name: Retained<NSString> = unsafe { msg_send![self, name] };
        name.to_string()
    }

    fn function_constants_dictionary(&self) -> HashMap<String, Retained<MTLFunctionConstant>> {
        let constants: Retained<NSDictionary<NSString, MTLFunctionConstant>> =
            unsafe { msg_send![self, functionConstantsDictionary] };
        let (names, values) = constants.to_vecs();
        names.into_iter().map(|name| name.to_string()).zip(values).collect()
    }

    fn new_argument_encoder_with_reflection(
        &self,
        buffer_index: usize,
    ) -> (Retained<ProtocolObject<dyn MTLArgumentEncoder>>, Option<Retained<MTLArgument>>) {
        let mut reflection: Option<Retained<MTLArgument>> = None;
        let encoder = unsafe {
            msg_send![
                self,
                newArgumentEncoderWithBufferIndex: buffer_index,
                reflection: Some(&mut reflection)
            ]
        };
        (encoder, reflection)
    }
}
