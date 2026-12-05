#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The `load` operation is used to read from memory. A load may be marked as
/// atomic, volatile, and/or nontemporal.
///
/// An atomic load only supports a limited set of value types, and requires
/// an explicit alignment.
///
/// Examples:
/// ```mlir
/// // A volatile load of a float variable.
/// %0 = ptr.load volatile %ptr : !ptr.ptr -> f32
///
/// // A nontemporal load of a float variable.
/// %0 = ptr.load %ptr nontemporal : !ptr.ptr -> f32
///
/// // An atomic load of an integer variable.
/// %0 = ptr.load %ptr atomic monotonic alignment = 8 : !ptr.ptr -> i64
/// ```
///
/// See the following link for more details on the meaning of `alignment`,
/// `volatile_`, `nontemporal`, `invariant`, `invariant_group`, `ordering`,
/// and `syncscope`:
/// https://llvm.org/docs/LangRef.html#load-instruction
#[mlir::op(
    "ptr.load",
    format = "(`volatile` $volatile_^)? $ptr (`atomic` (`syncscope` `(` $syncscope^ `)`)? $ordering^)? oilist(`nontemporal` $nontemporal | `invariant` $invariant | `invariant_group` $invariantGroup | `alignment` `=` $alignment) attr-dict `:` qualified(type($ptr)) `->` type($value)",
    results(value),
    effects(custom),
    ods(
        "volatile_" = C::Unit,
        "nontemporal" = C::Unit,
        "invariant" = C::Unit,
        "invariantGroup" = C::Unit,
        "syncscope" = C::Str
    ),
    types(
        "ptr" = Tp::Dialect("ptr.ptr"),
        "value" = Tp::Not(&Tp::Token)
    )
)]
pub struct LoadOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(prop = "?i64", default = "[]")]
    pub alignment: Option<Attribute<'a>>,
    #[attr(unit_prop)]
    pub volatile_: bool,
    #[attr(unit_prop)]
    pub nontemporal: bool,
    #[attr(unit_prop)]
    pub invariant: bool,
    #[attr(name = "invariantGroup", unit_prop)]
    pub invariant_group: bool,
    #[attr(int = "i32", default = "0")]
    pub ordering: Option<AtomicOrdering>,
    pub syncscope: Option<Attribute<'a>>,
    #[dtype(strip = "ptr.ptr")]
    pub ptr_ty: Type<'a>,
    pub value: Type<'a>,
}

impl<'a> crate::MemoryEffectOpInterface<'a> for LoadOp<'a> {
    /// `LoadOp::getEffects` (PtrDialect.cpp): a read of its pointer; volatile or atomic monotonic or stricter, any memory written and read
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        use crate::EffectInstance as E;
        let mut out = alloc::vec![E::on(EffectKind::Read, Some(LoadOp::ptr(ssa, op)))];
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
        accept load_upstream {
            input: r#"func.func @llvm_load(%arg0: !ptr.ptr<#llvm.address_space<1>>) -> (f32, i32) {
  %0 = ptr.load %arg0 : !ptr.ptr<#llvm.address_space<1>> -> f32
  %1 = ptr.load volatile %arg0 atomic acquire alignment = 4 : !ptr.ptr<#llvm.address_space<1>> -> i32
  return %0, %1 : f32, i32
}

/// Test store operations with llvm.address_space memory space
"#,
            custom: r#"module {
  func.func @llvm_load(%arg0: !ptr.ptr<#llvm.address_space<1>>) -> (f32, i32) {
    %0 = ptr.load %arg0 : !ptr.ptr<#llvm.address_space<1>> -> f32
    %1 = ptr.load volatile %arg0 atomic acquire alignment = 4 : !ptr.ptr<#llvm.address_space<1>> -> i32
    return %0, %1 : f32, i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!ptr.ptr<#llvm.address_space<1>>) -> (f32, i32), sym_name = "llvm_load"}> ({
  ^bb0(%arg0: !ptr.ptr<#llvm.address_space<1>>):
    %0 = "ptr.load"(%arg0) <{alignment = [], invariant = false, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#llvm.address_space<1>>) -> f32
    %1 = "ptr.load"(%arg0) <{alignment = [4], invariant = false, invariantGroup = false, nontemporal = false, ordering = 3 : i32, volatile_}> : (!ptr.ptr<#llvm.address_space<1>>) -> i32
    "func.return"(%0, %1) : (f32, i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_cover_0 {
            input: r#"llvm.func @load_ops(%arg0: !ptr.ptr<#llvm.address_space<0>>) {
  %0 = ptr.load %arg0 : !ptr.ptr<#llvm.address_space<0>> -> f32
  %1 = ptr.load volatile %arg0 : !ptr.ptr<#llvm.address_space<0>> -> f32
  %2 = ptr.load %arg0 nontemporal : !ptr.ptr<#llvm.address_space<0>> -> f32
  %3 = ptr.load %arg0 invariant : !ptr.ptr<#llvm.address_space<0>> -> f32
  %4 = ptr.load %arg0 invariant_group : !ptr.ptr<#llvm.address_space<0>> -> f32
  %5 = ptr.load %arg0 atomic monotonic alignment = 8 : !ptr.ptr<#llvm.address_space<0>> -> i64
  %6 = ptr.load volatile %arg0 atomic syncscope("workgroup") acquire nontemporal alignment = 4 : !ptr.ptr<#llvm.address_space<0>> -> i32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @load_ops(%arg0: !ptr.ptr<#llvm.address_space<0>>) {
    %0 = ptr.load %arg0 : !ptr.ptr<#llvm.address_space<0>> -> f32
    %1 = ptr.load volatile %arg0 : !ptr.ptr<#llvm.address_space<0>> -> f32
    %2 = ptr.load %arg0 nontemporal : !ptr.ptr<#llvm.address_space<0>> -> f32
    %3 = ptr.load %arg0 invariant : !ptr.ptr<#llvm.address_space<0>> -> f32
    %4 = ptr.load %arg0 invariant_group : !ptr.ptr<#llvm.address_space<0>> -> f32
    %5 = ptr.load %arg0 atomic monotonic alignment = 8 : !ptr.ptr<#llvm.address_space<0>> -> i64
    %6 = ptr.load volatile %arg0 atomic syncscope("workgroup") acquire nontemporal alignment = 4 : !ptr.ptr<#llvm.address_space<0>> -> i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (!ptr.ptr<#llvm.address_space<0>>)>, linkage = #llvm.linkage<external>, sym_name = "load_ops", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !ptr.ptr<#llvm.address_space<0>>):
    %0 = "ptr.load"(%arg0) <{alignment = [], invariant = false, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#llvm.address_space<0>>) -> f32
    %1 = "ptr.load"(%arg0) <{alignment = [], invariant = false, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_}> : (!ptr.ptr<#llvm.address_space<0>>) -> f32
    %2 = "ptr.load"(%arg0) <{alignment = [], invariant = false, invariantGroup = false, nontemporal, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#llvm.address_space<0>>) -> f32
    %3 = "ptr.load"(%arg0) <{alignment = [], invariant, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#llvm.address_space<0>>) -> f32
    %4 = "ptr.load"(%arg0) <{alignment = [], invariant = false, invariantGroup, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#llvm.address_space<0>>) -> f32
    %5 = "ptr.load"(%arg0) <{alignment = [8], invariant = false, invariantGroup = false, nontemporal = false, ordering = 2 : i32, volatile_ = false}> : (!ptr.ptr<#llvm.address_space<0>>) -> i64
    %6 = "ptr.load"(%arg0) <{alignment = [4], invariant = false, invariantGroup = false, nontemporal, ordering = 3 : i32, syncscope = "workgroup", volatile_}> : (!ptr.ptr<#llvm.address_space<0>>) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
