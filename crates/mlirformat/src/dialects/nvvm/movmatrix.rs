#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.movmatrix`: Warp-level matrix transpose
///
/// Moves a row-major matrix across all threads in a warp, reading elements
/// from source `$src`, and writing the transposed elements to destination
/// `$dst`.
///
/// The `shape` attribute indicates the dimensions of the matrix being
/// transposed. Each matrix element holds 16-bit data as indicated by the
/// `eltType` attribute.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#warp-level-matrix-movmatrix-instruction)
///
/// Example:
/// ```mlir
/// %dst = nvvm.movmatrix %src {shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>,
///                             eltType = #nvvm.ld_st_matrix_elt_type<b16>} : i32
/// ```
#[mlir::op(
    "nvvm.movmatrix",
    format = "$src attr-dict `:` type($src)",
    results(dst),
    traits(NVVMRequiresSM = [750]),
    ods(
        "layout" = C::DialectCases(
            "nvvm.mma_layout",
            Pick::OneOf(&[
                "row",
                "col"
            ])
        ),
        "eltType" = C::DialectCases(
            "nvvm.ld_st_matrix_elt_type",
            Pick::OneOf(&[
                "b16",
                "b8",
                "b8x16.b6x16_p32",
                "b8x16.b4x16_p64"
            ])
        )
    ),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    ),
    types(
        "src" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "dst" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct MovMatrixOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(dialect = "nvvm.ld_st_matrix_shape")]
    pub shape: Attribute<'a>,
    #[attr(dialect = "nvvm.mma_layout", default = "<col>")]
    pub layout: Option<Attribute<'a>>,
    #[attr(name = "eltType", dialect = "nvvm.ld_st_matrix_elt_type")]
    pub elt_type: Attribute<'a>,
    #[dtype(is = i32)]
    pub src_ty: Type<'a>,
    #[dtype(is = i32)]
    pub dst: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept movmatrix_doc {
            input: r#"func.func @f(%src: i32) {
  %dst = nvvm.movmatrix %src {shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>,
                              eltType = #nvvm.ld_st_matrix_elt_type<b16>} : i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    %0 = nvvm.movmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b16>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>} : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "nvvm.movmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>}> : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
