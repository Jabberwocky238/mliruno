#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.matrix.column.major.load",
    format = "$data `,` `<` `stride` `=` $stride `>` attr-dict`:` type($res) `from` qualified(type($data)) `stride` type($stride)",
    results(res),
    ods(
        "isVolatile" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "rows" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "columns" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    kinds(
        operands = [
            K::Any,
            K::Integer
        ],
        results = [K::Vector]
    ),
    types(
        "data" = Tp::Dialect("llvm.ptr"),
        "stride" = Tp::Int(
            None,
            Some(Sign::Signless)
        )
    )
)]
pub struct MatrixColumnMajorLoadOp<'a> {
    #[slot(data_ty)]
    pub data: ValueId,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[attr(name = "isVolatile", int = "i1")]
    pub is_volatile: Attribute<'a>,
    #[attr(int = "i32")]
    pub rows: Attribute<'a>,
    #[attr(int = "i32")]
    pub columns: Attribute<'a>,
    pub data_ty: Type<'a>,
    pub stride_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_matrix_column_major_load_written {
            input: r#"func.func @f(%a0: !llvm.ptr, %a1: i32) {
  %r = "llvm.intr.matrix.column.major.load"(%a0, %a1) <{isVolatile = 0 : i1, rows = 0 : i32, columns = 0 : i32}> : (!llvm.ptr, i32) -> vector<4xf32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr, %arg1: i32) {
    %0 = llvm.intr.matrix.column.major.load %arg0, <stride = %arg1> {columns = 0 : i32, isVolatile = false, rows = 0 : i32} : vector<4xf32> from !llvm.ptr stride i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    %0 = "llvm.intr.matrix.column.major.load"(%arg0, %arg1) <{columns = 0 : i32, isVolatile = false, rows = 0 : i32}> : (!llvm.ptr, i32) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
