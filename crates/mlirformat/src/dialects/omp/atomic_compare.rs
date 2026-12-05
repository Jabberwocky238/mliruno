#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.atomic.compare`: performs an atomic compare
///
/// This operation performs an atomic compare-and-swap.
///
/// The `atomic compare` construct implements atomic conditional update
/// semantics. The operand `x` is the address of the variable that is being
/// compared and potentially updated. The region describes the comparison
/// and update logic.
///
/// The region has the following structure:
/// ```text
///   omp.atomic.compare {
///     if (x == d) x = e
///     omp.yield
///   }
/// ```
///
/// `hint` is the value of hint (as specified in the hint clause). It is a
/// compile time constant. As the name suggests, this is just a hint for
/// optimization.
///
/// `memory_order` indicates the memory ordering behavior of the construct. It
/// can be one of `seq_cst`, `acq_rel`, `release`, `acquire` or `relaxed`.
///
#[mlir::op(
    "omp.atomic.compare",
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
        "weak" = C::Unit,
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
pub struct AtomicCompareOp<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    pub weak: bool,
    #[attr(int = "i64", default = "0", optional)]
    pub hint: Option<Attribute<'a>>,
    #[attr(dialect = "omp<memoryorderkind")]
    pub memory_order: Option<Attribute<'a>>,
    pub region: RegionId,
    pub x_ty: Type<'a>,
}

impl<'a> crate::Parse<'a> for AtomicCompareOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (mut r, region) = super::parse_construct(p, <Self as mlircontext::Op>::SPEC.name)?;
        let Some((x, x_ty)) = r.one("x") else { return p.err("expected `x`") };
        if let Some(g) = r.left() {
            return p.err(alloc::format!("`omp.atomic.compare` has no operands `{g}`"));
        }
        let Some(region) = region else { return p.err("expected a region") };
        let mut props = core::mem::take(&mut r.props);
        props.extend(p.opt_dict()?);
        let mut op = AtomicCompareOp::default();
        let attrs = op.take_inherent(props);
        let loc = p.opt_loc()?;
        let parts = AtomicCompareOpParts { x, region, x_ty };
        Ok((op, AtomicCompareOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for AtomicCompareOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = AtomicCompareOp::parts(p.ssa(), op);
        let v = super::View::new(p, op, &[("x", core::slice::from_ref(&parts.x))]);
        super::print_construct(&v, op, p, <Self as mlircontext::Op>::SPEC.name, Some(parts.region))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept atomic_compare_accept_0 {
            input: r#"llvm.func @omp_atomic_compare_float_neg_zero(%xf : !llvm.ptr, %ef : f32, %df : f32) {
  omp.atomic.compare %xf : !llvm.ptr {
  ^bb0(%xval : f32):
    %cmp = llvm.fcmp "oeq" %xval, %ef : f32
    %sel = llvm.select %cmp, %df, %xval : i1, f32
    omp.yield(%sel : f32)
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_atomic_compare_float_neg_zero(%arg0: !llvm.ptr, %arg1: f32, %arg2: f32) {
    omp.atomic.compare %arg0 : !llvm.ptr {
    ^bb0(%arg3: f32):
      %0 = llvm.fcmp "oeq" %arg3, %arg1 : f32
      %1 = llvm.select %0, %arg2, %arg3 : i1, f32
      omp.yield(%1 : f32)
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_compare_float_neg_zero", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: f32, %arg2: f32):
    "omp.atomic.compare"(%arg0) ({
    ^bb0(%arg3: f32):
      %0 = "llvm.fcmp"(%arg3, %arg1) <{fastmathFlags = #llvm.fastmath<none>, predicate = 1 : i64}> : (f32, f32) -> i1
      %1 = "llvm.select"(%0, %arg2, %arg3) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, f32, f32) -> f32
      "omp.yield"(%1) : (f32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_compare_accept_1 {
            input: r#"llvm.func @omp_atomic_compare_weak(%x : !llvm.ptr, %e : i32, %d : i32) {
  omp.atomic.compare %x : !llvm.ptr {
  ^bb0(%xval : i32):
    %cmp = llvm.icmp "eq" %xval, %e : i32
    %sel = llvm.select %cmp, %d, %xval : i1, i32
    omp.yield(%sel : i32)
  } {weak}

  omp.atomic.compare memory_order(seq_cst) %x : !llvm.ptr {
  ^bb0(%xval : i32):
    %cmp = llvm.icmp "eq" %xval, %e : i32
    %sel = llvm.select %cmp, %d, %xval : i1, i32
    omp.yield(%sel : i32)
  } {weak}

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_atomic_compare_weak(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32) {
    omp.atomic.compare %arg0 : !llvm.ptr {
    ^bb0(%arg3: i32):
      %0 = llvm.icmp "eq" %arg3, %arg1 : i32
      %1 = llvm.select %0, %arg2, %arg3 : i1, i32
      omp.yield(%1 : i32)
    } {weak}
    omp.atomic.compare memory_order(seq_cst) %arg0 : !llvm.ptr {
    ^bb0(%arg3: i32):
      %0 = llvm.icmp "eq" %arg3, %arg1 : i32
      %1 = llvm.select %0, %arg2, %arg3 : i1, i32
      omp.yield(%1 : i32)
    } {weak}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_compare_weak", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32):
    "omp.atomic.compare"(%arg0) <{weak}> ({
    ^bb0(%arg4: i32):
      %2 = "llvm.icmp"(%arg4, %arg1) <{predicate = 0 : i64}> : (i32, i32) -> i1
      %3 = "llvm.select"(%2, %arg2, %arg4) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i32, i32) -> i32
      "omp.yield"(%3) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "omp.atomic.compare"(%arg0) <{memory_order = #omp<memoryorderkind seq_cst>, weak}> ({
    ^bb0(%arg3: i32):
      %0 = "llvm.icmp"(%arg3, %arg1) <{predicate = 0 : i64}> : (i32, i32) -> i1
      %1 = "llvm.select"(%0, %arg2, %arg3) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i32, i32) -> i32
      "omp.yield"(%1) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
