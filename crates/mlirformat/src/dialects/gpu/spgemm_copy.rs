#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.spgemm_copy`: SpGEMM copy operation
///
/// The `gpu.spgemm_copy` operation copies the sparse matrix result of
/// a SpGEMM computation.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a `!gpu.async.token` in addition to the environment.
///
/// Example:
///
/// ```mlir
/// gpu.spgemm_copy %spmatA, %spmatB, %spmatC, %spgemmDesc: f32
/// ```
///
/// The matrix arguments can also be associated with one of the following
/// operators: NON_TRANSPOSE, TRANSPOSE, CONJUGATE_TRANSPOSE. The default value
/// is NON_TRANSPOSE.
#[mlir::op(
    "gpu.spgemm_copy",
    format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $spmatA (`{` $modeA^ `}`)? `,` $spmatB (`{` $modeB^ `}`)? `,` $spmatC `,` $desc attr-dict `:` $computeType",
    results(async_token),
    ods(
        "modeA" = C::DialectCases(
            "gpu.mat_transpose_mode",
            Pick::OneOf(&[
                "NON_TRANSPOSE",
                "TRANSPOSE",
                "CONJUGATE_TRANSPOSE"
            ])
        ),
        "modeB" = C::DialectCases(
            "gpu.mat_transpose_mode",
            Pick::OneOf(&[
                "NON_TRANSPOSE",
                "TRANSPOSE",
                "CONJUGATE_TRANSPOSE"
            ])
        ),
        "computeType" = C::Type(None)
    )
)]
pub struct SpGEMMCopyOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(desc_ty)]
    pub desc: ValueId,
    #[slot(spmat_a_ty, name = "spmatA")]
    pub spmat_a: ValueId,
    #[slot(spmat_b_ty, name = "spmatB")]
    pub spmat_b: ValueId,
    #[slot(spmat_c_ty, name = "spmatC")]
    pub spmat_c: ValueId,
    #[attr(name = "modeA", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_a: Option<Attribute<'a>>,
    #[attr(name = "modeB", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_b: Option<Attribute<'a>>,
    #[attr(name = "computeType")]
    pub compute_type: Attribute<'a>,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spgemmop_handle")]
    pub desc_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_a_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_b_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_c_ty: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept spgemm_copy_doc {
            input: r#"func.func @f(%spmatA: !gpu.sparse.spmat_handle, %spmatB: !gpu.sparse.spmat_handle, %spmatC: !gpu.sparse.spmat_handle, %spgemmDesc: !gpu.sparse.spgemmop_handle) {
  gpu.spgemm_copy %spmatA, %spmatB, %spmatC, %spgemmDesc: f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.sparse.spmat_handle, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spgemmop_handle) {
    gpu.spgemm_copy  %arg0, %arg1, %arg2, %arg3 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spgemmop_handle) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.sparse.spmat_handle, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spgemmop_handle):
    "gpu.spgemm_copy"(%arg3, %arg0, %arg1, %arg2) <{computeType = f32, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.sparse.spgemmop_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify spgemm_copy_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spgemmop_handle) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.sparse.spmat_handle, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spgemmop_handle):
    "gpu.spgemm_copy"(%arg0, %arg3, %arg0, %arg1, %arg2) <{computeType = f32, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.sparse.spmat_handle, !gpu.sparse.spgemmop_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'gpu.spgemm_copy' op operand #0 must be variadic of async token type, but got '!gpu.sparse.spmat_handle'"#,
        }
        reject_verify spgemm_copy_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spgemmop_handle) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.sparse.spmat_handle, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spgemmop_handle):
    %rx = "gpu.spgemm_copy"(%arg3, %arg0, %arg1, %arg2) <{computeType = f32, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.sparse.spgemmop_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle) -> (!gpu.sparse.spgemmop_handle)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'gpu.spgemm_copy' op result #0 must be async token type, but got '!gpu.sparse.spgemmop_handle'"#,
        }
    }
}
