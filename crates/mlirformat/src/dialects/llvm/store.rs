#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The `store` operation is used to write to memory. A store may be marked as
/// atomic, volatile, and/or nontemporal, and takes a number of optional
/// attributes that specify aliasing information.
///
/// An atomic store only supports a limited set of pointer, integer, and
/// floating point types, and requires an explicit alignment.
///
/// Examples:
/// ```mlir
/// // A volatile store of a float variable.
/// llvm.store volatile %val, %ptr : f32, !llvm.ptr
///
/// // A nontemporal store of a float variable.
/// llvm.store %val, %ptr {nontemporal} : f32, !llvm.ptr
///
/// // An atomic store of an integer variable.
/// llvm.store %val, %ptr atomic monotonic {alignment = 8 : i64}
///     : i64, !llvm.ptr
/// ```
///
/// See the following link for more details:
/// https://llvm.org/docs/LangRef.html#store-instruction
#[mlir::op(
    "llvm.store",
    format = "(`volatile` $volatile_^)? $value `,` $addr (`atomic` (`syncscope` `(` $syncscope^ `)`)? $ordering^)? (`invariant_group` $invariantGroup^)? attr-dict `:` type($value) `,` qualified(type($addr))",
    effects(custom),
    ods(
        "alignment" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "volatile_" = C::Unit,
        "nontemporal" = C::Unit,
        "invariantGroup" = C::Unit,
        "ordering" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: Some(&[
                0,
                1,
                2,
                4,
                5,
                6,
                7
            ])
        },
        "syncscope" = C::Str
    ),
    types("addr" = Tp::Dialect("llvm.ptr"))
)]
pub struct StoreOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    pub volatile_: bool,
    pub nontemporal: bool,
    #[attr(name = "invariantGroup")]
    pub invariant_group: bool,
    #[attr(int = "i64", default = "0")]
    pub ordering: Option<AtomicOrdering>,
    pub syncscope: Option<Attribute<'a>>,
    pub access_groups: Option<Attribute<'a>>,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    pub value_ty: Type<'a>,
    pub addr_ty: Type<'a>,
}


impl<'a> crate::MemoryEffectOpInterface<'a> for StoreOp<'a> {
    /// `StoreOp::getEffects` (LLVMDialect.cpp): a write of its address; volatile or atomic monotonic or stricter, any memory read and written
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        crate::interfaces::llvm_access_effects(EffectKind::Write, StoreOp::addr(ssa, op), self.volatile_, !matches!(self.ordering, None | Some(super::AtomicOrdering::NotAtomic) | Some(super::AtomicOrdering::Unordered)))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept store_accept_0 {
            input: r#"llvm.func @llvm.store(%a: !llvm.ptr<1>, %val: i32) {
  llvm.store %val, %a {cache_control=#xevm.store_cache_control<L1wt_L2uc_L3wb>} : i32, !llvm.ptr<1>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @llvm.store(%arg0: !llvm.ptr<1>, %arg1: i32) {
    llvm.store %arg1, %arg0 {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : i32, !llvm.ptr<1>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm.store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{ordering = 0 : i64}> {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : (i32, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_accept_1 {
            input: r#"llvm.func @task_plain(%x : !llvm.ptr) {
  omp.task {
    %c1 = llvm.mlir.constant(1 : i32) : i32
    llvm.store %c1, %x : i32, !llvm.ptr
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @task_plain(%arg0: !llvm.ptr) {
    omp.task {
      %0 = llvm.mlir.constant(1 : i32) : i32
      llvm.store %0, %arg0 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "task_plain", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.task"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
      "llvm.store"(%0, %arg0) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_accept_2 {
            input: r#"llvm.func @store_out_of_bounds(%arg : i64) {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.alloca %0 x i32 : (i32) -> !llvm.ptr
  llvm.store %arg, %1 : i64, !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @store_out_of_bounds(%arg0: i64) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x i32 : (i32) -> !llvm.ptr
    llvm.store %arg0, %1 : i64, !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64)>, linkage = #llvm.linkage<external>, sym_name = "store_out_of_bounds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i64):
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.alloca"(%0) <{elem_type = i32}> : (i32) -> !llvm.ptr
    "llvm.store"(%arg0, %1) <{ordering = 0 : i64}> : (i64, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm.store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{ordering = 0 : i64, alignment = 0 : i64}> {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : (i32, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @llvm.store(%arg0: !llvm.ptr<1>, %arg1: i32) {
    llvm.store %arg1, %arg0 {alignment = 0 : i64, cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : i32, !llvm.ptr<1>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm.store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{alignment = 0 : i64, ordering = 0 : i64}> {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : (i32, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_cover_1 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm.store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{ordering = 0 : i64, invariantGroup = unit}> {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : (i32, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @llvm.store(%arg0: !llvm.ptr<1>, %arg1: i32) {
    llvm.store %arg1, %arg0 invariant_group {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : i32, !llvm.ptr<1>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm.store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{invariantGroup, ordering = 0 : i64}> {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : (i32, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_cover_2 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm.store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{ordering = 0 : i64, nontemporal = unit}> {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : (i32, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @llvm.store(%arg0: !llvm.ptr<1>, %arg1: i32) {
    llvm.store %arg1, %arg0 {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>, nontemporal} : i32, !llvm.ptr<1>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm.store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{nontemporal, ordering = 0 : i64}> {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : (i32, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_cover_3 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm.store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{ordering = 0 : i64, volatile_ = unit}> {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : (i32, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @llvm.store(%arg0: !llvm.ptr<1>, %arg1: i32) {
    llvm.store volatile %arg1, %arg0 {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : i32, !llvm.ptr<1>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm.store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{ordering = 0 : i64, volatile_}> {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : (i32, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_cover_4 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm.store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{ordering = 0 : i64, access_groups = []}> {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : (i32, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @llvm.store(%arg0: !llvm.ptr<1>, %arg1: i32) {
    llvm.store %arg1, %arg0 {access_groups = [], cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : i32, !llvm.ptr<1>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm.store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{access_groups = [], ordering = 0 : i64}> {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : (i32, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_cover_5 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm.store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{ordering = 0 : i64, alias_scopes = []}> {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : (i32, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @llvm.store(%arg0: !llvm.ptr<1>, %arg1: i32) {
    llvm.store %arg1, %arg0 {alias_scopes = [], cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : i32, !llvm.ptr<1>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm.store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{alias_scopes = [], ordering = 0 : i64}> {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : (i32, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_cover_6 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm.store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{ordering = 0 : i64, noalias_scopes = []}> {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : (i32, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @llvm.store(%arg0: !llvm.ptr<1>, %arg1: i32) {
    llvm.store %arg1, %arg0 {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>, noalias_scopes = []} : i32, !llvm.ptr<1>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm.store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{noalias_scopes = [], ordering = 0 : i64}> {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : (i32, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_cover_7 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm.store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{ordering = 0 : i64, tbaa = []}> {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : (i32, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @llvm.store(%arg0: !llvm.ptr<1>, %arg1: i32) {
    llvm.store %arg1, %arg0 {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>, tbaa = []} : i32, !llvm.ptr<1>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm.store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{ordering = 0 : i64, tbaa = []}> {cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>} : (i32, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_variant_hand_cover_0 {
            input: r#"llvm.func @f(%p: !llvm.ptr, %x: i32) {
  llvm.store %x, %p atomic syncscope("agent") release {alignment = 4 : i64} : i32, !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @f(%arg0: !llvm.ptr, %arg1: i32) {
    llvm.store %arg1, %arg0 atomic syncscope("agent") release {alignment = 4 : i64} : i32, !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    "llvm.store"(%arg1, %arg0) <{alignment = 4 : i64, ordering = 5 : i64, syncscope = "agent"}> : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
