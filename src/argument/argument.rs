use objc2::{extern_class, extern_methods, msg_send, rc::Retained, runtime::NSObject};
use objc2_foundation::NSString;

use crate::{
    MTLDataType, MTLTextureType,
    argument::{MTLArgumentType, MTLBindingAccess, MTLPointerType, MTLStructType},
};

extern_class!(
    /// Reflection object describing an argument of a render or compute function.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlargument?language=objc)
    ///
    /// Use [`MTLBinding`](crate::MTLBinding) instead.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+; deprecated in macOS 13.0, iOS 16.0
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLArgument;
);

// SAFETY (Send + Sync): [Apple lists this class's conformances](https://developer.apple.com/documentation/metal/mtlargument):
//
// > `Sendable`
//
// This permits transferring and concurrently sharing instances of this reference type.
unsafe impl Send for MTLArgument {}
unsafe impl Sync for MTLArgument {}

impl MTLArgument {
    extern_methods!(
        /// The type of the argument.
        #[unsafe(method(type))]
        #[unsafe(method_family = none)]
        pub fn argument_type(&self) -> MTLArgumentType;

        /// The read/write permissions of the argument.
        #[unsafe(method(access))]
        #[unsafe(method_family = none)]
        pub fn access(&self) -> MTLBindingAccess;

        /// The bind point index of the argument.
        #[unsafe(method(index))]
        #[unsafe(method_family = none)]
        pub fn index(&self) -> usize;

        /// Whether the function uses the argument.
        #[unsafe(method(isActive))]
        #[unsafe(method_family = none)]
        pub fn is_active(&self) -> bool;

        /// For buffer arguments, the minimum alignment of the starting offset in the buffer.
        #[unsafe(method(bufferAlignment))]
        #[unsafe(method_family = none)]
        pub fn buffer_alignment(&self) -> usize;

        /// For buffer arguments, the size in bytes of the pointed-to type (`sizeof(T)` for `T *arg`).
        #[unsafe(method(bufferDataSize))]
        #[unsafe(method_family = none)]
        pub fn buffer_data_size(&self) -> usize;

        /// For buffer arguments, the pointed-to data type, such as [`MTLDataType::FLOAT`],
        /// [`MTLDataType::FLOAT4`], or [`MTLDataType::STRUCT`].
        #[unsafe(method(bufferDataType))]
        #[unsafe(method_family = none)]
        pub fn buffer_data_type(&self) -> MTLDataType;

        /// For buffer arguments, the struct layout, or `None` if the buffer does not hold a struct.
        #[unsafe(method(bufferStructType))]
        #[unsafe(method_family = none)]
        pub fn buffer_struct_type(&self) -> Option<Retained<MTLStructType>>;

        /// For buffer arguments, the pointer type description, or `None` if not available.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(bufferPointerType))]
        #[unsafe(method_family = none)]
        pub fn buffer_pointer_type(&self) -> Option<Retained<MTLPointerType>>;

        /// For threadgroup memory arguments, the minimum alignment of the memory.
        #[unsafe(method(threadgroupMemoryAlignment))]
        #[unsafe(method_family = none)]
        pub fn threadgroup_memory_alignment(&self) -> usize;

        /// For threadgroup memory arguments, the size in bytes of the pointed-to type (`sizeof(T)` for `T *arg`).
        #[unsafe(method(threadgroupMemoryDataSize))]
        #[unsafe(method_family = none)]
        pub fn threadgroup_memory_data_size(&self) -> usize;

        /// For texture arguments, the texture type, such as 1D or 2D.
        #[unsafe(method(textureType))]
        #[unsafe(method_family = none)]
        pub fn texture_type(&self) -> MTLTextureType;

        /// For texture arguments, the component data type: half, float, int, or uint.
        #[unsafe(method(textureDataType))]
        #[unsafe(method_family = none)]
        pub fn texture_data_type(&self) -> MTLDataType;

        /// For texture arguments, whether the texture is a depth texture.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(isDepthTexture))]
        #[unsafe(method_family = none)]
        pub fn is_depth_texture(&self) -> bool;

        /// The array length of the argument.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(arrayLength))]
        #[unsafe(method_family = none)]
        pub fn array_length(&self) -> usize;
    );

    /// The name of the argument.
    pub fn name(&self) -> String {
        let ns: Retained<NSString> = unsafe { msg_send![self, name] };
        ns.to_string()
    }
}
