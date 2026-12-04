#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.spmm_buffer_size`: Precompute buffersize for SpMM operation
///
/// The `gpu.spmm_buffer_size` operation returns the buffer size required
/// to perform the SpMM operation on the given sparse and dense matrix.
/// The operation expects handles returned by previous sparse operations
/// to construct an environment and the operands for SpMM.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a !gpu.async.token in addition to the environment.
///
/// The matrix arguments can also be associated with one of the following
/// operators: NON_TRANSPOSE, TRANSPOSE, CONJUGATE_TRANSPOSE. The default value
/// is NON_TRANSPOSE.
///
/// Example:
///
/// ```mlir
/// %bufferszs, %token = gpu.spmm_buffer_size async [%dep] %spmatA{TRANSPOSE}, %dnmatB{TRANSPOSE}, %dnmatC : i64 into f32
/// ```
#[mlir::op("gpu.spmm_buffer_size", format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $spmatA (`{` $modeA^ `}`)? `,` $dnmatB (`{` $modeB^ `}`)? `,` $dnmatC attr-dict `:` type($bufferSzs) `into` $computeType", results(buffer_szs, async_token), segments = "results", traits(AttrSizedResultSegments), ods("modeA" = C::DialectCases("gpu.mat_transpose_mode", Pick::OneOf(&["NON_TRANSPOSE", "TRANSPOSE", "CONJUGATE_TRANSPOSE"])), "modeB" = C::DialectCases("gpu.mat_transpose_mode", Pick::OneOf(&["NON_TRANSPOSE", "TRANSPOSE", "CONJUGATE_TRANSPOSE"])), "computeType" = C::Type(None)))]
pub struct SpMMBufferSizeOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(spmat_a_ty, name = "spmatA")]
    pub spmat_a: ValueId,
    #[slot(dnmat_b_ty, name = "dnmatB")]
    pub dnmat_b: ValueId,
    #[slot(dnmat_c_ty, name = "dnmatC")]
    pub dnmat_c: ValueId,
    #[attr(name = "modeA", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_a: Option<Attribute<'a>>,
    #[attr(name = "modeB", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_b: Option<Attribute<'a>>,
    #[attr(name = "computeType")]
    pub compute_type: Attribute<'a>,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_a_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dnmat_b_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dnmat_c_ty: Type<'a>,
    #[dtype(name = "bufferSzs", is = index)]
    pub buffer_szs: Vec<Type<'a>>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}
