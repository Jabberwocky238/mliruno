#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ptr.masked_load`: Masked load operation
///
/// The `masked_load` operation performs a conditional load from memory based
/// on  a mask. Elements of the result corresponding to masked-off lanes are
/// taken from the passthrough operand.
///
/// The mask operand is a shaped type of `i1` elements that must have the same
/// shape as the result type.
///
/// Examples:
/// ```mlir
/// // Masked load with passthrough on vectors
/// %result = ptr.masked_load %ptr, %mask, %passthrough :
///   !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
///
/// // Masked load with passthrough on tensors
/// %result = ptr.masked_load %ptr, %mask, %passthrough :
///   !ptr.ptr<#ptr.generic_space> -> tensor<4xf32>
/// ```
#[mlir::op(
    "ptr.masked_load",
    format = "$ptr `,` $mask `,` $passthrough (`alignment` `=` $alignment^)? attr-dict `:` qualified(type($ptr)) `->` type($result)",
    results(result),
    effects(custom),
    types(
        "ptr" = Tp::Dialect("ptr.ptr"),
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
        )
    )
)]
pub struct MaskedLoadOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(result)]
    pub passthrough: ValueId,
    #[attr(prop = "?i64", default = "[]")]
    pub alignment: Option<Attribute<'a>>,
    #[dtype(strip = "ptr.ptr")]
    pub ptr_ty: Type<'a>,
    #[dtype(i1 = result)]
    pub mask_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::MemoryEffectOpInterface<'a> for MaskedLoadOp<'a> {
    /// `MaskedLoadOp::getEffects` (PtrDialect.cpp): a read of its pointer
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        use crate::EffectInstance as E;
        let _ = &self;
        alloc::vec![E::on(EffectKind::Read, Some(MaskedLoadOp::ptr(ssa, op)))]
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept masked_load_doc {
            input: r#"func.func @f(%ptr: !ptr.ptr<#ptr.generic_space>, %mask: vector<4xi1>, %passthrough: vector<4xf32>) {
  // Masked load with passthrough on vectors
  %result = ptr.masked_load %ptr, %mask, %passthrough :
    !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: vector<4xi1>, %arg2: vector<4xf32>) {
    %0 = ptr.masked_load %arg0, %arg1, %arg2 : !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, vector<4xi1>, vector<4xf32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: vector<4xi1>, %arg2: vector<4xf32>):
    %0 = "ptr.masked_load"(%arg0, %arg1, %arg2) <{alignment = []}> : (!ptr.ptr<#ptr.generic_space>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
