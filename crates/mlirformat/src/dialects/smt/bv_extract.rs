#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.bv.extract`: bit-vector extraction
///
/// This operation extracts the range of bits starting at the 'lowBit' index
/// (inclusive) up to the 'lowBit' + result-width index (exclusive). The
/// semantics are equivalent to the `extract` operator defined in the SMT-LIB
/// 2.7 standard. More precisely in the
/// [theory of FixedSizeBitVectors](https://smtlib.cs.uiowa.edu/Theories/FixedSizeBitVectors.smt2)
/// and the [QF_BV logic](https://smtlib.cs.uiowa.edu/Logics/QF_BV.smt2)
/// describing closed quantifier-free formulas over the theory of fixed-size
/// bit-vectors.
///
/// Note that `smt.bv.extract %bv from 2 : (!smt.bv<32>) -> !smt.bv<16>` is
/// equivalent to `((_ extract 17 2) bv)`, i.e., the SMT-LIB operator takes the
/// low and high indices where both are inclusive. The following equivalence
/// holds: `(= ((_ extract 3 0) #x0f) #xf)`
#[mlir::op(
    "smt.bv.extract",
    format = "$input `from` $lowBit attr-dict `:` functional-type($input, $result)",
    results(result),
    types(
        "input" = Tp::Dialect("smt.bv"),
        "result" = Tp::Dialect("smt.bv")
    )
)]
pub struct ExtractOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[attr(name = "lowBit", int = "i32")]
    pub low_bit: Attribute<'a>,
    #[dtype(strip = "smt.bv")]
    pub input_ty: Type<'a>,
    #[dtype(strip = "smt.bv")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bv_extract_upstream {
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
