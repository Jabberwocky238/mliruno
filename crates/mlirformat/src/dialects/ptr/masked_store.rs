#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ptr.masked_store`: Masked store operation
///
/// The `masked_store` operation performs a conditional store to memory based
/// on  a mask. Only elements corresponding to set bits in the mask are written
/// to memory.
///
/// The mask operand is a shaped type of `i1` elements that must have the same
/// shape as the value being stored.
///
/// Examples:
/// ```mlir
/// // Masked store
/// ptr.masked_store %value, %ptr, %mask :
///   vector<4xf32>, !ptr.ptr<#ptr.generic_space>
///
/// // Masked store with alignment
/// ptr.masked_store %value, %ptr, %mask alignment = 8 :
///   vector<4xf32>, !ptr.ptr<#ptr.generic_space>
/// ```
#[mlir::op(
    "ptr.masked_store",
    format = "$value `,` $ptr `,` $mask (`alignment` `=` $alignment^)? attr-dict `:` type($value) `,` qualified(type($ptr))",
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
        ])
    ),
    matches("value and mask must be compatible" = With(
        "value",
        "mask",
        Xf::I1Shape
    ))
)]
pub struct MaskedStoreOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[attr(prop = "?i64", default = "[]")]
    pub alignment: Option<Attribute<'a>>,
    pub value_ty: Type<'a>,
    #[dtype(strip = "ptr.ptr")]
    pub ptr_ty: Type<'a>,
    #[dtype(i1 = value_ty)]
    pub mask_ty: Type<'a>,
}

impl<'a> crate::MemoryEffectOpInterface<'a> for MaskedStoreOp<'a> {
    /// `MaskedStoreOp::getEffects` (PtrDialect.cpp): a write of its pointer
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        use crate::EffectInstance as E;
        let _ = &self;
        alloc::vec![E::on(EffectKind::Write, Some(MaskedStoreOp::ptr(ssa, op)))]
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept masked_store_doc {
            input: r#"func.func @f(%value: vector<4xf32>, %ptr: !ptr.ptr<#ptr.generic_space>, %mask: vector<4xi1>) {
  // Masked store
  ptr.masked_store %value, %ptr, %mask :
    vector<4xf32>, !ptr.ptr<#ptr.generic_space>

  // Masked store with alignment
  ptr.masked_store %value, %ptr, %mask alignment = 8 :
    vector<4xf32>, !ptr.ptr<#ptr.generic_space>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<4xf32>, %arg1: !ptr.ptr<#ptr.generic_space>, %arg2: vector<4xi1>) {
    ptr.masked_store %arg0, %arg1, %arg2 : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
    ptr.masked_store %arg0, %arg1, %arg2 alignment = 8 : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>, !ptr.ptr<#ptr.generic_space>, vector<4xi1>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: !ptr.ptr<#ptr.generic_space>, %arg2: vector<4xi1>):
    "ptr.masked_store"(%arg0, %arg1, %arg2) <{alignment = []}> : (vector<4xf32>, !ptr.ptr<#ptr.generic_space>, vector<4xi1>) -> ()
    "ptr.masked_store"(%arg0, %arg1, %arg2) <{alignment = [8]}> : (vector<4xf32>, !ptr.ptr<#ptr.generic_space>, vector<4xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
