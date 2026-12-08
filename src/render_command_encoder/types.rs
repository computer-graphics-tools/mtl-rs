use objc2::{Encode, Encoding, RefEncode};

/// The geometric primitive type for drawing commands.
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlprimitivetype?language=objc)
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLPrimitiveType {
    /// Rasterizes a point at each vertex.
    Point = 0,
    /// Rasterizes a line between each separate pair of vertices.
    Line = 1,
    /// Rasterizes a line between each pair of adjacent vertices.
    LineStrip = 2,
    /// Rasterizes a triangle for each separate set of three vertices.
    Triangle = 3,
    /// Rasterizes a triangle for every three adjacent vertices.
    TriangleStrip = 4,
}

unsafe impl Encode for MTLPrimitiveType {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLPrimitiveType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// How the render pass monitors samples that pass the depth and stencil tests.
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlvisibilityresultmode?language=objc)
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLVisibilityResultMode {
    /// Does not monitor samples.
    Disabled = 0,
    /// Records whether any samples pass the depth and stencil tests.
    Boolean = 1,
    /// Counts the samples that pass the depth and stencil tests.
    ///
    /// Availability: macOS 10.11+, iOS 9.0+
    Counting = 2,
}

unsafe impl Encode for MTLVisibilityResultMode {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLVisibilityResultMode {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// A rectangle for the fragment scissor test, in pixels.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlscissorrect?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTLScissorRect {
    /// The x coordinate of the upper-left corner.
    pub x: usize,
    /// The y coordinate of the upper-left corner.
    pub y: usize,
    /// The width of the rectangle.
    pub width: usize,
    /// The height of the rectangle.
    pub height: usize,
}

unsafe impl Encode for MTLScissorRect {
    const ENCODING: Encoding =
        Encoding::Struct("?", &[usize::ENCODING, usize::ENCODING, usize::ENCODING, usize::ENCODING]);
}

unsafe impl RefEncode for MTLScissorRect {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// A viewport that transforms vertices from normalized device coordinates to window coordinates.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlviewport?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTLViewport {
    /// The x coordinate of the upper-left corner.
    pub origin_x: f64,
    /// The y coordinate of the upper-left corner.
    pub origin_y: f64,
    /// The width of the viewport, in pixels.
    pub width: f64,
    /// The height of the viewport, in pixels.
    pub height: f64,
    /// The z coordinate of the near clipping plane.
    pub znear: f64,
    /// The z coordinate of the far clipping plane.
    pub zfar: f64,
}

unsafe impl Encode for MTLViewport {
    const ENCODING: Encoding = Encoding::Struct(
        "?",
        &[f64::ENCODING, f64::ENCODING, f64::ENCODING, f64::ENCODING, f64::ENCODING, f64::ENCODING],
    );
}

unsafe impl RefEncode for MTLViewport {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// Which primitives, by facing direction, the rasterizer culls.
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlcullmode?language=objc)
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLCullMode {
    /// Does not cull any primitives.
    None = 0,
    /// Culls front-facing primitives.
    Front = 1,
    /// Culls back-facing primitives.
    Back = 2,
}

unsafe impl Encode for MTLCullMode {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLCullMode {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// The vertex winding order that identifies front-facing primitives.
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlwinding?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLWinding(pub usize);

impl MTLWinding {
    /// Primitives whose vertices are in clockwise order are front-facing.
    pub const CLOCKWISE: Self = Self(0);
    /// Primitives whose vertices are in counterclockwise order are front-facing.
    pub const COUNTER_CLOCKWISE: Self = Self(1);
}

unsafe impl Encode for MTLWinding {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLWinding {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// What the rasterizer does with fragments outside the near or far clipping planes.
///
/// Availability: macOS 10.11+, iOS 9.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtldepthclipmode?language=objc)
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLDepthClipMode {
    /// Clips fragments outside the near and far planes.
    Clip = 0,
    /// Clamps fragments outside the near and far planes to those planes.
    Clamp = 1,
}

unsafe impl Encode for MTLDepthClipMode {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLDepthClipMode {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// How the rasterizer fills triangle and triangle strip primitives.
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltrianglefillmode?language=objc)
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLTriangleFillMode {
    /// Rasterizes triangles as filled polygons.
    Fill = 0,
    /// Rasterizes triangles as lines along their edges.
    Lines = 1,
}

unsafe impl Encode for MTLTriangleFillMode {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLTriangleFillMode {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// Generic render stages.
///
/// Also used for the points at which a fence may be waited on or signaled.
///
/// Availability: macOS 10.13+, iOS 10.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlrenderstages?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLRenderStages(pub usize);

bitflags::bitflags! {
    impl MTLRenderStages: usize {
        /// All vertex work prior to rasterization has completed.
        const Vertex = 1 << 0;
        /// All rendering work has completed.
        const Fragment = 1 << 1;
        /// The tile stage.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+
        const Tile = 1 << 2;
        /// The object stage.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        const Object = 1 << 3;
        /// The mesh stage.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        const Mesh = 1 << 4;
    }
}

unsafe impl Encode for MTLRenderStages {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLRenderStages {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// The data layout an indirect non-indexed draw command reads from its indirect buffer.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtldrawprimitivesindirectarguments?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MTLDrawPrimitivesIndirectArguments {
    /// The number of vertices to draw for each instance.
    pub vertex_count: u32,
    /// The number of instances to draw.
    pub instance_count: u32,
    /// The first vertex to draw.
    pub vertex_start: u32,
    /// The first instance to draw.
    pub base_instance: u32,
}

unsafe impl Encode for MTLDrawPrimitivesIndirectArguments {
    const ENCODING: Encoding = Encoding::Struct("?", &[u32::ENCODING, u32::ENCODING, u32::ENCODING, u32::ENCODING]);
}

unsafe impl RefEncode for MTLDrawPrimitivesIndirectArguments {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// The data layout an indirect indexed draw command reads from its indirect buffer.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtldrawindexedprimitivesindirectarguments?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MTLDrawIndexedPrimitivesIndirectArguments {
    /// The number of indices to read from the index buffer for each instance.
    pub index_count: u32,
    /// The number of instances to draw.
    pub instance_count: u32,
    /// The first index to read from the index buffer.
    pub index_start: u32,
    /// The value added to each index before reading a vertex; can be negative.
    pub base_vertex: i32,
    /// The first instance to draw.
    pub base_instance: u32,
}

unsafe impl Encode for MTLDrawIndexedPrimitivesIndirectArguments {
    const ENCODING: Encoding =
        Encoding::Struct("?", &[u32::ENCODING, u32::ENCODING, u32::ENCODING, i32::ENCODING, u32::ENCODING]);
}

unsafe impl RefEncode for MTLDrawIndexedPrimitivesIndirectArguments {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// Offsets that route one vertex amplification to a viewport and render target array index.
///
/// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 13.0+, tvOS 16.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlvertexamplificationviewmapping?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTLVertexAmplificationViewMapping {
    /// The offset added to the vertex shader's `[[viewport_array_index]]` output.
    pub viewport_array_index_offset: u32,
    /// The offset added to the vertex shader's `[[render_target_array_index]]` output.
    pub render_target_array_index_offset: u32,
}

unsafe impl Encode for MTLVertexAmplificationViewMapping {
    const ENCODING: Encoding = Encoding::Struct("?", &[u32::ENCODING, u32::ENCODING]);
}

unsafe impl RefEncode for MTLVertexAmplificationViewMapping {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// The data layout an indirect tessellation patch draw command reads from its indirect buffer.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtldrawpatchindirectarguments?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MTLDrawPatchIndirectArguments {
    /// The number of patches to draw for each instance.
    pub patch_count: u32,
    /// The number of instances to draw.
    pub instance_count: u32,
    /// The first patch to draw.
    pub patch_start: u32,
    /// The first instance to draw.
    pub base_instance: u32,
}

unsafe impl Encode for MTLDrawPatchIndirectArguments {
    const ENCODING: Encoding = Encoding::Struct("?", &[u32::ENCODING, u32::ENCODING, u32::ENCODING, u32::ENCODING]);
}

unsafe impl RefEncode for MTLDrawPatchIndirectArguments {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// Per-patch tessellation factors for a quad patch.
///
/// Metal interprets each factor as a 16-bit half-precision float.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlquadtessellationfactorshalf?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MTLQuadTessellationFactorsHalf {
    /// The edge tessellation factors, as half-precision bit patterns.
    pub edge_tessellation_factor: [u16; 4],
    /// The inside tessellation factors, as half-precision bit patterns.
    pub inside_tessellation_factor: [u16; 2],
}

unsafe impl Encode for MTLQuadTessellationFactorsHalf {
    const ENCODING: Encoding = Encoding::Struct("?", &[<[u16; 4]>::ENCODING, <[u16; 2]>::ENCODING]);
}

unsafe impl RefEncode for MTLQuadTessellationFactorsHalf {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// Per-patch tessellation factors for a triangle patch.
///
/// Metal interprets each factor as a 16-bit half-precision float.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltriangletessellationfactorshalf?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MTLTriangleTessellationFactorsHalf {
    /// The edge tessellation factors, as half-precision bit patterns.
    pub edge_tessellation_factor: [u16; 3],
    /// The inside tessellation factor, as a half-precision bit pattern.
    pub inside_tessellation_factor: u16,
}

unsafe impl Encode for MTLTriangleTessellationFactorsHalf {
    const ENCODING: Encoding = Encoding::Struct("?", &[<[u16; 3]>::ENCODING, u16::ENCODING]);
}

unsafe impl RefEncode for MTLTriangleTessellationFactorsHalf {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

#[cfg(test)]
mod tests {
    use core::mem::{align_of, offset_of, size_of};

    use super::*;

    #[test]
    fn draw_primitives_indirect_arguments_match_metal_abi() {
        assert_eq!(
            (
                size_of::<MTLDrawPrimitivesIndirectArguments>(),
                align_of::<MTLDrawPrimitivesIndirectArguments>(),
                offset_of!(MTLDrawPrimitivesIndirectArguments, vertex_count),
                offset_of!(MTLDrawPrimitivesIndirectArguments, instance_count),
                offset_of!(MTLDrawPrimitivesIndirectArguments, vertex_start),
                offset_of!(MTLDrawPrimitivesIndirectArguments, base_instance),
            ),
            (16, 4, 0, 4, 8, 12),
        );
    }

    #[test]
    fn draw_indexed_primitives_indirect_arguments_match_metal_abi() {
        assert_eq!(
            (
                size_of::<MTLDrawIndexedPrimitivesIndirectArguments>(),
                align_of::<MTLDrawIndexedPrimitivesIndirectArguments>(),
                offset_of!(MTLDrawIndexedPrimitivesIndirectArguments, index_count),
                offset_of!(MTLDrawIndexedPrimitivesIndirectArguments, instance_count),
                offset_of!(MTLDrawIndexedPrimitivesIndirectArguments, index_start),
                offset_of!(MTLDrawIndexedPrimitivesIndirectArguments, base_vertex),
                offset_of!(MTLDrawIndexedPrimitivesIndirectArguments, base_instance),
            ),
            (20, 4, 0, 4, 8, 12, 16),
        );
    }

    #[test]
    fn draw_patch_indirect_arguments_match_metal_abi() {
        assert_eq!(
            (
                size_of::<MTLDrawPatchIndirectArguments>(),
                align_of::<MTLDrawPatchIndirectArguments>(),
                offset_of!(MTLDrawPatchIndirectArguments, patch_count),
                offset_of!(MTLDrawPatchIndirectArguments, instance_count),
                offset_of!(MTLDrawPatchIndirectArguments, patch_start),
                offset_of!(MTLDrawPatchIndirectArguments, base_instance),
            ),
            (16, 4, 0, 4, 8, 12),
        );
    }

    #[test]
    fn quad_tessellation_factors_match_metal_abi() {
        assert_eq!(
            (
                size_of::<MTLQuadTessellationFactorsHalf>(),
                align_of::<MTLQuadTessellationFactorsHalf>(),
                offset_of!(MTLQuadTessellationFactorsHalf, edge_tessellation_factor),
                offset_of!(MTLQuadTessellationFactorsHalf, inside_tessellation_factor),
            ),
            (12, 2, 0, 8),
        );
    }

    #[test]
    fn triangle_tessellation_factors_match_metal_abi() {
        assert_eq!(
            (
                size_of::<MTLTriangleTessellationFactorsHalf>(),
                align_of::<MTLTriangleTessellationFactorsHalf>(),
                offset_of!(MTLTriangleTessellationFactorsHalf, edge_tessellation_factor),
                offset_of!(MTLTriangleTessellationFactorsHalf, inside_tessellation_factor),
            ),
            (8, 2, 0, 6),
        );
    }

    #[test]
    fn vertex_amplification_mapping_matches_metal_abi() {
        assert_eq!(
            (
                size_of::<MTLVertexAmplificationViewMapping>(),
                align_of::<MTLVertexAmplificationViewMapping>(),
                offset_of!(MTLVertexAmplificationViewMapping, viewport_array_index_offset),
                offset_of!(MTLVertexAmplificationViewMapping, render_target_array_index_offset),
            ),
            (8, 4, 0, 4),
        );
    }

    #[test]
    fn scissor_rect_matches_platform_nsuinteger_abi() {
        let word = size_of::<usize>();
        assert_eq!(
            (
                size_of::<MTLScissorRect>(),
                align_of::<MTLScissorRect>(),
                offset_of!(MTLScissorRect, x),
                offset_of!(MTLScissorRect, y),
                offset_of!(MTLScissorRect, width),
                offset_of!(MTLScissorRect, height),
            ),
            (4 * word, align_of::<usize>(), 0, word, 2 * word, 3 * word),
        );
    }

    #[test]
    fn viewport_matches_metal_abi() {
        assert_eq!(
            (
                size_of::<MTLViewport>(),
                align_of::<MTLViewport>(),
                offset_of!(MTLViewport, origin_x),
                offset_of!(MTLViewport, origin_y),
                offset_of!(MTLViewport, width),
                offset_of!(MTLViewport, height),
                offset_of!(MTLViewport, znear),
                offset_of!(MTLViewport, zfar),
            ),
            (48, align_of::<f64>(), 0, 8, 16, 24, 32, 40),
        );
    }
}
