#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Read;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

use alloc::format;

// ---- from shape_ops.rs ----

/// `shape.assuming %w -> (types) { .. } {attrs}`: the terminator left out where nothing is yielded
#[mlir::op(
    "shape.assuming",
    custom,
    results(results),
    traits(
        HasRecursiveMemoryEffects,
        SingleBlock,
        SingleBlockImplicitTerminator = crate::dialects::shape::AssumingYieldOp
    ),
    types(
        "witness" = Tp::Dialect("shape.witness"),
        "results" = Tp::Not(&Tp::Token)
    ),
    verifier
)]
pub struct AssumingOp<'a> {
    #[slot(witness_ty)]
    pub witness: ValueId,
    #[region(name = "doRegion")]
    pub do_region: RegionId,
    #[dtype(is = "!shape.witness")]
    pub witness_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for AssumingOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.witness)?;
        if !self.results.is_empty() {
            write!(p, " -> ({})", Sep(&self.results, ", "))?;
        }
        p.write_char(' ')?;
        if self.results.is_empty() {
            p.region_body(self.do_region, "shape.assuming_yield")?;
        } else {
            p.region(self.do_region, false)?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for AssumingOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for AssumingOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let witness = p.value()?;
        let results = if p.eat("->") { p.results_ty()? } else { Vec::new() };
        let do_region = p.region()?;
        p.close_region(do_region, "shape.assuming_yield");
        let witness_ty = Type::from_text("!shape.witness").or_else(|e| p.err(e.msg))?;
        let (__witness, __do_region, __witness_ty, __results, __attrs, __loc,) = (witness, do_region, witness_ty, results, p.opt_dict()?, p.opt_loc()?,);
        let op = AssumingOp { ..Default::default() };
        let state = AssumingOp::state(p, AssumingOpParts { witness: __witness, do_region: __do_region, witness_ty: __witness_ty, results: __results }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for AssumingOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            // the region's `shape.assuming_yield` gives the op's results
            let (Some(ir), Some(r)) = (Some(v.ssa()), v.ssa().regions(op).first()) else { return Ok(()) };
            if let Some(b) = ir.blocks(*r).first()
                && let Some(y) = ir.node(*b).ops.last()
                && y.name == "shape.assuming_yield"
                && y.operands.len() != v.ssa().results(op).len()
            {
                return Err(format!(
                    "along control flow edge from Operation shape.assuming_yield to Operation shape.assuming: region branch point has {} operands, but region successor needs {} inputs",
                    y.operands.len(),
                    v.ssa().results(op).len()
                ));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept assuming_upstream {
            input: r#"func.func @test_constraints() {
  %0 = shape.const_shape [] : !shape.shape
  %1 = shape.const_shape [1, 2, 3] : !shape.shape
  %true = arith.constant true
  %w0 = shape.cstr_broadcastable %0, %1 : !shape.shape, !shape.shape
  %w1 = shape.cstr_eq %0, %1 : !shape.shape, !shape.shape
  %w2 = shape.const_witness true
  %w3 = shape.const_witness false
  %w4 = shape.cstr_require %true, "msg"
  %w_all = shape.assuming_all %w0, %w1, %w2, %w3, %w4
  shape.assuming %w_all -> !shape.shape {
    %2 = "shape.any"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.shape
    shape.assuming_yield %2 : !shape.shape
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_constraints() {
    %0 = shape.const_shape [] : !shape.shape
    %1 = shape.const_shape [1, 2, 3] : !shape.shape
    %true = arith.constant true
    %2 = shape.cstr_broadcastable %0, %1 : !shape.shape, !shape.shape
    %3 = shape.cstr_eq %0, %1 : !shape.shape, !shape.shape
    %4 = shape.const_witness true
    %5 = shape.const_witness false
    %6 = shape.cstr_require %true, "msg"
    %7 = shape.assuming_all %2, %3, %4, %5, %6
    %8 = shape.assuming %7 -> (!shape.shape) {
      %9 = shape.any %0, %1 : !shape.shape, !shape.shape -> !shape.shape
      shape.assuming_yield %9 : !shape.shape
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_constraints"}> ({
    %0 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> !shape.shape
    %1 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %2 = "arith.constant"() <{value = true}> : () -> i1
    %3 = "shape.cstr_broadcastable"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.witness
    %4 = "shape.cstr_eq"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.witness
    %5 = "shape.const_witness"() <{passing = true}> : () -> !shape.witness
    %6 = "shape.const_witness"() <{passing = false}> : () -> !shape.witness
    %7 = "shape.cstr_require"(%2) <{msg = "msg"}> : (i1) -> !shape.witness
    %8 = "shape.assuming_all"(%3, %4, %5, %6, %7) : (!shape.witness, !shape.witness, !shape.witness, !shape.witness, !shape.witness) -> !shape.witness
    %9 = "shape.assuming"(%8) ({
      %10 = "shape.any"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.shape
      "shape.assuming_yield"(%10) : (!shape.shape) -> ()
    }) : (!shape.witness) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify assuming_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_constraints"}> ({
    %0 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> !shape.shape
    %1 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %2 = "arith.constant"() <{value = true}> : () -> i1
    %3 = "shape.cstr_broadcastable"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.witness
    %4 = "shape.cstr_eq"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.witness
    %5 = "shape.const_witness"() <{passing = true}> : () -> !shape.witness
    %6 = "shape.const_witness"() <{passing = false}> : () -> !shape.witness
    %7 = "shape.cstr_require"(%2) <{msg = "msg"}> : (i1) -> !shape.witness
    %8 = "shape.assuming_all"(%3, %4, %5, %6, %7) : (!shape.witness, !shape.witness, !shape.witness, !shape.witness, !shape.witness) -> !shape.witness
    "shape.assuming"(%8) ({
      %10 = "shape.any"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.shape
      "shape.assuming_yield"(%10) : (!shape.shape) -> ()
    }) : (!shape.witness) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'shape.assuming' op along control flow edge from Operation shape.assuming_yield to Operation shape.assuming: region branch point has 1 operands, but region successor needs 0 inputs"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for AssumingOp<'a> {}
