#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use crate::Read;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `omp.canonical_loop(%cli) %iv : i32 in range(%n) { .. }` (OpenMPDialect.cpp): the induction
/// variable the entry block's argument, the terminators written
#[mlir::op(
    "omp.canonical_loop",
    custom,
    types(
        "tripCount" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "cli" = Tp::Dialect("omp.cli")
    )
)]
pub struct CanonicalLoopOp<'a> {
    #[slot(trip_count_ty, name = "tripCount")]
    pub trip_count: ValueId,
    #[slot(cli_ty)]
    pub cli: Vec<ValueId>,
    pub region: RegionId,
    pub trip_count_ty: Type<'a>,
    #[dtype(is = "!omp.cli")]
    pub cli_ty: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl crate::op::Print for CanonicalLoopOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let args = p.entry_args(self.region);
        let Some([iv]) = args.as_deref() else { return self.print_generic(p) };
        let iv = iv.value;
        p.op_name(Self::spec().name)?;
        if let Some(c) = self.cli.first() {
            p.write_char('(')?;
            p.value(*c)?;
            p.write_char(')')?;
        }
        p.write_char(' ')?;
        p.value(iv)?;
        write!(p, " : {} in range(", self.trip_count_ty)?;
        p.value(self.trip_count)?;
        p.write_str(") ")?;
        p.region(self.region, false)?;
        p.attr_dict("", &self.attrs, &[])
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for CanonicalLoopOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for CanonicalLoopOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let mut cli = Vec::new();
        if p.eat("(") {
            cli.push(p.value()?);
            p.expect(")")?;
        }
        let iv = String::from(p.sigil('%')?);
        p.expect(":")?;
        let trip_count_ty = p.ty()?;
        p.expect_lit("in")?;
        p.expect_lit("range")?;
        p.expect("(")?;
        let trip_count = p.value()?;
        p.expect(")")?;
        let arg = (Str::from(iv), trip_count_ty.clone(), None);
        let region = p.region_with_entry(vec![arg])?;
        let attrs = p.opt_dict()?;
        let cli_ty = Type::from_text("!omp.cli").or_else(|e| p.err(e.msg))?.owned();
        let (__trip_count, __cli, __region, __trip_count_ty, __cli_ty, __attrs, __loc,) = (trip_count, cli, region, trip_count_ty, cli_ty, attrs, p.opt_loc()?,);
        let op = CanonicalLoopOp { ..Default::default() };
        let state = CanonicalLoopOp::state(CanonicalLoopOpParts { trip_count: __trip_count, cli: __cli, region: __region, trip_count_ty: __trip_count_ty, cli_ty: __cli_ty }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept canonical_loop_accept_0 {
            input: r#"llvm.func @unroll_heuristic_trivial_loop(%ptr: !llvm.ptr, %tc: i32) -> () {
  %literal_cli = omp.new_cli
  omp.canonical_loop(%literal_cli) %iv : i32 in range(%tc) {
    %val = llvm.mlir.constant(42.0 : f32) : f32
    llvm.store %val, %ptr : f32, !llvm.ptr
    omp.terminator
  }
  omp.unroll_heuristic(%literal_cli)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @unroll_heuristic_trivial_loop(%arg0: !llvm.ptr, %arg1: i32) {
    %canonloop = omp.new_cli
    omp.canonical_loop(%canonloop) %iv : i32 in range(%arg1) {
      %0 = llvm.mlir.constant(4.200000e+01 : f32) : f32
      llvm.store %0, %arg0 : f32, !llvm.ptr
      omp.terminator
    }
    omp.unroll_heuristic(%canonloop)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "unroll_heuristic_trivial_loop", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    %0 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg1, %0) ({
    ^bb0(%arg2: i32):
      %1 = "llvm.mlir.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      "llvm.store"(%1, %arg0) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "omp.unroll_heuristic"(%0) : (!omp.cli) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept canonical_loop_accept_1 {
            input: r#"llvm.func @unroll_partial_trivial_loop(%ptr: !llvm.ptr, %tc: i32) -> () {
  %literal_cli = omp.new_cli
  omp.canonical_loop(%literal_cli) %iv : i32 in range(%tc) {
    %val = llvm.mlir.constant(42.0 : f32) : f32
    llvm.store %val, %ptr : f32, !llvm.ptr
    omp.terminator
  }
  omp.unroll_partial(%literal_cli) {unroll_factor = 4 : i64}
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @unroll_partial_trivial_loop(%arg0: !llvm.ptr, %arg1: i32) {
    %canonloop = omp.new_cli
    omp.canonical_loop(%canonloop) %iv : i32 in range(%arg1) {
      %0 = llvm.mlir.constant(4.200000e+01 : f32) : f32
      llvm.store %0, %arg0 : f32, !llvm.ptr
      omp.terminator
    }
    omp.unroll_partial(%canonloop) {unroll_factor = 4 : i64}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "unroll_partial_trivial_loop", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    %0 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg1, %0) ({
    ^bb0(%arg2: i32):
      %1 = "llvm.mlir.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      "llvm.store"(%1, %arg0) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "omp.unroll_partial"(%0) <{unroll_factor = 4 : i64}> : (!omp.cli) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept canonical_loop_accept_2 {
            input: r#"llvm.func @tile_trivial_loop(%baseptr: !llvm.ptr, %tc: i32, %ts: i32) -> () {
  %literal_cli = omp.new_cli
  omp.canonical_loop(%literal_cli) %iv : i32 in range(%tc) {
    %ptr = llvm.getelementptr inbounds %baseptr[%iv] : (!llvm.ptr, i32) -> !llvm.ptr, f32
    %val = llvm.mlir.constant(42.0 : f32) : f32
    llvm.store %val, %ptr : f32, !llvm.ptr
    omp.terminator
  }
  omp.tile <- (%literal_cli) sizes(%ts : i32)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @tile_trivial_loop(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32) {
    %canonloop = omp.new_cli
    omp.canonical_loop(%canonloop) %iv : i32 in range(%arg1) {
      %0 = llvm.getelementptr inbounds %arg0[%iv] : (!llvm.ptr, i32) -> !llvm.ptr, f32
      %1 = llvm.mlir.constant(4.200000e+01 : f32) : f32
      llvm.store %1, %0 : f32, !llvm.ptr
      omp.terminator
    }
    omp.tile  <- (%canonloop) sizes(%arg2 : i32)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "tile_trivial_loop", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32):
    %0 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg1, %0) ({
    ^bb0(%arg3: i32):
      %1 = "llvm.getelementptr"(%arg0, %arg3) <{elem_type = f32, noWrapFlags = 3 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i32) -> !llvm.ptr
      %2 = "llvm.mlir.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      "llvm.store"(%2, %1) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "omp.tile"(%0, %arg2) <{operandSegmentSizes = array<i32: 0, 1, 1>}> : (!omp.cli, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept canonical_loop_cover_0 {
            input: r#"func.func @omp_canonloop_pretty(%tc : i32) -> () {
  omp.canonical_loop %iv : i32 in range(%tc) {
    %newval = llvm.add %iv, %iv: i32
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_canonloop_pretty(%arg0: i32) {
    omp.canonical_loop %iv : i32 in range(%arg0) {
      %0 = llvm.add %iv, %iv : i32
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "omp_canonloop_pretty"}> ({
  ^bb0(%arg0: i32):
    "omp.canonical_loop"(%arg0) ({
    ^bb0(%arg1: i32):
      %0 = "llvm.add"(%arg1, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
