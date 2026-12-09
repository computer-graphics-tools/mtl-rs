mod argument;
mod argument_descriptor;
mod argument_type;
mod array_type;
mod binding;
mod binding_access;
mod binding_type;
mod index_type;
mod pointer_type;
mod struct_member;
mod struct_type;
mod tensor_auxiliary_plane_type;
mod texture_reference_type;
mod type_reflection;

pub use argument::MTLArgument;
pub use argument_descriptor::MTLArgumentDescriptor;
#[cfg(feature = "bon")]
pub use argument_descriptor::MTLArgumentDescriptorBuilder;
pub use argument_type::MTLArgumentType;
pub use array_type::MTLArrayType;
pub use binding::{
    MTLBinding, MTLBindingExt, MTLBufferBinding, MTLObjectPayloadBinding, MTLTensorBinding, MTLTensorBindingExt,
    MTLTextureBinding, MTLThreadgroupBinding,
};
#[expect(deprecated, reason = "re-exports the deprecated MTLArgumentAccess alias")]
pub use binding_access::MTLArgumentAccess;
pub use binding_access::MTLBindingAccess;
pub use binding_type::MTLBindingType;
pub use index_type::MTLIndexType;
pub use pointer_type::MTLPointerType;
pub use struct_member::MTLStructMember;
pub use struct_type::MTLStructType;
pub use tensor_auxiliary_plane_type::MTLTensorAuxiliaryPlaneType;
pub use texture_reference_type::MTLTextureReferenceType;
pub use type_reflection::MTLType;
