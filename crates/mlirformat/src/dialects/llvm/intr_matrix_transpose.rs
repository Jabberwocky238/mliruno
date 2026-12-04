#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.matrix.transpose",
    format = "$matrix attr-dict `:` type($matrix) `into` type($res)",
    results(res),
    ods(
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
        operands = [K::Vector],
        results = [K::Vector]
    )
)]
pub struct MatrixTransposeOp<'a> {
    #[slot(matrix_ty)]
    pub matrix: ValueId,
    #[attr(int = "i32")]
    pub rows: Attribute<'a>,
    #[attr(int = "i32")]
    pub columns: Attribute<'a>,
    pub matrix_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_matrix_transpose_written {
            input: r#"func.func @f(%a0: vector<4xf32>) {
  %r = "llvm.intr.matrix.transpose"(%a0) <{rows = 0 : i32, columns = 0 : i32}> : (vector<4xf32>) -> vector<4xf32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<4xf32>) {
    %0 = llvm.intr.matrix.transpose %arg0 {columns = 0 : i32, rows = 0 : i32} : vector<4xf32> into vector<4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "llvm.intr.matrix.transpose"(%arg0) <{columns = 0 : i32, rows = 0 : i32}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
