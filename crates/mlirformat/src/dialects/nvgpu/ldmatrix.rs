#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The `nvgpu.ldmatrix` op represents loading a matrix fragment from
/// memory to registers. The source and result type must be compatible
/// with lowering to the `nvvm.ldmatrix` instruction. This op represents
/// the distributed version of a `vector.transfer_read` as an intermediate
/// step between lowering from `vector.transfer_read` to `nvvm.ldmatrix`.
///
/// This operation is meant to follow the semantic of described here:
/// https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#warp-level-matrix-instructions-ldmatrix
///
/// Example:
/// ```mlir
/// %0 = nvgpu.ldmatrix %sm[%c0, %c0] {numTiles = 4 : i32, transpose = false} :
///   memref<?x?xf16, 3> -> vector<4x2xf16>
/// ```
#[mlir::op("nvgpu.ldmatrix", format = "$srcMemref`[` $indices `]` attr-dict `:` type($srcMemref) `->` type($res)", results(res), effects(read(op), read(operand = 0)), ods("transpose" = C::Bool, "numTiles" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(results = [K::Vector]))]
pub struct LdMatrixOp<'a> {
    #[slot(src_memref_ty, name = "srcMemref")]
    pub src_memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub transpose: Attribute<'a>,
    #[attr(name = "numTiles", int = "i32")]
    pub num_tiles: Attribute<'a>,
    pub src_memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub res: Type<'a>,
}
