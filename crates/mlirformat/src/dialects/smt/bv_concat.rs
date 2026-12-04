#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `smt.bv.concat %a, %b : !smt.bv<m>, !smt.bv<n>` (SMTOps.cpp): the result `!smt.bv<m + n>`
#[mlir::op(
    "smt.bv.concat",
    custom,
    results(result),
    types(
        "lhs" = Tp::Dialect("smt.bv"),
        "rhs" = Tp::Dialect("smt.bv"),
        "result" = Tp::Dialect("smt.bv")
    )
)]
pub struct ConcatOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for ConcatOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.lhs)?;
        p.write_str(", ")?;
        p.value(self.rhs)?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}, {}", self.lhs_ty, self.rhs_ty)?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for ConcatOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> Parse<'a> for ConcatOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let lhs = p.value()?;
        p.expect(",")?;
        let rhs = p.value()?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let lhs_ty = p.ty()?;
        p.expect(",")?;
        let rhs_ty = p.ty()?;
        let (Some(m), Some(n)) = (bv_width(&lhs_ty), bv_width(&rhs_ty)) else { return p.err("expected two `!smt.bv` types") };
        let result = match Parser::read(&alloc::format!("!smt.bv<{}>", m + n), |q| q.ty()) {
            Ok(t) => t.owned(),
            Err(e) => return p.err(alloc::format!("{e:?}")),
        };
        let (__lhs, __rhs, __lhs_ty, __rhs_ty, __result, __attrs, __loc,) = (lhs, rhs, lhs_ty, rhs_ty, result, attrs, p.opt_loc()?,);
        let op = ConcatOp { ..Default::default() };
        let state = ConcatOp::state(p, ConcatOpParts { lhs: __lhs, rhs: __rhs, lhs_ty: __lhs_ty, rhs_ty: __rhs_ty, result: __result }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bv_concat_upstream {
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
impl<'a> crate::Parse<'a> for ConcatOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.err("`ConcatOp`: its custom form is not read yet (phase 4 2c)")
    }
}
