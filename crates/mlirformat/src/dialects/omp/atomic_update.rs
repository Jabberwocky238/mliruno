#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.atomic.update`: performs an atomic update
///
/// This operation performs an atomic update.
///
/// The operand `x` is exactly the same as the operand `x` in the OpenMP
/// Standard (OpenMP 5.0, section 2.17.7). It is the address of the variable
/// that is being updated. `x` is atomically read/written.
///
/// The region describes how to update the value of `x`. It takes the value at
/// `x` as an input and must yield the updated value. Only the update to `x` is
/// atomic. Generally the region must have only one instruction, but can
/// potentially have more than one instructions too. The update is sematically
/// similar to a compare-exchange loop based atomic update.
///
/// The syntax of atomic update operation is different from atomic read and
/// atomic write operations. This is because only the host dialect knows how to
/// appropriately update a value. For example, while generating LLVM IR, if
/// there are no special `atomicrmw` instructions for the operation-type
/// combination in atomic update, a compare-exchange loop is generated, where
/// the core update operation is directly translated like regular operations by
/// the host dialect. The front-end must handle semantic checks for allowed
/// operations.
///
/// `hint` is the value of hint (as specified in the hint clause). It is a
/// compile time constant. As the name suggests, this is just a hint for
/// optimization.
///
/// `memory_order` indicates the memory ordering behavior of the construct. It
/// can be one of `seq_cst`, `acq_rel`, `release`, `acquire` or `relaxed`.
///
#[mlir::op(
    "omp.atomic.update",
    custom,
    traits(
        HasRecursiveMemoryEffects,
        SingleBlock,
        SingleBlockImplicitTerminator = YieldOp
    ),
    effects(
        read(operand = 0),
        write(operand = 0)
    ),
    ods(
        "hint" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "memory_order" = C::DialectCases(
            "omp.memoryorderkind",
            Pick::OneOf(&[
                "seq_cst",
                "acq_rel",
                "acquire",
                "release",
                "relaxed"
            ])
        )
    ),
    types("x" = Tp::Or(&[
        Tp::MemRef,
        Tp::Dialect("llvm.ptr")
    ]))
)]
pub struct AtomicUpdateOp<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[attr(dialect = "omp.atomic_control")]
    pub atomic_control: Option<Attribute<'a>>,
    #[attr(int = "i64", default = "0", optional)]
    pub hint: Option<Attribute<'a>>,
    #[attr(dialect = "omp<memoryorderkind")]
    pub memory_order: Option<Attribute<'a>>,
    pub region: RegionId,
    pub x_ty: Type<'a>,
}

impl<'a> crate::Parse<'a> for AtomicUpdateOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (mut r, region) = super::parse_construct(p, <Self as mlircontext::Op>::SPEC.name)?;
        let Some((x, x_ty)) = r.one("x") else { return p.err("expected `x`") };
        if let Some(g) = r.left() {
            return p.err(alloc::format!("`omp.atomic.update` has no operands `{g}`"));
        }
        let Some(region) = region else { return p.err("expected a region") };
        let mut props = core::mem::take(&mut r.props);
        props.extend(p.opt_dict()?);
        let mut op = AtomicUpdateOp::default();
        let attrs = op.take_inherent(props);
        let loc = p.opt_loc()?;
        let parts = AtomicUpdateOpParts { x, region, x_ty };
        Ok((op, AtomicUpdateOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for AtomicUpdateOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = AtomicUpdateOp::parts(p.ssa(), op);
        let v = super::View::new(p, op, &[("x", core::slice::from_ref(&parts.x))]);
        super::print_construct(&v, op, p, <Self as mlircontext::Op>::SPEC.name, Some(parts.region))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept atomic_update_accept_0 {
            input: r#"llvm.func @omp_atomic_update_ordering(%x:!llvm.ptr, %expr: i32) {
  omp.atomic.update %x : !llvm.ptr {
  ^bb0(%xval: i32):
    %newval = llvm.shl %expr, %xval : i32
    omp.yield(%newval : i32)
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_atomic_update_ordering(%arg0: !llvm.ptr, %arg1: i32) {
    omp.atomic.update %arg0 : !llvm.ptr {
    ^bb0(%arg2: i32):
      %0 = llvm.shl %arg1, %arg2 : i32
      omp.yield(%0 : i32)
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_update_ordering", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    "omp.atomic.update"(%arg0) ({
    ^bb0(%arg2: i32):
      %0 = "llvm.shl"(%arg1, %arg2) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "omp.yield"(%0) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_update_accept_1 {
            input: r#"llvm.func @omp_atomic_update_ordering(%x:!llvm.ptr, %expr: i32) {
  omp.atomic.update %x : !llvm.ptr {
  ^bb0(%xval: i32):
    %newval = llvm.shl %xval, %expr : i32
    omp.yield(%newval : i32)
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_atomic_update_ordering(%arg0: !llvm.ptr, %arg1: i32) {
    omp.atomic.update %arg0 : !llvm.ptr {
    ^bb0(%arg2: i32):
      %0 = llvm.shl %arg2, %arg1 : i32
      omp.yield(%0 : i32)
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_update_ordering", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    "omp.atomic.update"(%arg0) ({
    ^bb0(%arg2: i32):
      %0 = "llvm.shl"(%arg2, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "omp.yield"(%0) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_update_accept_2 {
            input: r#"llvm.func @atomic_update_float_intrinsic(%x: !llvm.ptr, %expr: f32) {
  omp.atomic.update %x : !llvm.ptr {
  ^bb0(%xval: f32):
    %newval = "llvm.intr.maxnum"(%xval, %expr) : (f32, f32) -> f32
    omp.yield(%newval : f32)
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @atomic_update_float_intrinsic(%arg0: !llvm.ptr, %arg1: f32) {
    omp.atomic.update %arg0 : !llvm.ptr {
    ^bb0(%arg2: f32):
      %0 = llvm.intr.maxnum(%arg2, %arg1) : (f32, f32) -> f32
      omp.yield(%0 : f32)
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, f32)>, linkage = #llvm.linkage<external>, sym_name = "atomic_update_float_intrinsic", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: f32):
    "omp.atomic.update"(%arg0) ({
    ^bb0(%arg2: f32):
      %0 = "llvm.intr.maxnum"(%arg2, %arg1) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
      "omp.yield"(%0) : (f32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_update_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_update_ordering", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    "omp.atomic.update"(%arg0) <{atomic_control = #omp.atomic_control<ignore_denormal_mode = true, fine_grained_memory = true, remote_memory = true>}> ({
    ^bb0(%arg2: i32):
      %0 = "llvm.shl"(%arg1, %arg2) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "omp.yield"(%0) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @omp_atomic_update_ordering(%arg0: !llvm.ptr, %arg1: i32) {
    omp.atomic.update %arg0 : !llvm.ptr {
    ^bb0(%arg2: i32):
      %0 = llvm.shl %arg1, %arg2 : i32
      omp.yield(%0 : i32)
    } {atomic_control = #omp.atomic_control<ignore_denormal_mode = true, fine_grained_memory = true, remote_memory = true>}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_update_ordering", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    "omp.atomic.update"(%arg0) <{atomic_control = #omp.atomic_control<ignore_denormal_mode = true, fine_grained_memory = true, remote_memory = true>}> ({
    ^bb0(%arg2: i32):
      %0 = "llvm.shl"(%arg1, %arg2) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "omp.yield"(%0) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_update_variant_hand_cover_0 {
            input: r#"func.func @f(%p: !llvm.ptr, %x: i32) {
  omp.atomic.update memory_order(relaxed) %p : !llvm.ptr {
  ^bb0(%v: i32):
    %n = llvm.add %v, %x : i32
    omp.yield(%n : i32)
  }
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr, %arg1: i32) {
    omp.atomic.update memory_order(relaxed) %arg0 : !llvm.ptr {
    ^bb0(%arg2: i32):
      %0 = llvm.add %arg2, %arg1 : i32
      omp.yield(%0 : i32)
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    "omp.atomic.update"(%arg0) <{memory_order = #omp<memoryorderkind relaxed>}> ({
    ^bb0(%arg2: i32):
      %0 = "llvm.add"(%arg2, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "omp.yield"(%0) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
