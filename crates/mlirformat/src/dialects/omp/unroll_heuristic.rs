#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use crate::Read;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `omp.unroll_heuristic(%cli)` (OpenMPDialect.cpp): `-> ()` after it read and left out
#[mlir::op(
    "omp.unroll_heuristic",
    custom,
    types("applyee" = Tp::Dialect("omp.cli"))
)]
pub struct UnrollHeuristicOp<'a> {
    #[slot(applyee_ty)]
    pub applyee: ValueId,
    #[dtype(is = "!omp.cli")]
    pub applyee_ty: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl crate::op::Print for UnrollHeuristicOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char('(')?;
        p.value(self.applyee)?;
        p.write_char(')')?;
        p.attr_dict("", &self.attrs, &[])
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for UnrollHeuristicOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for UnrollHeuristicOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        p.expect("(")?;
        let applyee = p.value()?;
        p.expect(")")?;
        if p.eat("->") {
            p.expect("(")?;
            p.expect(")")?;
        }
        let attrs = p.opt_dict()?;
        let applyee_ty = Type::from_text("!omp.cli").or_else(|e| p.err(e.msg))?.owned();
        let (__applyee, __applyee_ty, __attrs, __loc,) = (applyee, applyee_ty, attrs, p.opt_loc()?,);
        let op = UnrollHeuristicOp { ..Default::default() };
        let state = UnrollHeuristicOp::state(p, UnrollHeuristicOpParts { applyee: __applyee, applyee_ty: __applyee_ty }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept unroll_heuristic_accept_0 {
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
        accept unroll_heuristic_accept_1 {
            input: r#"llvm.func @unroll_heuristic_nested_loop(%ptr: !llvm.ptr, %outer_tc: i32, %inner_tc: i32) -> () {
  %outer_cli = omp.new_cli
  %inner_cli = omp.new_cli
  omp.canonical_loop(%outer_cli) %outer_iv : i32 in range(%outer_tc) {
    omp.canonical_loop(%inner_cli) %inner_iv : i32 in range(%inner_tc) {
      %val = llvm.mlir.constant(42.0 : f32) : f32
      llvm.store %val, %ptr : f32, !llvm.ptr
      omp.terminator
    }
    omp.terminator
  }
  omp.unroll_heuristic(%outer_cli)
  omp.unroll_heuristic(%inner_cli)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @unroll_heuristic_nested_loop(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32) {
    %canonloop = omp.new_cli
    %canonloop_d1 = omp.new_cli
    omp.canonical_loop(%canonloop) %iv : i32 in range(%arg1) {
      omp.canonical_loop(%canonloop_d1) %iv_d1 : i32 in range(%arg2) {
        %0 = llvm.mlir.constant(4.200000e+01 : f32) : f32
        llvm.store %0, %arg0 : f32, !llvm.ptr
        omp.terminator
      }
      omp.terminator
    }
    omp.unroll_heuristic(%canonloop)
    omp.unroll_heuristic(%canonloop_d1)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "unroll_heuristic_nested_loop", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32):
    %0 = "omp.new_cli"() : () -> !omp.cli
    %1 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg1, %0) ({
    ^bb0(%arg3: i32):
      "omp.canonical_loop"(%arg2, %1) ({
      ^bb0(%arg4: i32):
        %2 = "llvm.mlir.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
        "llvm.store"(%2, %arg0) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
        "omp.terminator"() : () -> ()
      }) : (i32, !omp.cli) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "omp.unroll_heuristic"(%0) : (!omp.cli) -> ()
    "omp.unroll_heuristic"(%1) : (!omp.cli) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept unroll_heuristic_accept_2 {
            input: r#"func.func @omp_unroll_heuristic_raw(%tc : i32) -> () {
  %canonloop = "omp.new_cli" () : () -> (!omp.cli)
  "omp.canonical_loop" (%tc, %canonloop) ({
    ^bb0(%iv: i32):
      omp.terminator
  }) : (i32, !omp.cli) -> ()
  "omp.unroll_heuristic" (%canonloop) : (!omp.cli) -> ()
  return
}


func.func @omp_unroll_heuristic_pretty(%tc : i32) -> () {
  %canonloop = omp.new_cli
  omp.canonical_loop(%canonloop) %iv : i32 in range(%tc) {
    omp.terminator
  }
  omp.unroll_heuristic(%canonloop)
  return
}


func.func @omp_unroll_heuristic_nested_pretty(%tc : i32) -> () {
  %cli_outer = omp.new_cli
  %cli_inner = omp.new_cli
  omp.canonical_loop(%cli_outer) %iv_outer : i32 in range(%tc) {
    omp.canonical_loop(%cli_inner) %iv_inner : i32 in range(%tc) {
      omp.terminator
    }
    omp.terminator
  }

  omp.unroll_heuristic(%cli_outer)
  omp.unroll_heuristic(%cli_inner)
  return
}
"#,
            custom: r#"module {
  func.func @omp_unroll_heuristic_raw(%arg0: i32) {
    %canonloop = omp.new_cli
    omp.canonical_loop(%canonloop) %iv : i32 in range(%arg0) {
      omp.terminator
    }
    omp.unroll_heuristic(%canonloop)
    return
  }
  func.func @omp_unroll_heuristic_pretty(%arg0: i32) {
    %canonloop = omp.new_cli
    omp.canonical_loop(%canonloop) %iv : i32 in range(%arg0) {
      omp.terminator
    }
    omp.unroll_heuristic(%canonloop)
    return
  }
  func.func @omp_unroll_heuristic_nested_pretty(%arg0: i32) {
    %canonloop = omp.new_cli
    %canonloop_d1 = omp.new_cli
    omp.canonical_loop(%canonloop) %iv : i32 in range(%arg0) {
      omp.canonical_loop(%canonloop_d1) %iv_d1 : i32 in range(%arg0) {
        omp.terminator
      }
      omp.terminator
    }
    omp.unroll_heuristic(%canonloop)
    omp.unroll_heuristic(%canonloop_d1)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "omp_unroll_heuristic_raw"}> ({
  ^bb0(%arg5: i32):
    %3 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg5, %3) ({
    ^bb0(%arg6: i32):
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "omp.unroll_heuristic"(%3) : (!omp.cli) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "omp_unroll_heuristic_pretty"}> ({
  ^bb0(%arg3: i32):
    %2 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg3, %2) ({
    ^bb0(%arg4: i32):
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "omp.unroll_heuristic"(%2) : (!omp.cli) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "omp_unroll_heuristic_nested_pretty"}> ({
  ^bb0(%arg0: i32):
    %0 = "omp.new_cli"() : () -> !omp.cli
    %1 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg0, %0) ({
    ^bb0(%arg1: i32):
      "omp.canonical_loop"(%arg0, %1) ({
      ^bb0(%arg2: i32):
        "omp.terminator"() : () -> ()
      }) : (i32, !omp.cli) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "omp.unroll_heuristic"(%0) : (!omp.cli) -> ()
    "omp.unroll_heuristic"(%1) : (!omp.cli) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
