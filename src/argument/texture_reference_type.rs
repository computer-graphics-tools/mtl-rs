use objc2::{extern_class, extern_methods, runtime::NSObject};

use crate::{MTLBindingAccess, MTLDataType, MTLTextureType, MTLType};

extern_class!(
    /// Reflection for a texture in a struct or array.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltexturereferencetype?language=objc)
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this class `Sendable`, but its interface is read-only, so these
    /// bindings implement `Send + Sync`.
    #[unsafe(super(MTLType, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLTextureReferenceType;
);

unsafe impl Send for MTLTextureReferenceType {}
unsafe impl Sync for MTLTextureReferenceType {}

impl MTLTextureReferenceType {
    extern_methods!(
        /// The component data type of the texture: half, float, int, or uint.
        #[unsafe(method(textureDataType))]
        #[unsafe(method_family = none)]
        pub fn texture_data_type(&self) -> MTLDataType;

        /// The texture type, such as 1D or 2D.
        #[unsafe(method(textureType))]
        #[unsafe(method_family = none)]
        pub fn texture_type(&self) -> MTLTextureType;

        /// The read/write permissions of the texture.
        #[unsafe(method(access))]
        #[unsafe(method_family = none)]
        pub fn access(&self) -> MTLBindingAccess;

        /// Whether the texture is a depth texture.
        #[unsafe(method(isDepthTexture))]
        #[unsafe(method_family = none)]
        pub fn is_depth_texture(&self) -> bool;
    );
}
