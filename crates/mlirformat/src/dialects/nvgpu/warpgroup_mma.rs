#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The `nvgpu.warpgroup.mma` op performs the warpgroup-level (4 warps)
/// matrix-multiply-and-accumulate (mma) operation that results in
/// `nvvm.wgmma.mma_async`.
///
/// The operands are `descriptorA` and `descriptorB` that are wgmma matrix
/// descriptors that shows the properties of the matrix in shared memory. The
/// results are thread-level ownership to the warpgroup-level mma operation
/// shape. The shape is deduced from the descriptor types and output vector.
///
/// The Op encapsulates multiple `nvvm.wgmma.mma_async` operations to complete
/// the given shape. As `nvvm.wgmma.async` Op, or its corresponding PTX
/// instruction, is asynchronous, this Op groups the `nvvm.wgmma.async` and
/// surrounds them between `wgmma.fence.aligned` and
/// `wgmma.commit.group.sync.aligned`, `wgmma.wait.group.sync.aligned` Ops.
///
/// Example:
/// ```mlir
///   %r1,%r2 = nvgpu.warpgroup.mma %descA, %descB, %acc1, %acc2:
///              !nvgpu.warpgroup.descriptor<tensor = memref<128x64xf16, 3>>,
///              !nvgpu.warpgroup.descriptor<tensor = memref<64x128xf16, 3>>,
///              !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>,
///              !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>
///              ->
///              !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>,
///              !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>
/// ```
#[mlir::op(
    "nvgpu.warpgroup.mma",
    format = "$descriptorA`,` $descriptorB`,` $matrixC attr-dict `:` type($descriptorA) `,` type($descriptorB) `,` type($matrixC) `->` type($matrixD)",
    results(matrix_d),
    ods(
        "waitGroup" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "transposeA" = C::Unit,
        "transposeB" = C::Unit
    ),
    types(
        "descriptorA" = Tp::Dialect("nvgpu.warpgroup.descriptor"),
        "descriptorB" = Tp::Dialect("nvgpu.warpgroup.descriptor"),
        "matrixC" = Tp::Dialect("nvgpu.warpgroup.accumulator"),
        "matrixD" = Tp::Dialect("nvgpu.warpgroup.accumulator")
    )
)]
pub struct WarpgroupMmaOp<'a> {
    #[slot(descriptor_a_ty, name = "descriptorA")]
    pub descriptor_a: ValueId,
    #[slot(descriptor_b_ty, name = "descriptorB")]
    pub descriptor_b: ValueId,
    #[slot(matrix_c_ty, name = "matrixC")]
    pub matrix_c: ValueId,
    #[attr(name = "waitGroup", int = "i64", default = "1", optional)]
    pub wait_group: Option<Attribute<'a>>,
    #[attr(name = "transposeA")]
    pub transpose_a: bool,
    #[attr(name = "transposeB")]
    pub transpose_b: bool,
    #[dtype(strip = "nvgpu.warpgroup.descriptor")]
    pub descriptor_a_ty: Type<'a>,
    #[dtype(strip = "nvgpu.warpgroup.descriptor")]
    pub descriptor_b_ty: Type<'a>,
    #[dtype(strip = "nvgpu.warpgroup.accumulator")]
    pub matrix_c_ty: Type<'a>,
    #[dtype(name = "matrixD", strip = "nvgpu.warpgroup.accumulator")]
    pub matrix_d: Type<'a>,
}
