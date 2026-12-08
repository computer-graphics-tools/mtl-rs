use objc2::{Message, extern_protocol, msg_send, rc::Retained};
use objc2_foundation::{NSArray, NSObjectProtocol, NSString};

use crate::{
    MTLBindingAccess, MTLBindingType, MTLDataType, MTLPointerType, MTLStructType, MTLTensorAuxiliaryPlaneType,
    MTLTensorDataType, MTLTensorExtents, MTLTextureType,
};

extern_protocol!(
    /// Reflection for a resource or argument bound to a function.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlbinding?language=objc)
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtlbinding):
    ///
    /// > `protocol MTLBinding : NSObjectProtocol, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee, including for subprotocols.
    pub unsafe trait MTLBinding: NSObjectProtocol + Send + Sync {
        /// The type of the binding.
        #[unsafe(method(type))]
        #[unsafe(method_family = none)]
        fn binding_type(&self) -> MTLBindingType;

        /// The read/write permissions of the binding.
        #[unsafe(method(access))]
        #[unsafe(method_family = none)]
        fn access(&self) -> MTLBindingAccess;

        /// The bind point index of the binding.
        #[unsafe(method(index))]
        #[unsafe(method_family = none)]
        fn index(&self) -> usize;

        /// Whether the function uses the binding.
        #[unsafe(method(isUsed))]
        #[unsafe(method_family = none)]
        fn is_used(&self) -> bool;

        /// Whether the binding is an argument of the function.
        #[unsafe(method(isArgument))]
        #[unsafe(method_family = none)]
        fn is_argument(&self) -> bool;
    }
);

/// Rust-native accessors for [`MTLBinding`].
pub trait MTLBindingExt: MTLBinding + Message {
    /// The name of the binding.
    fn name(&self) -> String
    where
        Self: Sized,
    {
        let name: Retained<NSString> = unsafe { msg_send![self, name] };
        name.to_string()
    }
}

impl<T: MTLBinding + Message> MTLBindingExt for T {}

extern_protocol!(
    /// Reflection for a buffer bound to a function.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlbufferbinding?language=objc)
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    pub unsafe trait MTLBufferBinding: MTLBinding {
        /// The minimum alignment of the starting offset in the buffer.
        #[unsafe(method(bufferAlignment))]
        #[unsafe(method_family = none)]
        fn buffer_alignment(&self) -> usize;

        /// The size in bytes of the pointed-to type (`sizeof(T)` for `T *arg`).
        #[unsafe(method(bufferDataSize))]
        #[unsafe(method_family = none)]
        fn buffer_data_size(&self) -> usize;

        /// The pointed-to data type, such as [`MTLDataType::FLOAT`], [`MTLDataType::FLOAT4`],
        /// or [`MTLDataType::STRUCT`].
        #[unsafe(method(bufferDataType))]
        #[unsafe(method_family = none)]
        fn buffer_data_type(&self) -> MTLDataType;

        /// The struct layout, or `None` if the buffer does not hold a struct.
        #[unsafe(method(bufferStructType))]
        #[unsafe(method_family = none)]
        fn buffer_struct_type(&self) -> Option<Retained<MTLStructType>>;

        /// The pointer type description, or `None` if not available.
        #[unsafe(method(bufferPointerType))]
        #[unsafe(method_family = none)]
        fn buffer_pointer_type(&self) -> Option<Retained<MTLPointerType>>;
    }
);

extern_protocol!(
    /// Reflection for threadgroup memory bound to a function.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlthreadgroupbinding?language=objc)
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    pub unsafe trait MTLThreadgroupBinding: MTLBinding {
        /// The minimum alignment of the threadgroup memory.
        #[unsafe(method(threadgroupMemoryAlignment))]
        #[unsafe(method_family = none)]
        fn threadgroup_memory_alignment(&self) -> usize;

        /// The size in bytes of the pointed-to type (`sizeof(T)` for `T *arg`).
        #[unsafe(method(threadgroupMemoryDataSize))]
        #[unsafe(method_family = none)]
        fn threadgroup_memory_data_size(&self) -> usize;
    }
);

extern_protocol!(
    /// Reflection for a texture bound to a function.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltexturebinding?language=objc)
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    pub unsafe trait MTLTextureBinding: MTLBinding {
        /// The texture type, such as 1D or 2D.
        #[unsafe(method(textureType))]
        #[unsafe(method_family = none)]
        fn texture_type(&self) -> MTLTextureType;

        /// The component data type: half, float, int, or uint.
        #[unsafe(method(textureDataType))]
        #[unsafe(method_family = none)]
        fn texture_data_type(&self) -> MTLDataType;

        /// Whether the texture is a depth texture.
        #[unsafe(method(isDepthTexture))]
        #[unsafe(method_family = none)]
        fn is_depth_texture(&self) -> bool;

        /// The array length of the texture binding.
        #[unsafe(method(arrayLength))]
        #[unsafe(method_family = none)]
        fn array_length(&self) -> usize;
    }
);

extern_protocol!(
    /// Reflection for an object payload bound to a function.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlobjectpayloadbinding?language=objc)
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    pub unsafe trait MTLObjectPayloadBinding: MTLBinding {
        /// The minimum alignment of the starting offset of the payload.
        #[unsafe(method(objectPayloadAlignment))]
        #[unsafe(method_family = none)]
        fn object_payload_alignment(&self) -> usize;

        /// The size in bytes of the payload type (`sizeof(T)` for `T *arg`).
        #[unsafe(method(objectPayloadDataSize))]
        #[unsafe(method_family = none)]
        fn object_payload_data_size(&self) -> usize;
    }
);

extern_protocol!(
    /// An object that represents a tensor bound to a graphics or compute function or a machine learning function.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltensorbinding?language=objc)
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub unsafe trait MTLTensorBinding: MTLBinding {
        /// The underlying data format of this tensor.
        #[unsafe(method(tensorDataType))]
        #[unsafe(method_family = none)]
        fn tensor_data_type(&self) -> MTLTensorDataType;

        /// The data format you use for indexing into the tensor.
        #[unsafe(method(indexType))]
        #[unsafe(method_family = none)]
        fn index_type(&self) -> MTLDataType;

        /// The array of sizes, in elements, one for each dimension of this tensor.
        ///
        /// For shader-bound tensors with dynamic extents, the [`rank`](MTLTensorExtents::rank) of
        /// the dimensions corresponds to the rank the shader function specifies, and
        /// [`extent`](MTLTensorExtents::extent) always returns `-1`.
        ///
        /// For machine learning pipelines, the dimensions are the default shape, if you provide one;
        /// otherwise this returns `None` for an undefined shape.
        #[unsafe(method(dimensions))]
        #[unsafe(method_family = none)]
        fn dimensions(&self) -> Option<Retained<MTLTensorExtents>>;
    }
);

/// Rust-native accessors for [`MTLTensorBinding`].
pub trait MTLTensorBindingExt: MTLTensorBinding + Message {
    /// The tensor's auxiliary planes.
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    fn auxiliary_planes(&self) -> Box<[Retained<MTLTensorAuxiliaryPlaneType>]>
    where
        Self: Sized,
    {
        let planes: Retained<NSArray<MTLTensorAuxiliaryPlaneType>> = unsafe { msg_send![self, auxiliaryPlanes] };
        planes.to_vec().into_boxed_slice()
    }
}

impl<T: MTLTensorBinding + Message> MTLTensorBindingExt for T {}
