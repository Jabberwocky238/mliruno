#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.single`: single directive
///
/// The single construct specifies that the associated structured block is
/// executed by only one of the threads in the team (not necessarily the
/// master thread), in the context of its implicit task. The other threads
/// in the team, which do not execute the block, wait at an implicit barrier
/// at the end of the single construct.
///
/// The `allocator_vars` and `allocate_vars` parameters are a variadic list of
/// values that specify the memory allocator to be used to obtain storage for
/// private values.
///
/// If `copyprivate` variables and functions are specified, then each thread
/// variable is updated with the variable value of the thread that executed
/// the single region, using the specified copy functions.
///
/// The optional `nowait` attribute, when present, eliminates the implicit
/// barrier at the end of the construct, so the parent operation can make
/// progress even if the child operation has not completed yet.
///
#[mlir::op(
    "omp.single",
    custom,
    verifier,
    traits(AttrSizedOperandSegments),
    ods(
        "nowait" = C::Unit,
        "private_needs_barrier" = C::Unit
    ),
    types(
        "allocate_vars" = Tp::Not(&Tp::Token),
        "allocator_vars" = Tp::Not(&Tp::Token),
        "copyprivate_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "private_vars" = Tp::Not(&Tp::Token)
    )
)]
pub struct SingleOp<'a> {
    #[slot(allocate_vars_ty)]
    pub allocate_vars: Vec<ValueId>,
    #[slot(allocator_vars_ty)]
    pub allocator_vars: Vec<ValueId>,
    #[slot(copyprivate_vars_ty)]
    pub copyprivate_vars: Vec<ValueId>,
    #[slot(private_vars_ty)]
    pub private_vars: Vec<ValueId>,
    pub copyprivate_syms: Option<Attribute<'a>>,
    pub nowait: bool,
    pub private_syms: Option<Attribute<'a>>,
    pub private_needs_barrier: bool,
    pub region: RegionId,
    pub allocate_vars_ty: Vec<Type<'a>>,
    pub allocator_vars_ty: Vec<Type<'a>>,
    pub copyprivate_vars_ty: Vec<Type<'a>>,
    pub private_vars_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for SingleOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::block_args(ssa, op, &["private_vars"])?;
            Ok(())
        })?;
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::allocate(ssa, op)?;
            Ok(())
        })
    }
}

impl<'a> crate::Parse<'a> for SingleOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (mut r, region) = super::parse_construct(p, <Self as mlircontext::Op>::SPEC.name)?;
        let (allocate_vars, allocate_vars_ty) = r.take("allocate_vars");
        let (allocator_vars, allocator_vars_ty) = r.take("allocator_vars");
        let (copyprivate_vars, copyprivate_vars_ty) = r.take("copyprivate_vars");
        let (private_vars, private_vars_ty) = r.take("private_vars");
        if let Some(g) = r.left() {
            return p.err(alloc::format!("`omp.single` has no operands `{g}`"));
        }
        let Some(region) = region else { return p.err("expected a region") };
        let mut props = core::mem::take(&mut r.props);
        props.extend(p.opt_dict()?);
        let mut op = SingleOp::default();
        let attrs = op.take_inherent(props);
        let loc = p.opt_loc()?;
        let parts = SingleOpParts { allocate_vars, allocator_vars, copyprivate_vars, private_vars, region, allocate_vars_ty, allocator_vars_ty, copyprivate_vars_ty, private_vars_ty };
        Ok((op, SingleOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for SingleOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = SingleOp::parts(p.ssa(), op);
        let v = super::View::new(p, op, &[("allocate_vars", &parts.allocate_vars[..]), ("allocator_vars", &parts.allocator_vars[..]), ("copyprivate_vars", &parts.copyprivate_vars[..]), ("private_vars", &parts.private_vars[..])]);
        super::print_construct(&v, op, p, <Self as mlircontext::Op>::SPEC.name, Some(parts.region))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept single_accept_0 {
            input: r#"llvm.func @single(%x: i32, %y: i32, %zaddr: !llvm.ptr) {
  %a = llvm.sub %x, %y : i32
  llvm.store %a, %zaddr : i32, !llvm.ptr
  omp.single {
    %z = llvm.add %x, %y : i32
    llvm.store %z, %zaddr : i32, !llvm.ptr
    omp.terminator
  }
  %b = llvm.mul %x, %y : i32
  llvm.store %b, %zaddr : i32, !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @single(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr) {
    %0 = llvm.sub %arg0, %arg1 : i32
    llvm.store %0, %arg2 : i32, !llvm.ptr
    omp.single {
      %2 = llvm.add %arg0, %arg1 : i32
      llvm.store %2, %arg2 : i32, !llvm.ptr
      omp.terminator
    }
    %1 = llvm.mul %arg0, %arg1 : i32
    llvm.store %1, %arg2 : i32, !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "single", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr):
    %0 = "llvm.sub"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%0, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.single"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      %2 = "llvm.add"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%2, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    %1 = "llvm.mul"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%1, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept single_accept_1 {
            input: r#"llvm.func @single_nowait(%x: i32, %y: i32, %zaddr: !llvm.ptr) {
  %a = llvm.sub %x, %y : i32
  llvm.store %a, %zaddr : i32, !llvm.ptr
  omp.single nowait {
    %z = llvm.add %x, %y : i32
    llvm.store %z, %zaddr : i32, !llvm.ptr
    omp.terminator
  }
  %t = llvm.mul %x, %y : i32
  llvm.store %t, %zaddr : i32, !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @single_nowait(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr) {
    %0 = llvm.sub %arg0, %arg1 : i32
    llvm.store %0, %arg2 : i32, !llvm.ptr
    omp.single nowait {
      %2 = llvm.add %arg0, %arg1 : i32
      llvm.store %2, %arg2 : i32, !llvm.ptr
      omp.terminator
    }
    %1 = llvm.mul %arg0, %arg1 : i32
    llvm.store %1, %arg2 : i32, !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "single_nowait", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr):
    %0 = "llvm.sub"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%0, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.single"() <{nowait, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      %2 = "llvm.add"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%2, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    %1 = "llvm.mul"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%1, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept single_accept_2 {
            input: r#"llvm.func @copy_i32(!llvm.ptr, !llvm.ptr)
llvm.func @copy_f32(!llvm.ptr, !llvm.ptr)

llvm.func @single_copyprivate(%ip: !llvm.ptr, %fp: !llvm.ptr) {
  omp.single copyprivate(%ip -> @copy_i32 : !llvm.ptr, %fp -> @copy_f32 : !llvm.ptr) {
    %i = llvm.load %ip : !llvm.ptr -> i32
    %i2 = llvm.add %i, %i : i32
    llvm.store %i2, %ip : i32, !llvm.ptr
    %f = llvm.load %fp : !llvm.ptr -> f32
    %f2 = llvm.fadd %f, %f : f32
    llvm.store %f2, %fp : f32, !llvm.ptr
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @copy_i32(!llvm.ptr, !llvm.ptr)
  llvm.func @copy_f32(!llvm.ptr, !llvm.ptr)
  llvm.func @single_copyprivate(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    omp.single copyprivate(%arg0 -> @copy_i32 : !llvm.ptr, %arg1 -> @copy_f32 : !llvm.ptr) {
      %0 = llvm.load %arg0 : !llvm.ptr -> i32
      %1 = llvm.add %0, %0 : i32
      llvm.store %1, %arg0 : i32, !llvm.ptr
      %2 = llvm.load %arg1 : !llvm.ptr -> f32
      %3 = llvm.fadd %2, %2 : f32
      llvm.store %3, %arg1 : f32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "copy_i32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "copy_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "single_copyprivate", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    "omp.single"(%arg0, %arg1) <{copyprivate_syms = [@copy_i32, @copy_f32], operandSegmentSizes = array<i32: 0, 0, 2, 0>}> ({
      %0 = "llvm.load"(%arg0) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %1 = "llvm.add"(%0, %0) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%1, %arg0) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      %2 = "llvm.load"(%arg1) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
      %3 = "llvm.fadd"(%2, %2) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
      "llvm.store"(%3, %arg1) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept single_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "single", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr):
    %0 = "llvm.sub"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%0, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.single"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, private_needs_barrier = unit}> ({
      %2 = "llvm.add"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%2, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    %1 = "llvm.mul"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%1, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @single(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr) {
    %0 = llvm.sub %arg0, %arg1 : i32
    llvm.store %0, %arg2 : i32, !llvm.ptr
    omp.single {
      %2 = llvm.add %arg0, %arg1 : i32
      llvm.store %2, %arg2 : i32, !llvm.ptr
      omp.terminator
    }
    %1 = llvm.mul %arg0, %arg1 : i32
    llvm.store %1, %arg2 : i32, !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "single", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr):
    %0 = "llvm.sub"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%0, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.single"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, private_needs_barrier}> ({
      %2 = "llvm.add"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%2, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    %1 = "llvm.mul"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%1, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept single_cover_1 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "single", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr):
    %0 = "llvm.sub"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%0, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.single"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, private_syms = []}> ({
      %2 = "llvm.add"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%2, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    %1 = "llvm.mul"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%1, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @single(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr) {
    %0 = llvm.sub %arg0, %arg1 : i32
    llvm.store %0, %arg2 : i32, !llvm.ptr
    omp.single {
      %2 = llvm.add %arg0, %arg1 : i32
      llvm.store %2, %arg2 : i32, !llvm.ptr
      omp.terminator
    }
    %1 = llvm.mul %arg0, %arg1 : i32
    llvm.store %1, %arg2 : i32, !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "single", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr):
    %0 = "llvm.sub"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%0, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.single"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, private_syms = []}> ({
      %2 = "llvm.add"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%2, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    %1 = "llvm.mul"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%1, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify single_cover_2 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "single", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr):
    %0 = "llvm.sub"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%0, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.single"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>}> ({
      %2 = "llvm.add"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%2, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    %1 = "llvm.mul"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%1, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expected equal sizes for allocate and allocator variables"#,
        }
        reject_verify single_cover_3 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "single", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr):
    %0 = "llvm.sub"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%0, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.single"(%arg0) <{operandSegmentSizes = array<i32: 0, 1, 0, 0>}> ({
      %2 = "llvm.add"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%2, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    %1 = "llvm.mul"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%1, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expected equal sizes for allocate and allocator variables"#,
        }
        reject_verify single_cover_4 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "single", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr):
    %0 = "llvm.sub"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%0, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.single"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      %2 = "llvm.add"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%2, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    %1 = "llvm.mul"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%1, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'omp.single' op expected at least 1 entry block argument(s)"#,
        }
    }
}
