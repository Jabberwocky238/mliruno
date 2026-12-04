#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `linalg.unpack`: linalg.unpack operation
///
/// The "unpack" operation converts a source tensor of rank `n` with a tiled and
/// packed layout to a result tensor of rank `n - k`.
///
/// `inner_tiles` (mandatory) specifies `k` tile sizes. These tile sizes
/// correspond to the least significant ("inner") source tensor dimension sizes.
/// The behavior of this op is undefined if:
/// - `inner_tiles` do not exactly match with the corresponding source tensor
///   dimension sizes.
/// - Or, `inner_tiles[i]` does not divide the size of dimension
///   `inner_dims_pos[i]` (assuming that `outer_dims_perm` is not specified)
///   evenly.
///
/// `inner_dims_pos` (mandatory) specifies `k` result tensor (i.e. unpacked
/// tensor) dimensions that were tiled with the `inner_tiles` to create the
/// packed source tensor. The source tensor (i.e. packed tensor) dimensions can
/// be unpacked given `inner_dims_pos` as follows.
/// - For `0 <= i < k` the following relationship holds:
/// `shape(result)[inner_dims_pos[i]] <= shape(source)[n-k+i] * shape(source)[inner_dims_pos[i]]`.
/// - For `0 <= j < n-k` and `j` not in `inner_dims_pos` the following relationship holds:
/// `shape(result)[j] = shape(source)[j]`.
///
/// `outer_dims_perm` (optional) specifies a permutation for the outer
/// dimensions. If specified, it must have `n - k` elements. If specified, this
/// permutation is applied before combining any dimensions.
///
/// Note, the unpack operation may drop any padding introduced by the pack
/// operation and hence the following holds
/// `NumElementsOf(source) >= NumElementsOf(result)`.
///
/// Examples:
///
/// ```mlir
/// // NCnc to NC:
/// %0 = linalg.unpack %source inner_dims_pos = [0, 1] inner_tiles = [8, 32]
///     into %dest : tensor<16x8 x 8x32 xf32> -> tensor<128x256xf32>
/// //                      \  /   \  /
/// //          Outer Dims: 16x8  Inner Dims: 8x32
///
/// // CK to KCck:
/// %0 = linalg.unpack %source outer_dims_perm = [1, 0] inner_dims_pos = [0, 1]
///     inner_tiles = [8, 32]
///     into %dest : tensor<8x16 x 8x32 xf32> -> tensor<128x256xf32>
/// //                      \  /   \  /
/// //          Outer Dims: 8x16  Inner Dims: 8x32
///
/// // CHW to CHWhw:
/// %0 = linalg.unpack %source inner_dims_pos = [2, 1] inner_tiles = [4, 2]
///     into %dest : tensor<3x10x6 x 4x2 xf32> -> tensor<3x20x24xf32>
/// //                       \  /    \ /
/// //          Outer Dims: 3x10x6  Inner Dims: 4x2
///
/// // HCW to HCWhw
/// %0 = linalg.unpack %source inner_dims_pos = [2, 0] inner_tiles = [4, 2]
///     into %dest : tensor<9x3x8 x 4x2 xf32> -> tensor<18x3x32xf32>
/// //                       \  /   \ /
/// //          Outer Dims: 9x3x8   Inner Dims: 4x2
/// ```
#[mlir::op("linalg.unpack", asm_name = "unpack", format = "$source (`outer_dims_perm` `=` $outer_dims_perm^)? `inner_dims_pos` `=` $inner_dims_pos `inner_tiles` `=` custom<DynamicIndexList>($inner_tiles, $static_inner_tiles) `into` $dest attr-dict `:` type($source) `->` type($dest)", results(result), traits(ConditionallySpeculatable), effects(custom), ods("outer_dims_perm" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "inner_dims_pos" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "static_inner_tiles" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }))]
pub struct UnPackOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dest_ty)]
    pub dest: ValueId,
    #[slot(inner_tiles_ty)]
    pub inner_tiles: Vec<ValueId>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub outer_dims_perm: Option<Attribute<'a>>,
    #[attr(dense = "i64")]
    pub inner_dims_pos: Attribute<'a>,
    #[attr(dense = "i64")]
    pub static_inner_tiles: Attribute<'a>,
    pub source_ty: Type<'a>,
    pub dest_ty: Type<'a>,
    #[dtype(is = index)]
    pub inner_tiles_ty: Type<'a>,
    #[dtype(tensor = dest_ty)]
    pub result: Vec<Type<'a>>,
}
