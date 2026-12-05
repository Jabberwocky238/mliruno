#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ptr.gather`: Gather operation
///
/// The `gather` operation performs conditional loads from multiple memory
/// locations specified by `ptrs` based on a mask `mask`. Elements of the
/// result corresponding to masked-off lanes are taken from the passthrough
/// operand.
///
/// The mask operand is a shaped type of `i1` elements that must have the same
/// shape as the result type.
///
/// Examples:
/// ```mlir
/// // Gather values from multiple memory locations
/// %result = ptr.gather %ptrs, %mask, %passthrough :
///   vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
///
/// // Gather with alignment
/// %result = ptr.gather %ptrs, %mask, %passthrough alignment = 8 :
///   vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
/// ```
#[mlir::op(
    "ptr.gather",
    format = "$ptrs `,` $mask `,` $passthrough (`alignment` `=` $alignment^)? attr-dict `:` type($ptrs) `->` type($result)",
    results(result),
    effects(custom),
    types(
        "ptrs" = Tp::And(&[
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Dialect("ptr.ptr"))
        ]),
        "mask" = Tp::And(&[
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ]),
        "passthrough" = Tp::And(&[
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    matches(
        "result and mask must be compatible" = With(
            "result",
            "mask",
            Xf::I1Shape
        ),
        "all of {result, passthrough} have same type" = Same(
            What::Type,
            &[
                "result",
                "passthrough"
            ]
        ),
        "all of {result, ptrs} have same shape" = Same(
            What::Shape,
            &[
                "result",
                "ptrs"
            ]
        )
    )
)]
pub struct GatherOp<'a> {
    #[slot(ptrs_ty)]
    pub ptrs: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(result)]
    pub passthrough: ValueId,
    #[attr(prop = "?i64", default = "[]")]
    pub alignment: Option<Attribute<'a>>,
    pub ptrs_ty: Type<'a>,
    #[dtype(i1 = result)]
    pub mask_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::MemoryEffectOpInterface<'a> for GatherOp<'a> {
    /// `GatherOp::getEffects` (PtrDialect.cpp): a read of its pointers
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        use crate::EffectInstance as E;
        let _ = &self;
        alloc::vec![E::on(EffectKind::Read, Some(GatherOp::ptrs(ssa, op)))]
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gather_doc {
            input: r#"func.func @f(%ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %mask: vector<4xi1>, %passthrough: vector<4xf32>) {
  // Gather values from multiple memory locations
  %result = ptr.gather %ptrs, %mask, %passthrough :
    vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: vector<4xi1>, %arg2: vector<4xf32>) {
    %0 = ptr.gather %arg0, %arg1, %arg2 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>, vector<4xf32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: vector<4xi1>, %arg2: vector<4xf32>):
    %0 = "ptr.gather"(%arg0, %arg1, %arg2) <{alignment = []}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
