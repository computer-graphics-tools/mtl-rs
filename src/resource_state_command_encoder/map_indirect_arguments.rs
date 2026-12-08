use objc2::{Encode, Encoding, RefEncode};

/// One region to map or unmap, as read by
/// [`update_texture_mapping_indirect`](crate::MTLResourceStateCommandEncoder::update_texture_mapping_indirect).
///
/// The indirect buffer holds a `u32` mapping count followed by that many of these structures.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlmapindirectarguments?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTLMapIndirectArguments {
    /// The x coordinate of the region origin.
    pub region_origin_x: u32,
    /// The y coordinate of the region origin.
    pub region_origin_y: u32,
    /// The z coordinate of the region origin.
    pub region_origin_z: u32,
    /// The width of the region.
    pub region_size_width: u32,
    /// The height of the region.
    pub region_size_height: u32,
    /// The depth of the region.
    pub region_size_depth: u32,
    /// The mipmap level of the region.
    pub mip_map_level: u32,
    /// The texture slice of the region.
    pub slice_id: u32,
}

unsafe impl Encode for MTLMapIndirectArguments {
    const ENCODING: Encoding = Encoding::Struct(
        "?",
        &[
            u32::ENCODING,
            u32::ENCODING,
            u32::ENCODING,
            u32::ENCODING,
            u32::ENCODING,
            u32::ENCODING,
            u32::ENCODING,
            u32::ENCODING,
        ],
    );
}

unsafe impl RefEncode for MTLMapIndirectArguments {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
