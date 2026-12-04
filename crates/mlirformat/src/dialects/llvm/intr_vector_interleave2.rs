#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "llvm.intr.vector.interleave2",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [
        K::Vector,
        K::Vector
    ]),
    matches("all of {vec1, vec2} have same type" = Same(
        What::Type,
        &[
            "vec1",
            "vec2"
        ]
    ))
)]
pub struct vector_interleave2<'a> {
    #[slot(vec1_ty)]
    pub vec1: ValueId,
    #[slot(vec1_ty)]
    pub vec2: ValueId,
    pub vec1_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_vector_interleave2_upstream {
            input: r#"#alias_scope_domain = #llvm.alias_scope_domain<id = distinct[0]<>, description = "The domain">
#alias_scope = #llvm.alias_scope<id = distinct[0]<>, domain = #alias_scope_domain, description = "The domain">
#alias_scope_domain2 = #llvm.alias_scope_domain<id = "domainid", description = "The domain">
#alias_scope2 = #llvm.alias_scope<id = "stringid", domain = #alias_scope_domain2, description = "The domain">
func.func @vector_interleave2(%vec1: vector<[4]xf16>, %vec2 : vector<[4]xf16>) {
  %0 = "llvm.intr.vector.interleave2"(%vec1, %vec2) : (vector<[4]xf16>, vector<[4]xf16>) -> vector<[8]xf16>
  return
}
"#,
            custom: r#"module {
  func.func @vector_interleave2(%arg0: vector<[4]xf16>, %arg1: vector<[4]xf16>) {
    %0 = "llvm.intr.vector.interleave2"(%arg0, %arg1) : (vector<[4]xf16>, vector<[4]xf16>) -> vector<[8]xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xf16>, vector<[4]xf16>) -> (), sym_name = "vector_interleave2"}> ({
  ^bb0(%arg0: vector<[4]xf16>, %arg1: vector<[4]xf16>):
    %0 = "llvm.intr.vector.interleave2"(%arg0, %arg1) : (vector<[4]xf16>, vector<[4]xf16>) -> vector<[8]xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
