#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.tile_load`: Tile load operation
///
/// Loads a 2D SME "virtual tile" from memory defined by a base and indices,
/// with the shape defined by the 2D scalable vector type of the result tile.
/// An optional tile slice layout attribute specifies whether the slices of the
/// tile being loaded are horizontal (default) or vertical. The slice of memory
/// must be contiguous. The memref must be either rank 1 or rank 2 with dynamic
/// dimensions, since the operation is scalable, and the element type must be a
/// scalar that matches the element type of the result.
///
/// An optional SSA value `padding` of the same elemental type as the MemRef is
/// provided to specify a fallback value in the case of masking.
///
/// An optional SSA value `mask` may be specified to mask out elements read
/// from the MemRef. The `mask` type is an `i1` vector with a shape that
/// matches how elements are read from the MemRef. Elements whose corresponding
/// mask element is `0` are masked out and replaced with `padding`.
///
/// If either `padding` or `mask` are specified, both must be specified.
///
/// Example 1: Load an 8-bit element ZA tile with horizontal layout (default) from memory (ZA0.B).
/// ```mlir
/// %tile = arm_sme.tile_load %base[%c0, %c0] : memref<?x?xi8>, vector<[16]x[16]xi8>
/// ```
///
/// Example 2: Load a FP 32-bit element ZA tile with vertical layout from memory.
/// ```mlir
/// %tile = arm_sme.tile_load %base[%c0, %c0] layout<vertical> : memref<?x?xf32>, vector<[4]x[4]xf32>
/// ```
///
/// Example 3: Load a 128-bit element ZA tile with horizontal layout (default) from memory.
/// ```mlir
/// %tile = arm_sme.tile_load %base[%c0, %c0] layout<horizontal> : memref<?x?xi128>, vector<[1]x[1]xi128>
/// ```
///
/// Example 4: Masked load of int 32-bit element ZA tile with horizontal layout (default) from memory.
/// ```mlir
/// %tile = arm_sme.tile_load %base[%c0, %c0], %pad, %mask : memref<?x?xf32>, vector<[4]x[4]xf32>
/// ```
#[mlir::op("arm_sme.tile_load", format = "$base `[` $indices `]` (`,` $padding `,` $mask^)? (`layout` `` $layout^)?attr-dict `:` type($base) `,` type($result)", results(result), traits(AttrSizedOperandSegments), effects(read(operand = 0)), ods("layout" = C::DialectCases("arm_sme.layout", Pick::OneOf(&["horizontal", "vertical"]))))]
pub struct TileLoadOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(padding_ty)]
    pub padding: Vec<ValueId>,
    #[slot(mask_ty)]
    pub mask: Vec<ValueId>,
    #[attr(dialect = "arm_sme.layout", default = "<horizontal>")]
    pub layout: Option<Attribute<'a>>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(el = result)]
    pub padding_ty: Vec<Type<'a>>,
    #[dtype(i1 = result)]
    pub mask_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}
