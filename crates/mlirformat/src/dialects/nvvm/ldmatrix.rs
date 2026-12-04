#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.ldmatrix`: cooperative matrix load
#[mlir::op(
    "nvvm.ldmatrix",
    format = "$ptr attr-dict `:` functional-type($ptr, $res)",
    results(res),
    ods(
        "num" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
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
    types(
        "ptr" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(3)
        ]),
        "res" = Tp::Not(&Tp::Token)
    )
)]
pub struct LdMatrixOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(int = "i32")]
    pub num: Attribute<'a>,
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout: Attribute<'a>,
    #[attr(dialect = "nvvm.ld_st_matrix_shape")]
    pub shape: Attribute<'a>,
    #[attr(name = "eltType", dialect = "nvvm.ld_st_matrix_elt_type")]
    pub elt_type: Attribute<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ldmatrix_upstream {
            input: r#"llvm.func @ld_matrix(%arg0: !llvm.ptr<3>) {
  %m16n16_b4_l2t = nvvm.ldmatrix %arg0 {num = 2 : i32, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>,eltType =#nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @ld_matrix(%arg0: !llvm.ptr<3>) {
    %0 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>, layout = #nvvm.mma_layout<col>, num = 2 : i32, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "ld_matrix", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    %0 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>, layout = #nvvm.mma_layout<col>, num = 2 : i32, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>}> : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
