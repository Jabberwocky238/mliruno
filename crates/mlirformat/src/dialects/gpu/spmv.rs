#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.spmv`: SpMV operation
///
/// The `gpu.spmv` operation performs the SpMV operation on the given sparse matrix,
/// dense vectors, and buffer.  The operation expects handles returned by previous
/// sparse operations to construct an environment and the operands for SpMV. The
/// buffer must have been allocated on the device.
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
/// %token = gpu.spmv async [%dep] %spmatA{TRANSPOSE}, %dnX, %dnY : memref<?xf64> into bf16
/// ```
#[mlir::op(
    "gpu.spmv",
    format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $spmatA (`{` $modeA^ `}`)? `,` $dnX `,` $dnY `,` $buffer attr-dict `:` type($buffer) `into` $computeType",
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
        "computeType" = C::Type(None)
    ),
    types("buffer" = Tp::And(&[
        Tp::MemRef,
        Tp::Elem(&Tp::Not(&Tp::Token))
    ]))
)]
pub struct SpMVOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(spmat_a_ty, name = "spmatA")]
    pub spmat_a: ValueId,
    #[slot(dn_x_ty, name = "dnX")]
    pub dn_x: ValueId,
    #[slot(dn_y_ty, name = "dnY")]
    pub dn_y: ValueId,
    #[slot(buffer_ty)]
    pub buffer: ValueId,
    #[attr(name = "modeA", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_a: Option<Attribute<'a>>,
    #[attr(name = "computeType")]
    pub compute_type: Attribute<'a>,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_a_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dn_x_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dn_y_ty: Type<'a>,
    pub buffer_ty: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept spmv_hand {
            input: r#"func.func @f(%t: !gpu.async.token, %a: !gpu.sparse.spmat_handle, %b: !gpu.sparse.spmat_handle, %c: !gpu.sparse.spmat_handle, %x: !gpu.sparse.dntensor_handle, %y: !gpu.sparse.dntensor_handle, %d: !gpu.sparse.spgemmop_handle, %sz: index, %buf: memref<?xf64>, %pos: memref<?xindex>, %crd: memref<?xindex>, %val: memref<?xf64>) {
  %r = gpu.spmv async [%t] %a, %x, %y, %buf : memref<?xf64> into f64
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>) {
    %0 = gpu.spmv async [%arg0] %arg1, %arg4, %arg5, %arg8 : memref<?xf64> into f64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    %0 = "gpu.spmv"(%arg0, %arg1, %arg4, %arg5, %arg8) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, memref<?xf64>) -> !gpu.async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spmv_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    %0 = "gpu.spmv"(%arg1, %arg4, %arg5, %arg8) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, memref<?xf64>) -> !gpu.async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>) {
    %0 = gpu.spmv async %arg1, %arg4, %arg5, %arg8 : memref<?xf64> into f64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    %0 = "gpu.spmv"(%arg1, %arg4, %arg5, %arg8) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, memref<?xf64>) -> !gpu.async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spmv_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    "gpu.spmv"(%arg0, %arg1, %arg4, %arg5, %arg8) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, memref<?xf64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>) {
    gpu.spmv [%arg0] %arg1, %arg4, %arg5, %arg8 : memref<?xf64> into f64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    "gpu.spmv"(%arg0, %arg1, %arg4, %arg5, %arg8) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, memref<?xf64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
