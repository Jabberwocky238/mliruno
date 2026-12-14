use super::*;

#[mlir::op(
    "nvgpu.mma.sp.sync",
    format = "`(` $matrixA`,` $matrixB`,` $matrixC `)` `metadata` `(` $sparseMetadata `)` attr-dict `:` `(` type($matrixA) `,` type($matrixB) `,` type($matrixC) `)` `->` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameAbElement(matrix_a, matrix_b), MmaSparseSync(matrix_a, matrix_b, matrix_c, mma_shape, sparsity_selector, tf32_enabled))
)]
pub struct MmaSparseSyncOp {
    #[name = "matrixA"]
    pub matrix_a: ValueId,
    #[name = "matrixB"]
    pub matrix_b: ValueId,
    #[name = "matrixC"]
    pub matrix_c: ValueId,
    #[name = "sparseMetadata"]
    #[dtype(is = "vector<2xi16>")]
    pub sparse_metadata: ValueId,
    #[name = "mmaShape"]
    pub mma_shape: Attribute<'static>,
    #[name = "sparsitySelector"]
    #[attr(int = "i32", default = "0")]
    pub sparsity_selector: Option<Attribute<'static>>,
    #[name = "tf32Enabled"]
    pub tf32_enabled: bool,
    pub res: Type<'static>,
}
