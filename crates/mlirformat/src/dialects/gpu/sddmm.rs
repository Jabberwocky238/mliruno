#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.sddmm`: SDDMM operation
///
/// The `gpu.sddmm` operation performs the SDDMM operation on the given sparse and
/// dense matrices, and buffer.  The operation expects handles returned by previous
/// sparse operations to construct an environment and the operands for SDDMM. The
/// buffer must have been allocated on the device.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a !gpu.async.token in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %token = gpu.sddmm async [%dep] %dnmatA{TRANSPOSE}, %dnmatB{TRANSPOSE}, %spmatC, %buffer into f32
/// ```
///
/// The matrix arguments can also be associated with one of the following
/// operators: NON_TRANSPOSE, TRANSPOSE, CONJUGATE_TRANSPOSE. The default value
/// is NON_TRANSPOSE.
#[mlir::op(
    "gpu.sddmm",
    format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $dnmatA (`{` $modeA^ `}`)? `,` $dnmatB (`{` $modeB^ `}`)? `,` $spmatC `,` $buffer attr-dict `:` type($buffer) `into` $computeType",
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
    ),
    types("buffer" = Tp::And(&[
        Tp::MemRef,
        Tp::Elem(&Tp::Not(&Tp::Token))
    ]))
)]
pub struct SDDMMOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(dnmat_a_ty, name = "dnmatA")]
    pub dnmat_a: ValueId,
    #[slot(dnmat_b_ty, name = "dnmatB")]
    pub dnmat_b: ValueId,
    #[slot(spmat_c_ty, name = "spmatC")]
    pub spmat_c: ValueId,
    #[slot(buffer_ty)]
    pub buffer: ValueId,
    #[attr(name = "modeA", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_a: Option<Attribute<'a>>,
    #[attr(name = "modeB", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_b: Option<Attribute<'a>>,
    #[attr(name = "computeType")]
    pub compute_type: Attribute<'a>,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dnmat_a_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dnmat_b_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_c_ty: Type<'a>,
    pub buffer_ty: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sddmm_hand {
            input: r#"func.func @f(%t: !gpu.async.token, %a: !gpu.sparse.spmat_handle, %b: !gpu.sparse.spmat_handle, %c: !gpu.sparse.spmat_handle, %x: !gpu.sparse.dntensor_handle, %y: !gpu.sparse.dntensor_handle, %d: !gpu.sparse.spgemmop_handle, %sz: index, %buf: memref<?xf64>, %pos: memref<?xindex>, %crd: memref<?xindex>, %val: memref<?xf64>) {
  %r = gpu.sddmm async [%t] %x, %y, %a, %buf : memref<?xf64> into f64
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>) {
    %0 = gpu.sddmm async [%arg0] %arg4, %arg5, %arg1, %arg8 : memref<?xf64> into f64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    %0 = "gpu.sddmm"(%arg0, %arg4, %arg5, %arg1, %arg8) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.async.token, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spmat_handle, memref<?xf64>) -> !gpu.async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sddmm_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    %0 = "gpu.sddmm"(%arg4, %arg5, %arg1, %arg8) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spmat_handle, memref<?xf64>) -> !gpu.async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>) {
    %0 = gpu.sddmm async %arg4, %arg5, %arg1, %arg8 : memref<?xf64> into f64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    %0 = "gpu.sddmm"(%arg4, %arg5, %arg1, %arg8) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spmat_handle, memref<?xf64>) -> !gpu.async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sddmm_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    "gpu.sddmm"(%arg0, %arg4, %arg5, %arg1, %arg8) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.async.token, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spmat_handle, memref<?xf64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>) {
    gpu.sddmm [%arg0] %arg4, %arg5, %arg1, %arg8 : memref<?xf64> into f64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    "gpu.sddmm"(%arg0, %arg4, %arg5, %arg1, %arg8) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.async.token, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spmat_handle, memref<?xf64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
