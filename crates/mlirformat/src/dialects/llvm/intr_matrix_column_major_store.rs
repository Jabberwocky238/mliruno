#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.matrix.column.major.store",
    format = "$matrix `,` $data `,` `<` `stride` `=` $stride `>` attr-dict`:` type($matrix) `to` qualified(type($data)) `stride` type($stride)",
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
    kinds(operands = [
        K::Vector,
        K::Any,
        K::Integer
    ]),
    types(
        "data" = Tp::Dialect("llvm.ptr"),
        "stride" = Tp::Int(
            None,
            Some(Sign::Signless)
        )
    )
)]
pub struct MatrixColumnMajorStoreOp<'a> {
    #[slot(matrix_ty)]
    pub matrix: ValueId,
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
    pub matrix_ty: Type<'a>,
    pub data_ty: Type<'a>,
    pub stride_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_matrix_column_major_store_written {
            input: r#"func.func @f(%a0: vector<4xf32>, %a1: !llvm.ptr, %a2: i32) {
  "llvm.intr.matrix.column.major.store"(%a0, %a1, %a2) <{isVolatile = 0 : i1, rows = 0 : i32, columns = 0 : i32}> : (vector<4xf32>, !llvm.ptr, i32) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<4xf32>, %arg1: !llvm.ptr, %arg2: i32) {
    llvm.intr.matrix.column.major.store %arg0, %arg1, <stride = %arg2> {columns = 0 : i32, isVolatile = false, rows = 0 : i32} : vector<4xf32> to !llvm.ptr stride i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>, !llvm.ptr, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: !llvm.ptr, %arg2: i32):
    "llvm.intr.matrix.column.major.store"(%arg0, %arg1, %arg2) <{columns = 0 : i32, isVolatile = false, rows = 0 : i32}> : (vector<4xf32>, !llvm.ptr, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
