#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.vector.insert",
    format = "$srcvec `,` $dstvec `[` $pos `]` attr-dict `:` type($srcvec) `into` type($res)",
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
        operands = [
            K::Vector,
            K::Vector
        ],
        results = [K::Vector]
    ),
    matches("all of {dstvec, res} have same type" = Same(
        What::Type,
        &[
            "dstvec",
            "res"
        ]
    ))
)]
pub struct vector_insert<'a> {
    #[slot(res)]
    pub dstvec: ValueId,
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
        accept intr_vector_insert_written {
            input: r#"func.func @f(%a0: vector<4xf32>, %a1: vector<4xf32>) {
  %r = "llvm.intr.vector.insert"(%a0, %a1) <{pos = 0 : i64}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<4xf32>, %arg1: vector<4xf32>) {
    %0 = llvm.intr.vector.insert %arg1, %arg0[0] : vector<4xf32> into vector<4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>, vector<4xf32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: vector<4xf32>):
    %0 = "llvm.intr.vector.insert"(%arg0, %arg1) <{pos = 0 : i64}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
