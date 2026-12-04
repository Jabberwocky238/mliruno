#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.bv.concat %a, %b : !smt.bv<m>, !smt.bv<n>` (SMTOps.cpp): the result `!smt.bv<m + n>`
#[mlir::op("smt.bv.concat", custom, results(result), types("lhs" = Tp::Dialect("smt.bv"), "rhs" = Tp::Dialect("smt.bv"), "result" = Tp::Dialect("smt.bv")))]
pub struct ConcatOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub result: Type<'a>,
}

impl Print for ConcatOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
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

impl Parse for ConcatOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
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
        let op = ConcatOp { lhs, rhs, lhs_ty, rhs_ty, result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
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
