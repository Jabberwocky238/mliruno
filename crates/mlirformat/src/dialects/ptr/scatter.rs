#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ptr.scatter`: Scatter operation
///
/// The `scatter` operation performs a conditional store of a value `value` to
/// multiple memory locations specified by `ptrs` based on a mask `mask`.
///
/// Only elements corresponding to set bits in the mask are written to memory.
/// The mask operand is a shaped type of `i1` elements that must have the same
/// shape as the value being stored.
///
/// Examples:
/// ```mlir
/// // Scatter values to multiple memory locations
/// ptr.scatter %value, %ptrs, %mask :
///   vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
///
/// // Scatter with alignment
/// ptr.scatter %value, %ptrs, %mask alignment = 8 :
///   vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
/// ```
#[mlir::op(
    "ptr.scatter",
    format = "$value `,` $ptrs `,` $mask (`alignment` `=` $alignment^)? attr-dict `:` type($value) `,` type($ptrs)",
    effects(custom),
    types(
        "value" = Tp::And(&[
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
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
        ])
    ),
    matches(
        "value and mask must be compatible" = With(
            "value",
            "mask",
            Xf::I1Shape
        ),
        "all of {value, ptrs} have same shape" = Same(
            What::Shape,
            &[
                "value",
                "ptrs"
            ]
        )
    )
)]
pub struct ScatterOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(ptrs_ty)]
    pub ptrs: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[attr(prop = "?i64", default = "[]")]
    pub alignment: Option<Attribute<'a>>,
    pub value_ty: Type<'a>,
    pub ptrs_ty: Type<'a>,
    #[dtype(i1 = value_ty)]
    pub mask_ty: Type<'a>,
}

impl<'a> crate::MemoryEffectOpInterface<'a> for ScatterOp<'a> {
    /// `ScatterOp::getEffects` (PtrDialect.cpp): a write of its pointers
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        use crate::EffectInstance as E;
        let _ = &self;
        alloc::vec![E::on(EffectKind::Write, Some(ScatterOp::ptrs(ssa, op)))]
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept scatter_doc {
            input: r#"func.func @f(%value: vector<4xf32>, %ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %mask: vector<4xi1>) {
  // Scatter values to multiple memory locations
  ptr.scatter %value, %ptrs, %mask :
    vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>

  // Scatter with alignment
  ptr.scatter %value, %ptrs, %mask alignment = 8 :
    vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<4xf32>, %arg1: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg2: vector<4xi1>) {
    ptr.scatter %arg0, %arg1, %arg2 : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
    ptr.scatter %arg0, %arg1, %arg2 alignment = 8 : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg2: vector<4xi1>):
    "ptr.scatter"(%arg0, %arg1, %arg2) <{alignment = []}> : (vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>) -> ()
    "ptr.scatter"(%arg0, %arg1, %arg2) <{alignment = [8]}> : (vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
