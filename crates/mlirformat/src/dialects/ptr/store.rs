#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The `store` operation is used to write to memory. A store may be marked as
/// atomic, volatile, and/or nontemporal.
///
/// An atomic store only supports a limited set of value types, and requires
/// an explicit alignment.
///
/// Examples:
/// ```mlir
/// // A volatile store of a float variable.
/// ptr.store volatile %val, %ptr : f32, !ptr.ptr
///
/// // A nontemporal store of a float variable.
/// ptr.store %val, %ptr nontemporal : f32, !ptr.ptr
///
/// // An atomic store of an integer variable.
/// ptr.store %val, %ptr atomic monotonic alignment = 8: i64, !ptr.ptr
/// ```
///
/// See the following link for more details on the meaning of `alignment`,
/// `volatile_`, `nontemporal`, `invariant_group`, `ordering`, and `syncscope`:
/// https://llvm.org/docs/LangRef.html#store-instruction
#[mlir::op(
    "ptr.store",
    format = "(`volatile` $volatile_^)? $value `,` $ptr (`atomic` (`syncscope` `(` $syncscope^ `)`)? $ordering^)? oilist(`nontemporal` $nontemporal | `invariant_group` $invariantGroup | `alignment` `=` $alignment) attr-dict `:` type($value) `,` qualified(type($ptr))",
    effects(custom),
    ods(
        "volatile_" = C::Unit,
        "nontemporal" = C::Unit,
        "invariantGroup" = C::Unit,
        "syncscope" = C::Str
    ),
    types(
        "value" = Tp::Not(&Tp::Token),
        "ptr" = Tp::Dialect("ptr.ptr")
    )
)]
pub struct StoreOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(prop = "?i64", default = "[]")]
    pub alignment: Option<Attribute<'a>>,
    #[attr(unit_prop)]
    pub volatile_: bool,
    #[attr(unit_prop)]
    pub nontemporal: bool,
    #[attr(name = "invariantGroup", unit_prop)]
    pub invariant_group: bool,
    #[attr(int = "i32", default = "0")]
    pub ordering: Option<AtomicOrdering>,
    pub syncscope: Option<Attribute<'a>>,
    pub value_ty: Type<'a>,
    #[dtype(strip = "ptr.ptr")]
    pub ptr_ty: Type<'a>,
}

impl<'a> crate::MemoryEffectOpInterface<'a> for StoreOp<'a> {
    /// `StoreOp::getEffects` (PtrDialect.cpp): a write of its pointer; volatile or atomic monotonic or stricter, any memory written and read
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        use crate::EffectInstance as E;
        let mut out = alloc::vec![E::on(EffectKind::Write, Some(StoreOp::ptr(ssa, op)))];
        if self.volatile_ || !matches!(self.ordering, None | Some(AtomicOrdering::NotAtomic) | Some(AtomicOrdering::Unordered)) {
            out.push(E::on(EffectKind::Write, None));
            out.push(E::on(EffectKind::Read, None));
        }
        out
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept store_upstream {
            input: r#"func.func @llvm_store(%arg0: !ptr.ptr<#llvm.address_space<2>>, %arg1: f32, %arg2: i64) {
  ptr.store %arg1, %arg0 : f32, !ptr.ptr<#llvm.address_space<2>>
  ptr.store %arg2, %arg0 atomic release alignment = 8 : i64, !ptr.ptr<#llvm.address_space<2>>
  return
}

/// Test gather operations
"#,
            custom: r#"module {
  func.func @llvm_store(%arg0: !ptr.ptr<#llvm.address_space<2>>, %arg1: f32, %arg2: i64) {
    ptr.store %arg1, %arg0 : f32, !ptr.ptr<#llvm.address_space<2>>
    ptr.store %arg2, %arg0 atomic release alignment = 8 : i64, !ptr.ptr<#llvm.address_space<2>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!ptr.ptr<#llvm.address_space<2>>, f32, i64) -> (), sym_name = "llvm_store"}> ({
  ^bb0(%arg0: !ptr.ptr<#llvm.address_space<2>>, %arg1: f32, %arg2: i64):
    "ptr.store"(%arg1, %arg0) <{alignment = [], invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#llvm.address_space<2>>) -> ()
    "ptr.store"(%arg2, %arg0) <{alignment = [8], invariantGroup = false, nontemporal = false, ordering = 4 : i32, volatile_ = false}> : (i64, !ptr.ptr<#llvm.address_space<2>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_cover_0 {
            input: r#"llvm.func @store_ops(%arg0: !ptr.ptr<#llvm.address_space<0>>, %arg1: f32, %arg2: i64, %arg3: i32) {
  ptr.store %arg1, %arg0 : f32, !ptr.ptr<#llvm.address_space<0>>
  ptr.store volatile %arg1, %arg0 : f32, !ptr.ptr<#llvm.address_space<0>>
  ptr.store %arg1, %arg0 nontemporal : f32, !ptr.ptr<#llvm.address_space<0>>
  ptr.store %arg1, %arg0 invariant_group : f32, !ptr.ptr<#llvm.address_space<0>>
  ptr.store %arg2, %arg0 atomic monotonic alignment = 8 : i64, !ptr.ptr<#llvm.address_space<0>>
  ptr.store volatile %arg3, %arg0 atomic syncscope("workgroup") release nontemporal alignment = 4 : i32, !ptr.ptr<#llvm.address_space<0>>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @store_ops(%arg0: !ptr.ptr<#llvm.address_space<0>>, %arg1: f32, %arg2: i64, %arg3: i32) {
    ptr.store %arg1, %arg0 : f32, !ptr.ptr<#llvm.address_space<0>>
    ptr.store volatile %arg1, %arg0 : f32, !ptr.ptr<#llvm.address_space<0>>
    ptr.store %arg1, %arg0 nontemporal : f32, !ptr.ptr<#llvm.address_space<0>>
    ptr.store %arg1, %arg0 invariant_group : f32, !ptr.ptr<#llvm.address_space<0>>
    ptr.store %arg2, %arg0 atomic monotonic alignment = 8 : i64, !ptr.ptr<#llvm.address_space<0>>
    ptr.store volatile %arg3, %arg0 atomic syncscope("workgroup") release nontemporal alignment = 4 : i32, !ptr.ptr<#llvm.address_space<0>>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (!ptr.ptr<#llvm.address_space<0>>, f32, i64, i32)>, linkage = #llvm.linkage<external>, sym_name = "store_ops", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !ptr.ptr<#llvm.address_space<0>>, %arg1: f32, %arg2: i64, %arg3: i32):
    "ptr.store"(%arg1, %arg0) <{alignment = [], invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#llvm.address_space<0>>) -> ()
    "ptr.store"(%arg1, %arg0) <{alignment = [], invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_}> : (f32, !ptr.ptr<#llvm.address_space<0>>) -> ()
    "ptr.store"(%arg1, %arg0) <{alignment = [], invariantGroup = false, nontemporal, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#llvm.address_space<0>>) -> ()
    "ptr.store"(%arg1, %arg0) <{alignment = [], invariantGroup, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#llvm.address_space<0>>) -> ()
    "ptr.store"(%arg2, %arg0) <{alignment = [8], invariantGroup = false, nontemporal = false, ordering = 2 : i32, volatile_ = false}> : (i64, !ptr.ptr<#llvm.address_space<0>>) -> ()
    "ptr.store"(%arg3, %arg0) <{alignment = [4], invariantGroup = false, nontemporal, ordering = 4 : i32, syncscope = "workgroup", volatile_}> : (i32, !ptr.ptr<#llvm.address_space<0>>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
