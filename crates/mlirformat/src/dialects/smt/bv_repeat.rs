#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `smt.bv.repeat 3 times %x : !smt.bv<w>` (SMTOps.cpp): the result `!smt.bv<3 w>`, the count
/// its width over the input's
#[mlir::op(
    "smt.bv.repeat",
    custom,
    results(result),
    types(
        "input" = Tp::Dialect("smt.bv"),
        "result" = Tp::Dialect("smt.bv")
    )
)]
pub struct RepeatOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for RepeatOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let (Some(w), Some(r)) = (bv_width(&self.input_ty), bv_width(&self.result)) else { return self.print_generic(p) };
        if w == 0 || r % w != 0 {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        write!(p, " {} times ", r / w)?;
        p.value(self.input)?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.input_ty)?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for RepeatOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> Parse<'a> for RepeatOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        p.ws();
        let count: u64 = p.number()?;
        if count == 0 {
            return p.err("integer must be positive");
        }
        p.expect_lit("times")?;
        let input = p.value()?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let input_ty = p.ty()?;
        let Some(w) = bv_width(&input_ty) else { return p.err("input must have bit-vector type") };
        let Some(result) = w.checked_mul(count).filter(|r| *r < 1 << 63).and_then(bv_of) else {
            return p.err("result bit-width (provided integer times bit-width of the input type) must fit into 63 bits");
        };
        let (__input, __input_ty, __result, __attrs, __loc,) = (input, input_ty, result, attrs, p.opt_loc()?,);
        let op = RepeatOp { ..Default::default() };
        let state = RepeatOp::state(p, RepeatOpParts { input: __input, input_ty: __input_ty, result: __result }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bv_repeat_upstream {
            input: r#"smt.solver () : () -> () {
  %xf = smt.bv.constant #smt.bv<0xf> : !smt.bv<4>
  %x0 = smt.bv.constant #smt.bv<0> : !smt.bv<4>
  %xff = smt.bv.constant #smt.bv<0xff> : !smt.bv<8>

  %0 = smt.bv.concat %xf, %x0 : !smt.bv<4>, !smt.bv<4>
  %1 = smt.bv.extract %0 from 4 : (!smt.bv<8>) -> !smt.bv<4>
  %2 = smt.bv.repeat 2 times %1 : !smt.bv<4>
  %3 = smt.eq %2, %xff : !smt.bv<8>
  smt.assert %3

  smt.check sat {} unknown {} unsat {}
}


// Quantifiers
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    %c-1_bv4 = smt.bv.constant #smt.bv<-1> : !smt.bv<4>
    %c0_bv4 = smt.bv.constant #smt.bv<0> : !smt.bv<4>
    %c-1_bv8 = smt.bv.constant #smt.bv<-1> : !smt.bv<8>
    %0 = smt.bv.concat %c-1_bv4, %c0_bv4 : !smt.bv<4>, !smt.bv<4>
    %1 = smt.bv.extract %0 from 4 : (!smt.bv<8>) -> !smt.bv<4>
    %2 = smt.bv.repeat 2 times %1 : !smt.bv<4>
    %3 = smt.eq %2, %c-1_bv8 : !smt.bv<8>
    smt.assert %3
    smt.check sat {
    } unknown {
    } unsat {
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "smt.solver"() ({
    %0 = "smt.bv.constant"() <{value = #smt.bv<-1> : !smt.bv<4>}> : () -> !smt.bv<4>
    %1 = "smt.bv.constant"() <{value = #smt.bv<0> : !smt.bv<4>}> : () -> !smt.bv<4>
    %2 = "smt.bv.constant"() <{value = #smt.bv<-1> : !smt.bv<8>}> : () -> !smt.bv<8>
    %3 = "smt.bv.concat"(%0, %1) : (!smt.bv<4>, !smt.bv<4>) -> !smt.bv<8>
    %4 = "smt.bv.extract"(%3) <{lowBit = 4 : i32}> : (!smt.bv<8>) -> !smt.bv<4>
    %5 = "smt.bv.repeat"(%4) : (!smt.bv<4>) -> !smt.bv<8>
    %6 = "smt.eq"(%5, %2) : (!smt.bv<8>, !smt.bv<8>) -> !smt.bool
    "smt.assert"(%6) : (!smt.bool) -> ()
    "smt.check"() ({
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }) : () -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::Parse<'a> for RepeatOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.err("`RepeatOp`: its custom form is not read yet (phase 4 2c)")
    }
}
