#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.spgemm_work_estimation_or_compute`: SpGEMM work estimation operation
///
/// The `gpu.spgemm_work_estimation_or_compute` is used to call
/// cusparseSpGEMM_workEstimation or cusparseSpGEMM_compute. Both of them are
/// for both determining the buffer size and performing the actual computation.
/// The operation expects handles returned by previous sparse operations to
/// construct an environment and the operands for SpGEMM.
/// The buffer must have been allocated on the device.
///
/// C' = alpha * op(A) * op(B) + beta * C
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a `!gpu.async.token` in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %bufferSz, %token = gpu.spgemm_work_estimation_or_compute async [%dep] {COMPUTE}
///                       %desc, %spmatA{NON_TRANSPOSE}, %spmatB{NON_TRANSPOSE},
///                       %spmatC, %spgemmDesc, %c0, %alloc: f32 into
///                       memref<0xi8>
/// ```
///
/// The matrix arguments can also be associated with one of the following
/// operators: NON_TRANSPOSE, TRANSPOSE, CONJUGATE_TRANSPOSE. The default value
/// is NON_TRANSPOSE.
#[mlir::op(
    "gpu.spgemm_work_estimation_or_compute",
    format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) `{` $kind `}` $spmatA (`{` $modeA^ `}`)? `,` $spmatB (`{` $modeB^ `}`)? `,` $spmatC `,` $desc `,` $bufferSz `,` $buffer attr-dict `:` $computeType `into` type($buffer)",
    results(
        buffer_sz_new,
        async_token
    ),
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
        "computeType" = C::Type(None),
        "kind" = C::DialectCases(
            "gpu.spgemm_work_estimation_or_compute_kind",
            Pick::OneOf(&[
                "WORK_ESTIMATION",
                "COMPUTE"
            ])
        )
    ),
    types(
        "bufferSz" = Tp::Index,
        "buffer" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct SpGEMMWorkEstimationOrComputeOp<'a> {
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
    #[slot(buffer_sz_ty, name = "bufferSz")]
    pub buffer_sz: ValueId,
    #[slot(buffer_ty)]
    pub buffer: ValueId,
    #[attr(name = "modeA", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_a: Option<Attribute<'a>>,
    #[attr(name = "modeB", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_b: Option<Attribute<'a>>,
    #[attr(name = "computeType")]
    pub compute_type: Attribute<'a>,
    #[attr(dialect = "gpu<spgemm_work_estimation_or_compute_kind")]
    pub kind: Attribute<'a>,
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
    #[dtype(is = index)]
    pub buffer_sz_ty: Type<'a>,
    pub buffer_ty: Type<'a>,
    #[dtype(name = "bufferSzNew", is = index)]
    pub buffer_sz_new: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept spgemm_work_estimation_or_compute_hand {
            input: r#"func.func @f(%t: !gpu.async.token, %a: !gpu.sparse.spmat_handle, %b: !gpu.sparse.spmat_handle, %c: !gpu.sparse.spmat_handle, %x: !gpu.sparse.dntensor_handle, %y: !gpu.sparse.dntensor_handle, %d: !gpu.sparse.spgemmop_handle, %sz: index, %buf: memref<?xf64>, %pos: memref<?xindex>, %crd: memref<?xindex>, %val: memref<?xf64>) {
  %n, %r = gpu.spgemm_work_estimation_or_compute async [%t] {COMPUTE} %a, %b, %c, %d, %sz, %buf : f64 into memref<?xf64>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>) {
    %bufferSzNew, %asyncToken = gpu.spgemm_work_estimation_or_compute async [%arg0]{COMPUTE} %arg1, %arg2, %arg3, %arg6, %arg7, %arg8 : f64 into memref<?xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    %0:2 = "gpu.spgemm_work_estimation_or_compute"(%arg0, %arg6, %arg1, %arg2, %arg3, %arg7, %arg8) <{computeType = f64, kind = #gpu<spgemm_work_estimation_or_compute_kind COMPUTE>, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.async.token, !gpu.sparse.spgemmop_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, index, memref<?xf64>) -> (index, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spgemm_work_estimation_or_compute_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    %0:2 = "gpu.spgemm_work_estimation_or_compute"(%arg6, %arg1, %arg2, %arg3, %arg7, %arg8) <{computeType = f64, kind = #gpu<spgemm_work_estimation_or_compute_kind COMPUTE>, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.sparse.spgemmop_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, index, memref<?xf64>) -> (index, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>) {
    %bufferSzNew, %asyncToken = gpu.spgemm_work_estimation_or_compute async{COMPUTE} %arg1, %arg2, %arg3, %arg6, %arg7, %arg8 : f64 into memref<?xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    %0:2 = "gpu.spgemm_work_estimation_or_compute"(%arg6, %arg1, %arg2, %arg3, %arg7, %arg8) <{computeType = f64, kind = #gpu<spgemm_work_estimation_or_compute_kind COMPUTE>, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.sparse.spgemmop_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, index, memref<?xf64>) -> (index, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spgemm_work_estimation_or_compute_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    %0 = "gpu.spgemm_work_estimation_or_compute"(%arg0, %arg6, %arg1, %arg2, %arg3, %arg7, %arg8) <{computeType = f64, kind = #gpu<spgemm_work_estimation_or_compute_kind COMPUTE>, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.async.token, !gpu.sparse.spgemmop_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, index, memref<?xf64>) -> (index)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>) {
    %bufferSzNew = gpu.spgemm_work_estimation_or_compute [%arg0]{COMPUTE} %arg1, %arg2, %arg3, %arg6, %arg7, %arg8 : f64 into memref<?xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    %0 = "gpu.spgemm_work_estimation_or_compute"(%arg0, %arg6, %arg1, %arg2, %arg3, %arg7, %arg8) <{computeType = f64, kind = #gpu<spgemm_work_estimation_or_compute_kind COMPUTE>, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.async.token, !gpu.sparse.spgemmop_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, index, memref<?xf64>) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
