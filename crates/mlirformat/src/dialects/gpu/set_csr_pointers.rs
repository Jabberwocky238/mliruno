#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.set_csr_pointers`: SpGEMM get size operation
///
/// The `gpu.set_csr_pointers` assigns the given positions, coordinates,
/// and values buffer that reside on the device directly to the given sparse
/// matrix descriptor in csr format.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a `!gpu.async.token` in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %token = gpu.set_csr_pointers async [%dep] %positions, %coordinates, %values
///       : memref<?xf32>, memref<?xindex>, memref<?xindex>
/// ```
#[mlir::op(
    "gpu.set_csr_pointers",
    format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $spmat `,` $positions `,` $coordinates `,` $values attr-dict `:` type($positions) `,` type($coordinates) `,` type($values)",
    results(async_token),
    types(
        "positions" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "coordinates" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "values" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct SetCsrPointersOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(spmat_ty)]
    pub spmat: ValueId,
    #[slot(positions_ty)]
    pub positions: ValueId,
    #[slot(coordinates_ty)]
    pub coordinates: ValueId,
    #[slot(values_ty)]
    pub values: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_ty: Type<'a>,
    pub positions_ty: Type<'a>,
    pub coordinates_ty: Type<'a>,
    pub values_ty: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept set_csr_pointers_hand {
            input: r#"func.func @f(%t: !gpu.async.token, %a: !gpu.sparse.spmat_handle, %b: !gpu.sparse.spmat_handle, %c: !gpu.sparse.spmat_handle, %x: !gpu.sparse.dntensor_handle, %y: !gpu.sparse.dntensor_handle, %d: !gpu.sparse.spgemmop_handle, %sz: index, %buf: memref<?xf64>, %pos: memref<?xindex>, %crd: memref<?xindex>, %val: memref<?xf64>) {
  %r = gpu.set_csr_pointers async [%t] %a, %pos, %crd, %val : memref<?xindex>, memref<?xindex>, memref<?xf64>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>) {
    %0 = gpu.set_csr_pointers async [%arg0] %arg1, %arg9, %arg10, %arg11 : memref<?xindex>, memref<?xindex>, memref<?xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    %0 = "gpu.set_csr_pointers"(%arg0, %arg1, %arg9, %arg10, %arg11) : (!gpu.async.token, !gpu.sparse.spmat_handle, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> !gpu.async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept set_csr_pointers_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    %0 = "gpu.set_csr_pointers"(%arg1, %arg9, %arg10, %arg11) : (!gpu.sparse.spmat_handle, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> !gpu.async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>) {
    %0 = gpu.set_csr_pointers async %arg1, %arg9, %arg10, %arg11 : memref<?xindex>, memref<?xindex>, memref<?xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    %0 = "gpu.set_csr_pointers"(%arg1, %arg9, %arg10, %arg11) : (!gpu.sparse.spmat_handle, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> !gpu.async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept set_csr_pointers_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    "gpu.set_csr_pointers"(%arg0, %arg1, %arg9, %arg10, %arg11) : (!gpu.async.token, !gpu.sparse.spmat_handle, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>) {
    gpu.set_csr_pointers [%arg0] %arg1, %arg9, %arg10, %arg11 : memref<?xindex>, memref<?xindex>, memref<?xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spgemmop_handle, index, memref<?xf64>, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: !gpu.sparse.spmat_handle, %arg2: !gpu.sparse.spmat_handle, %arg3: !gpu.sparse.spmat_handle, %arg4: !gpu.sparse.dntensor_handle, %arg5: !gpu.sparse.dntensor_handle, %arg6: !gpu.sparse.spgemmop_handle, %arg7: index, %arg8: memref<?xf64>, %arg9: memref<?xindex>, %arg10: memref<?xindex>, %arg11: memref<?xf64>):
    "gpu.set_csr_pointers"(%arg0, %arg1, %arg9, %arg10, %arg11) : (!gpu.async.token, !gpu.sparse.spmat_handle, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
