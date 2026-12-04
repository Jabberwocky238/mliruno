#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.vector.extract",
    format = "$srcvec `[` $pos `]` attr-dict `:` type($res) `from` type($srcvec)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("pos" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(
        operands = [K::Vector],
        results = [K::Vector]
    )
)]
pub struct vector_extract<'a> {
    #[slot(srcvec_ty)]
    pub srcvec: ValueId,
    #[attr(int = "i64")]
    pub pos: Attribute<'a>,
    pub srcvec_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_vector_extract_written {
            input: r#"func.func @f(%a0: vector<4xf32>) {
  %r = "llvm.intr.vector.extract"(%a0) <{pos = 0 : i64}> : (vector<4xf32>) -> vector<4xf32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<4xf32>) {
    %0 = llvm.intr.vector.extract %arg0[0] : vector<4xf32> from vector<4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "llvm.intr.vector.extract"(%arg0) <{pos = 0 : i64}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
