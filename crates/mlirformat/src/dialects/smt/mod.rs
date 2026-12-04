//! The `smt` dialect, as upstream's `SMT.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::Attribute;
use crate::op::Op;
use crate::op::Parse;
use crate::op::Print;
use crate::Str;
use crate::Type;
use crate::mlir;
use crate::parse::Parser;
use crate::parse::R;
use crate::print::Printer;
use crate::ValueId;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use mlirformat::BlockId;
use mlirformat::RegionId;

mod _syntax;
use _syntax::*;
mod _types;
pub use _types::*;
mod and;
pub use and::*;
mod apply_func;
pub use apply_func::*;
mod array_broadcast;
pub use array_broadcast::*;
mod array_select;
pub use array_select::*;
mod array_store;
pub use array_store::*;
mod assert;
pub use assert::*;
mod bv2int;
pub use bv2int::*;
mod bv_add;
pub use bv_add::*;
mod bv_and;
pub use bv_and::*;
mod bv_ashr;
pub use bv_ashr::*;
mod bv_cmp;
pub use bv_cmp::*;
mod bv_concat;
pub use bv_concat::*;
mod bv_constant;
pub use bv_constant::*;
mod bv_extract;
pub use bv_extract::*;
mod bv_lshr;
pub use bv_lshr::*;
mod bv_mul;
pub use bv_mul::*;
mod bv_neg;
pub use bv_neg::*;
mod bv_not;
pub use bv_not::*;
mod bv_or;
pub use bv_or::*;
mod bv_repeat;
pub use bv_repeat::*;
mod bv_sdiv;
pub use bv_sdiv::*;
mod bv_shl;
pub use bv_shl::*;
mod bv_smod;
pub use bv_smod::*;
mod bv_srem;
pub use bv_srem::*;
mod bv_udiv;
pub use bv_udiv::*;
mod bv_urem;
pub use bv_urem::*;
mod bv_xor;
pub use bv_xor::*;
mod check;
pub use check::*;
mod constant;
pub use constant::*;
mod declare_fun;
pub use declare_fun::*;
mod distinct;
pub use distinct::*;
mod eq;
pub use eq::*;
mod exists;
pub use exists::*;
mod forall;
pub use forall::*;
mod implies;
pub use implies::*;
mod int2bv;
pub use int2bv::*;
mod int_abs;
pub use int_abs::*;
mod int_add;
pub use int_add::*;
mod int_cmp;
pub use int_cmp::*;
mod int_constant;
pub use int_constant::*;
mod int_div;
pub use int_div::*;
mod int_mod;
pub use int_mod::*;
mod int_mul;
pub use int_mul::*;
mod int_sub;
pub use int_sub::*;
mod ite;
pub use ite::*;
mod not;
pub use not::*;
mod or;
pub use or::*;
mod pop;
pub use pop::*;
mod push;
pub use push::*;
mod reset;
pub use reset::*;
mod set_logic;
pub use set_logic::*;
mod solver;
pub use solver::*;
mod xor;
pub use xor::*;
mod _verify;
pub(crate) use _verify::Smt as Rules;
mod r#yield;
pub use r#yield::*;

/// The `smt` dialect.
#[mlircontext::dialect(
    "smt",
    ops = [
        AndOp<'a>,
        ApplyFuncOp<'a>,
        ArrayBroadcastOp<'a>,
        ArraySelectOp<'a>,
        ArrayStoreOp<'a>,
        AssertOp<'a>,
        BV2IntOp<'a>,
        BVAShrOp<'a>,
        BVAddOp<'a>,
        BVAndOp<'a>,
        BVCmpOp<'a>,
        BVConstantOp<'a>,
        BVLShrOp<'a>,
        BVMulOp<'a>,
        BVNegOp<'a>,
        BVNotOp<'a>,
        BVOrOp<'a>,
        BVSDivOp<'a>,
        BVSModOp<'a>,
        BVSRemOp<'a>,
        BVShlOp<'a>,
        BVUDivOp<'a>,
        BVURemOp<'a>,
        BVXOrOp<'a>,
        BoolConstantOp<'a>,
        CheckOp<'a>,
        crate::dialects::smt::ConcatOp<'a>,
        DeclareFunOp<'a>,
        crate::dialects::smt::DistinctOp<'a>,
        crate::dialects::smt::EqOp<'a>,
        ExistsOp<'a>,
        ExtractOp<'a>,
        ForallOp<'a>,
        ImpliesOp<'a>,
        Int2BVOp<'a>,
        IntAbsOp<'a>,
        IntAddOp<'a>,
        IntCmpOp<'a>,
        crate::dialects::smt::IntConstantOp<'a>,
        IntDivOp<'a>,
        IntModOp<'a>,
        IntMulOp<'a>,
        IntSubOp<'a>,
        IteOp<'a>,
        NotOp<'a>,
        OrOp<'a>,
        PopOp<'a>,
        PushOp<'a>,
        crate::dialects::smt::RepeatOp<'a>,
        ResetOp<'a>,
        SetLogicOp<'a>,
        SolverOp<'a>,
        XOrOp<'a>,
        YieldOp<'a>,
    ]
)]
#[derive(mlir::Ops)]
#[ops(materializer)]
pub enum SmtDialect<'a> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_negative_constant_is_its_twos_complement() {
        let mut l = text_limbs("123", 12).unwrap();
        negate(&mut l, 12);
        assert_eq!(limbs_text(&l), "3973");
        assert!(top_bit(&l, 12));
        assert_eq!(limbs_text(&text_limbs("184467440737095516152", 84).unwrap()), "184467440737095516152");
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept smt_combined_0 {
            input: r#"smt.solver () : () -> () {
  %0 = smt.int.constant 5
  %1 = smt.int.constant 10


  %2 = smt.int.add %0, %0, %0
  %a2 = smt.eq %2, %1 : !smt.int
  smt.assert %a2


  %3 = smt.int.mul %0, %0, %0
  %a3 = smt.eq %3, %1 : !smt.int
  smt.assert %a3


  %4 = smt.int.sub %0, %0
  %a4 = smt.eq %4, %1 : !smt.int
  smt.assert %a4


  %5 = smt.int.div %0, %0
  %a5 = smt.eq %5, %1 : !smt.int
  smt.assert %a5


  %6 = smt.int.mod %0, %0
  %a6 = smt.eq %6, %1 : !smt.int
  smt.assert %a6


  %9 = smt.int.cmp le %0, %0
  smt.assert %9


  %10 = smt.int.cmp lt %0, %0
  smt.assert %10


  %11 = smt.int.cmp ge %0, %0
  smt.assert %11


  %12 = smt.int.cmp gt %0, %0
  smt.assert %12

}
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    %c5 = smt.int.constant 5
    %c10 = smt.int.constant 10
    %0 = smt.int.add %c5, %c5, %c5
    %1 = smt.eq %0, %c10 : !smt.int
    smt.assert %1
    %2 = smt.int.mul %c5, %c5, %c5
    %3 = smt.eq %2, %c10 : !smt.int
    smt.assert %3
    %4 = smt.int.sub %c5, %c5
    %5 = smt.eq %4, %c10 : !smt.int
    smt.assert %5
    %6 = smt.int.div %c5, %c5
    %7 = smt.eq %6, %c10 : !smt.int
    smt.assert %7
    %8 = smt.int.mod %c5, %c5
    %9 = smt.eq %8, %c10 : !smt.int
    smt.assert %9
    %10 = smt.int.cmp le %c5, %c5
    smt.assert %10
    %11 = smt.int.cmp lt %c5, %c5
    smt.assert %11
    %12 = smt.int.cmp ge %c5, %c5
    smt.assert %12
    %13 = smt.int.cmp gt %c5, %c5
    smt.assert %13
  }
}

"#,
            generic: r#""builtin.module"() ({
  "smt.solver"() ({
    %0 = "smt.int.constant"() <{value = 5 : ui4}> : () -> !smt.int
    %1 = "smt.int.constant"() <{value = 10 : ui8}> : () -> !smt.int
    %2 = "smt.int.add"(%0, %0, %0) : (!smt.int, !smt.int, !smt.int) -> !smt.int
    %3 = "smt.eq"(%2, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%3) : (!smt.bool) -> ()
    %4 = "smt.int.mul"(%0, %0, %0) : (!smt.int, !smt.int, !smt.int) -> !smt.int
    %5 = "smt.eq"(%4, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%5) : (!smt.bool) -> ()
    %6 = "smt.int.sub"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %7 = "smt.eq"(%6, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%7) : (!smt.bool) -> ()
    %8 = "smt.int.div"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %9 = "smt.eq"(%8, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%9) : (!smt.bool) -> ()
    %10 = "smt.int.mod"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %11 = "smt.eq"(%10, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%11) : (!smt.bool) -> ()
    %12 = "smt.int.cmp"(%0, %0) <{pred = 1 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%12) : (!smt.bool) -> ()
    %13 = "smt.int.cmp"(%0, %0) <{pred = 0 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%13) : (!smt.bool) -> ()
    %14 = "smt.int.cmp"(%0, %0) <{pred = 3 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%14) : (!smt.bool) -> ()
    %15 = "smt.int.cmp"(%0, %0) <{pred = 2 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%15) : (!smt.bool) -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept smt_combined_1 {
            input: r#"func.func @integer_operations() {
  %0 = smt.int.constant -123 {smt.some_attr}
  %1 = smt.int.constant 184467440737095516152 {smt.some_attr}


  %2 = smt.int.add %0, %0, %0 {smt.some_attr}
  %3 = smt.int.mul %0, %0, %0 {smt.some_attr}
  %4 = smt.int.sub %0, %0 {smt.some_attr}
  %5 = smt.int.div %0, %0 {smt.some_attr}
  %6 = smt.int.mod %0, %0 {smt.some_attr}
  %7 = smt.int.abs %0 {smt.some_attr}

  %9 = smt.int.cmp le %0, %0 {smt.some_attr}
  %10 = smt.int.cmp lt %0, %0 {smt.some_attr}
  %11 = smt.int.cmp ge %0, %0 {smt.some_attr}
  %12 = smt.int.cmp gt %0, %0 {smt.some_attr}
  %13 = smt.int2bv %0 {smt.some_attr} : !smt.bv<4>

  return
}
"#,
            custom: r#"module {
  func.func @integer_operations() {
    %c-123 = smt.int.constant -123 {smt.some_attr}
    %c184467440737095516152 = smt.int.constant 184467440737095516152 {smt.some_attr}
    %0 = smt.int.add %c-123, %c-123, %c-123 {smt.some_attr}
    %1 = smt.int.mul %c-123, %c-123, %c-123 {smt.some_attr}
    %2 = smt.int.sub %c-123, %c-123 {smt.some_attr}
    %3 = smt.int.div %c-123, %c-123 {smt.some_attr}
    %4 = smt.int.mod %c-123, %c-123 {smt.some_attr}
    %5 = smt.int.abs %c-123 {smt.some_attr}
    %6 = smt.int.cmp le %c-123, %c-123 {smt.some_attr}
    %7 = smt.int.cmp lt %c-123, %c-123 {smt.some_attr}
    %8 = smt.int.cmp ge %c-123, %c-123 {smt.some_attr}
    %9 = smt.int.cmp gt %c-123, %c-123 {smt.some_attr}
    %10 = smt.int2bv %c-123 {smt.some_attr} : !smt.bv<4>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "integer_operations"}> ({
    %0 = "smt.int.constant"() <{value = 3973 : ui12}> {smt.some_attr} : () -> !smt.int
    %1 = "smt.int.constant"() <{value = 184467440737095516152 : ui84}> {smt.some_attr} : () -> !smt.int
    %2 = "smt.int.add"(%0, %0, %0) {smt.some_attr} : (!smt.int, !smt.int, !smt.int) -> !smt.int
    %3 = "smt.int.mul"(%0, %0, %0) {smt.some_attr} : (!smt.int, !smt.int, !smt.int) -> !smt.int
    %4 = "smt.int.sub"(%0, %0) {smt.some_attr} : (!smt.int, !smt.int) -> !smt.int
    %5 = "smt.int.div"(%0, %0) {smt.some_attr} : (!smt.int, !smt.int) -> !smt.int
    %6 = "smt.int.mod"(%0, %0) {smt.some_attr} : (!smt.int, !smt.int) -> !smt.int
    %7 = "smt.int.abs"(%0) {smt.some_attr} : (!smt.int) -> !smt.int
    %8 = "smt.int.cmp"(%0, %0) <{pred = 1 : i64}> {smt.some_attr} : (!smt.int, !smt.int) -> !smt.bool
    %9 = "smt.int.cmp"(%0, %0) <{pred = 0 : i64}> {smt.some_attr} : (!smt.int, !smt.int) -> !smt.bool
    %10 = "smt.int.cmp"(%0, %0) <{pred = 3 : i64}> {smt.some_attr} : (!smt.int, !smt.int) -> !smt.bool
    %11 = "smt.int.cmp"(%0, %0) <{pred = 2 : i64}> {smt.some_attr} : (!smt.int, !smt.int) -> !smt.bool
    %12 = "smt.int2bv"(%0) {smt.some_attr} : (!smt.int) -> !smt.bv<4>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept smt_combined_2 {
            input: r#"smt.solver () : () -> () {
  %c = smt.int.constant 0
  %true = smt.constant true


  %0 = smt.array.broadcast %true : !smt.array<[!smt.int -> !smt.bool]>
  %1 = smt.array.store %0[%c], %true : !smt.array<[!smt.int -> !smt.bool]>
  %2 = smt.array.select %1[%c] : !smt.array<[!smt.int -> !smt.bool]>
  smt.assert %2

}
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    %c0 = smt.int.constant 0
    %true = smt.constant true
    %0 = smt.array.broadcast %true : !smt.array<[!smt.int -> !smt.bool]>
    %1 = smt.array.store %0[%c0], %true : !smt.array<[!smt.int -> !smt.bool]>
    %2 = smt.array.select %1[%c0] : !smt.array<[!smt.int -> !smt.bool]>
    smt.assert %2
  }
}

"#,
            generic: r#""builtin.module"() ({
  "smt.solver"() ({
    %0 = "smt.int.constant"() <{value = 0 : ui64}> : () -> !smt.int
    %1 = "smt.constant"() <{value = true}> : () -> !smt.bool
    %2 = "smt.array.broadcast"(%1) : (!smt.bool) -> !smt.array<[!smt.int -> !smt.bool]>
    %3 = "smt.array.store"(%2, %0, %1) : (!smt.array<[!smt.int -> !smt.bool]>, !smt.int, !smt.bool) -> !smt.array<[!smt.int -> !smt.bool]>
    %4 = "smt.array.select"(%3, %0) : (!smt.array<[!smt.int -> !smt.bool]>, !smt.int) -> !smt.bool
    "smt.assert"(%4) : (!smt.bool) -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept smt_dialect_cover_0 {
            input: r#"// Function and constant symbol declarations, uninterpreted sorts
smt.solver () : () -> () {
  %0 = smt.declare_fun "b" : !smt.bv<32>
  %1 = smt.declare_fun : !smt.int
  %2 = smt.declare_fun : !smt.func<(!smt.int, !smt.bv<32>) !smt.bool>
  %3 = smt.apply_func %2(%1, %0) : !smt.func<(!smt.int, !smt.bv<32>) !smt.bool>
  smt.assert %3

  %4 = smt.declare_fun : !smt.sort<"uninterpreted">
  %5 = smt.declare_fun : !smt.sort<"other"[!smt.sort<"uninterpreted">]>
  %6 = smt.declare_fun : !smt.func<(!smt.sort<"other"[!smt.sort<"uninterpreted">]>, !smt.sort<"uninterpreted">) !smt.bool>
  %7 = smt.apply_func %6(%5, %4) : !smt.func<(!smt.sort<"other"[!smt.sort<"uninterpreted">]>, !smt.sort<"uninterpreted">) !smt.bool>
  smt.assert %7

  smt.check sat {} unknown {} unsat {}
}


// Big expression
smt.solver () : () -> () {
  %true = smt.constant true
  %false = smt.constant false
  %0 = smt.not %true
  %1 = smt.and %0, %true, %false
  %2 = smt.or %1, %0, %true
  %3 = smt.xor %0, %2
  %4 = smt.implies %3, %false
  %5 = smt.implies %4, %true
  smt.assert %5

  smt.check sat {} unknown {} unsat {}
}


// Constant array
smt.solver () : () -> () {
  %true = smt.constant true
  %false = smt.constant false
  %c = smt.int.constant 0
  %0 = smt.array.broadcast %true : !smt.array<[!smt.int -> !smt.bool]>
  %1 = smt.array.store %0[%c], %false : !smt.array<[!smt.int -> !smt.bool]>
  %2 = smt.array.select %1[%c] : !smt.array<[!smt.int -> !smt.bool]>
  smt.assert %2

  smt.check sat {} unknown {} unsat {}
}


// BitVector extract and concat, and constants
smt.solver () : () -> () {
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
smt.solver () : () -> () {
  %1 = smt.forall ["a"] {
  ^bb0(%arg2: !smt.int):
    %c2_1 = smt.int.constant 2
    %2 = smt.int.mul %arg2, %c2_1

    %3 = smt.exists {
    ^bb0(%arg1: !smt.int):
      %c2 = smt.int.constant 2
      %4 = smt.int.mul %c2, %arg1
      %5 = smt.eq %4, %2 : !smt.int
      smt.yield %5 : !smt.bool
    }

    smt.yield %3 : !smt.bool
  }
  smt.assert %1

  smt.check sat {} unknown {} unsat {}
}


// Push and pop
smt.solver () : () -> () {
  %three = smt.int.constant 3
  %four = smt.int.constant 4
  %unsat_eq = smt.eq %three, %four : !smt.int
  %sat_eq = smt.eq %three, %three : !smt.int

  smt.push 1
  smt.assert %unsat_eq
  smt.check sat {} unknown {} unsat {}
  smt.pop 1
  smt.assert %sat_eq
  smt.check sat {} unknown {} unsat {}
}


// Reset
smt.solver () : () -> () {
  %three = smt.int.constant 3
  %four = smt.int.constant 4
  %unsat_eq = smt.eq %three, %four : !smt.int
  %sat_eq = smt.eq %three, %three : !smt.int

  smt.assert %unsat_eq
  smt.check sat {} unknown {} unsat {}
  smt.reset
  smt.assert %sat_eq
  smt.check sat {} unknown {} unsat {}
}


smt.solver () : () -> () {
  smt.set_logic "HORN"
  %c = smt.declare_fun : !smt.int
  %c4 = smt.int.constant 4
  %eq = smt.eq %c, %c4 : !smt.int
  smt.assert %eq
  smt.check sat {} unknown {} unsat {}
}
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    %b = smt.declare_fun "b" : !smt.bv<32>
    %0 = smt.declare_fun : !smt.int
    %1 = smt.declare_fun : !smt.func<(!smt.int, !smt.bv<32>) !smt.bool>
    %2 = smt.apply_func %1(%0, %b) : !smt.func<(!smt.int, !smt.bv<32>) !smt.bool>
    smt.assert %2
    %3 = smt.declare_fun : !smt.sort<"uninterpreted">
    %4 = smt.declare_fun : !smt.sort<"other"[!smt.sort<"uninterpreted">]>
    %5 = smt.declare_fun : !smt.func<(!smt.sort<"other"[!smt.sort<"uninterpreted">]>, !smt.sort<"uninterpreted">) !smt.bool>
    %6 = smt.apply_func %5(%4, %3) : !smt.func<(!smt.sort<"other"[!smt.sort<"uninterpreted">]>, !smt.sort<"uninterpreted">) !smt.bool>
    smt.assert %6
    smt.check sat {
    } unknown {
    } unsat {
    }
  }
  smt.solver() : () -> () {
    %true = smt.constant true
    %false = smt.constant false
    %0 = smt.not %true
    %1 = smt.and %0, %true, %false
    %2 = smt.or %1, %0, %true
    %3 = smt.xor %0, %2
    %4 = smt.implies %3, %false
    %5 = smt.implies %4, %true
    smt.assert %5
    smt.check sat {
    } unknown {
    } unsat {
    }
  }
  smt.solver() : () -> () {
    %true = smt.constant true
    %false = smt.constant false
    %c0 = smt.int.constant 0
    %0 = smt.array.broadcast %true : !smt.array<[!smt.int -> !smt.bool]>
    %1 = smt.array.store %0[%c0], %false : !smt.array<[!smt.int -> !smt.bool]>
    %2 = smt.array.select %1[%c0] : !smt.array<[!smt.int -> !smt.bool]>
    smt.assert %2
    smt.check sat {
    } unknown {
    } unsat {
    }
  }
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
  smt.solver() : () -> () {
    %0 = smt.forall ["a"] {
    ^bb0(%arg0: !smt.int):
      %c2 = smt.int.constant 2
      %1 = smt.int.mul %arg0, %c2
      %2 = smt.exists {
      ^bb0(%arg1: !smt.int):
        %c2_0 = smt.int.constant 2
        %3 = smt.int.mul %c2_0, %arg1
        %4 = smt.eq %3, %1 : !smt.int
        smt.yield %4 : !smt.bool
      }
      smt.yield %2 : !smt.bool
    }
    smt.assert %0
    smt.check sat {
    } unknown {
    } unsat {
    }
  }
  smt.solver() : () -> () {
    %c3 = smt.int.constant 3
    %c4 = smt.int.constant 4
    %0 = smt.eq %c3, %c4 : !smt.int
    %1 = smt.eq %c3, %c3 : !smt.int
    smt.push 1
    smt.assert %0
    smt.check sat {
    } unknown {
    } unsat {
    }
    smt.pop 1
    smt.assert %1
    smt.check sat {
    } unknown {
    } unsat {
    }
  }
  smt.solver() : () -> () {
    %c3 = smt.int.constant 3
    %c4 = smt.int.constant 4
    %0 = smt.eq %c3, %c4 : !smt.int
    %1 = smt.eq %c3, %c3 : !smt.int
    smt.assert %0
    smt.check sat {
    } unknown {
    } unsat {
    }
    smt.reset
    smt.assert %1
    smt.check sat {
    } unknown {
    } unsat {
    }
  }
  smt.solver() : () -> () {
    smt.set_logic "HORN"
    %0 = smt.declare_fun : !smt.int
    %c4 = smt.int.constant 4
    %1 = smt.eq %0, %c4 : !smt.int
    smt.assert %1
    smt.check sat {
    } unknown {
    } unsat {
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "smt.solver"() ({
    %39 = "smt.declare_fun"() <{namePrefix = "b"}> : () -> !smt.bv<32>
    %40 = "smt.declare_fun"() : () -> !smt.int
    %41 = "smt.declare_fun"() : () -> !smt.func<(!smt.int, !smt.bv<32>) !smt.bool>
    %42 = "smt.apply_func"(%41, %40, %39) : (!smt.func<(!smt.int, !smt.bv<32>) !smt.bool>, !smt.int, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%42) : (!smt.bool) -> ()
    %43 = "smt.declare_fun"() : () -> !smt.sort<"uninterpreted">
    %44 = "smt.declare_fun"() : () -> !smt.sort<"other"[!smt.sort<"uninterpreted">]>
    %45 = "smt.declare_fun"() : () -> !smt.func<(!smt.sort<"other"[!smt.sort<"uninterpreted">]>, !smt.sort<"uninterpreted">) !smt.bool>
    %46 = "smt.apply_func"(%45, %44, %43) : (!smt.func<(!smt.sort<"other"[!smt.sort<"uninterpreted">]>, !smt.sort<"uninterpreted">) !smt.bool>, !smt.sort<"other"[!smt.sort<"uninterpreted">]>, !smt.sort<"uninterpreted">) -> !smt.bool
    "smt.assert"(%46) : (!smt.bool) -> ()
    "smt.check"() ({
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }) : () -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
  "smt.solver"() ({
    %31 = "smt.constant"() <{value = true}> : () -> !smt.bool
    %32 = "smt.constant"() <{value = false}> : () -> !smt.bool
    %33 = "smt.not"(%31) : (!smt.bool) -> !smt.bool
    %34 = "smt.and"(%33, %31, %32) : (!smt.bool, !smt.bool, !smt.bool) -> !smt.bool
    %35 = "smt.or"(%34, %33, %31) : (!smt.bool, !smt.bool, !smt.bool) -> !smt.bool
    %36 = "smt.xor"(%33, %35) : (!smt.bool, !smt.bool) -> !smt.bool
    %37 = "smt.implies"(%36, %32) : (!smt.bool, !smt.bool) -> !smt.bool
    %38 = "smt.implies"(%37, %31) : (!smt.bool, !smt.bool) -> !smt.bool
    "smt.assert"(%38) : (!smt.bool) -> ()
    "smt.check"() ({
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }) : () -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
  "smt.solver"() ({
    %25 = "smt.constant"() <{value = true}> : () -> !smt.bool
    %26 = "smt.constant"() <{value = false}> : () -> !smt.bool
    %27 = "smt.int.constant"() <{value = 0 : ui64}> : () -> !smt.int
    %28 = "smt.array.broadcast"(%25) : (!smt.bool) -> !smt.array<[!smt.int -> !smt.bool]>
    %29 = "smt.array.store"(%28, %27, %26) : (!smt.array<[!smt.int -> !smt.bool]>, !smt.int, !smt.bool) -> !smt.array<[!smt.int -> !smt.bool]>
    %30 = "smt.array.select"(%29, %27) : (!smt.array<[!smt.int -> !smt.bool]>, !smt.int) -> !smt.bool
    "smt.assert"(%30) : (!smt.bool) -> ()
    "smt.check"() ({
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }) : () -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
  "smt.solver"() ({
    %18 = "smt.bv.constant"() <{value = #smt.bv<-1> : !smt.bv<4>}> : () -> !smt.bv<4>
    %19 = "smt.bv.constant"() <{value = #smt.bv<0> : !smt.bv<4>}> : () -> !smt.bv<4>
    %20 = "smt.bv.constant"() <{value = #smt.bv<-1> : !smt.bv<8>}> : () -> !smt.bv<8>
    %21 = "smt.bv.concat"(%18, %19) : (!smt.bv<4>, !smt.bv<4>) -> !smt.bv<8>
    %22 = "smt.bv.extract"(%21) <{lowBit = 4 : i32}> : (!smt.bv<8>) -> !smt.bv<4>
    %23 = "smt.bv.repeat"(%22) : (!smt.bv<4>) -> !smt.bv<8>
    %24 = "smt.eq"(%23, %20) : (!smt.bv<8>, !smt.bv<8>) -> !smt.bool
    "smt.assert"(%24) : (!smt.bool) -> ()
    "smt.check"() ({
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }) : () -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
  "smt.solver"() ({
    %11 = "smt.forall"() <{boundVarNames = ["a"], weight = 0 : i32}> ({
    ^bb0(%arg0: !smt.int):
      %12 = "smt.int.constant"() <{value = 2 : ui4}> : () -> !smt.int
      %13 = "smt.int.mul"(%arg0, %12) : (!smt.int, !smt.int) -> !smt.int
      %14 = "smt.exists"() <{weight = 0 : i32}> ({
      ^bb0(%arg1: !smt.int):
        %15 = "smt.int.constant"() <{value = 2 : ui4}> : () -> !smt.int
        %16 = "smt.int.mul"(%15, %arg1) : (!smt.int, !smt.int) -> !smt.int
        %17 = "smt.eq"(%16, %13) : (!smt.int, !smt.int) -> !smt.bool
        "smt.yield"(%17) : (!smt.bool) -> ()
      }) : () -> !smt.bool
      "smt.yield"(%14) : (!smt.bool) -> ()
    }) : () -> !smt.bool
    "smt.assert"(%11) : (!smt.bool) -> ()
    "smt.check"() ({
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }) : () -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
  "smt.solver"() ({
    %7 = "smt.int.constant"() <{value = 3 : ui4}> : () -> !smt.int
    %8 = "smt.int.constant"() <{value = 4 : ui4}> : () -> !smt.int
    %9 = "smt.eq"(%7, %8) : (!smt.int, !smt.int) -> !smt.bool
    %10 = "smt.eq"(%7, %7) : (!smt.int, !smt.int) -> !smt.bool
    "smt.push"() <{count = 1 : i32}> : () -> ()
    "smt.assert"(%9) : (!smt.bool) -> ()
    "smt.check"() ({
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }) : () -> ()
    "smt.pop"() <{count = 1 : i32}> : () -> ()
    "smt.assert"(%10) : (!smt.bool) -> ()
    "smt.check"() ({
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }) : () -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
  "smt.solver"() ({
    %3 = "smt.int.constant"() <{value = 3 : ui4}> : () -> !smt.int
    %4 = "smt.int.constant"() <{value = 4 : ui4}> : () -> !smt.int
    %5 = "smt.eq"(%3, %4) : (!smt.int, !smt.int) -> !smt.bool
    %6 = "smt.eq"(%3, %3) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%5) : (!smt.bool) -> ()
    "smt.check"() ({
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }) : () -> ()
    "smt.reset"() : () -> ()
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
  "smt.solver"() ({
    "smt.set_logic"() <{logic = "HORN"}> : () -> ()
    %0 = "smt.declare_fun"() : () -> !smt.int
    %1 = "smt.int.constant"() <{value = 4 : ui4}> : () -> !smt.int
    %2 = "smt.eq"(%0, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%2) : (!smt.bool) -> ()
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
        accept smt_dialect_cover_1 {
            input: r#"smt.solver () : () -> () {
  %c0_bv32 = smt.bv.constant #smt.bv<0> : !smt.bv<32>


  %0 = smt.bv.neg %c0_bv32 : !smt.bv<32>
  %a0 = smt.eq %0, %c0_bv32 : !smt.bv<32>
  smt.assert %a0


  %1 = smt.bv.add %c0_bv32, %c0_bv32 : !smt.bv<32>
  %a1 = smt.eq %1, %c0_bv32 : !smt.bv<32>
  smt.assert %a1


  %3 = smt.bv.mul %c0_bv32, %c0_bv32 : !smt.bv<32>
  %a3 = smt.eq %3, %c0_bv32 : !smt.bv<32>
  smt.assert %a3


  %4 = smt.bv.urem %c0_bv32, %c0_bv32 : !smt.bv<32>
  %a4 = smt.eq %4, %c0_bv32 : !smt.bv<32>
  smt.assert %a4


  %5 = smt.bv.srem %c0_bv32, %c0_bv32 : !smt.bv<32>
  %a5 = smt.eq %5, %c0_bv32 : !smt.bv<32>
  smt.assert %a5


  %7 = smt.bv.smod %c0_bv32, %c0_bv32 : !smt.bv<32>
  %a7 = smt.eq %7, %c0_bv32 : !smt.bv<32>
  smt.assert %a7


  %8 = smt.bv.shl %c0_bv32, %c0_bv32 : !smt.bv<32>
  %a8 = smt.eq %8, %c0_bv32 : !smt.bv<32>
  smt.assert %a8


  %9 = smt.bv.lshr %c0_bv32, %c0_bv32 : !smt.bv<32>
  %a9 = smt.eq %9, %c0_bv32 : !smt.bv<32>
  smt.assert %a9


  %10 = smt.bv.ashr %c0_bv32, %c0_bv32 : !smt.bv<32>
  %a10 = smt.eq %10, %c0_bv32 : !smt.bv<32>
  smt.assert %a10


  %11 = smt.bv.udiv %c0_bv32, %c0_bv32 : !smt.bv<32>
  %a11 = smt.eq %11, %c0_bv32 : !smt.bv<32>
  smt.assert %a11


  %12 = smt.bv.sdiv %c0_bv32, %c0_bv32 : !smt.bv<32>
  %a12 = smt.eq %12, %c0_bv32 : !smt.bv<32>
  smt.assert %a12


  %13 = smt.bv.not %c0_bv32 : !smt.bv<32>
  %a13 = smt.eq %13, %c0_bv32 : !smt.bv<32>
  smt.assert %a13


  %14 = smt.bv.and %c0_bv32, %c0_bv32 : !smt.bv<32>
  %a14 = smt.eq %14, %c0_bv32 : !smt.bv<32>
  smt.assert %a14


  %15 = smt.bv.or %c0_bv32, %c0_bv32 : !smt.bv<32>
  %a15 = smt.eq %15, %c0_bv32 : !smt.bv<32>
  smt.assert %a15


  %16 = smt.bv.xor %c0_bv32, %c0_bv32 : !smt.bv<32>
  %a16 = smt.eq %16, %c0_bv32 : !smt.bv<32>
  smt.assert %a16


  %27 = smt.bv.cmp slt %c0_bv32, %c0_bv32 : !smt.bv<32>
  smt.assert %27


  %28 = smt.bv.cmp sle %c0_bv32, %c0_bv32 : !smt.bv<32>
  smt.assert %28


  %29 = smt.bv.cmp sgt %c0_bv32, %c0_bv32 : !smt.bv<32>
  smt.assert %29


  %30 = smt.bv.cmp sge %c0_bv32, %c0_bv32 : !smt.bv<32>
  smt.assert %30


  %31 = smt.bv.cmp ult %c0_bv32, %c0_bv32 : !smt.bv<32>
  smt.assert %31


  %32 = smt.bv.cmp ule %c0_bv32, %c0_bv32 : !smt.bv<32>
  smt.assert %32


  %33 = smt.bv.cmp ugt %c0_bv32, %c0_bv32 : !smt.bv<32>
  smt.assert %33


  %34 = smt.bv.cmp uge %c0_bv32, %c0_bv32 : !smt.bv<32>
  smt.assert %34


  %35 = smt.bv.concat %c0_bv32, %c0_bv32 : !smt.bv<32>, !smt.bv<32>
  %36 = smt.bv.extract %35 from 8 : (!smt.bv<64>) -> !smt.bv<16>
  %37 = smt.bv.repeat 2 times %36 : !smt.bv<16>
  %a37 = smt.eq %37, %c0_bv32 : !smt.bv<32>
  smt.assert %a37

}
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    %c0_bv32 = smt.bv.constant #smt.bv<0> : !smt.bv<32>
    %0 = smt.bv.neg %c0_bv32 : !smt.bv<32>
    %1 = smt.eq %0, %c0_bv32 : !smt.bv<32>
    smt.assert %1
    %2 = smt.bv.add %c0_bv32, %c0_bv32 : !smt.bv<32>
    %3 = smt.eq %2, %c0_bv32 : !smt.bv<32>
    smt.assert %3
    %4 = smt.bv.mul %c0_bv32, %c0_bv32 : !smt.bv<32>
    %5 = smt.eq %4, %c0_bv32 : !smt.bv<32>
    smt.assert %5
    %6 = smt.bv.urem %c0_bv32, %c0_bv32 : !smt.bv<32>
    %7 = smt.eq %6, %c0_bv32 : !smt.bv<32>
    smt.assert %7
    %8 = smt.bv.srem %c0_bv32, %c0_bv32 : !smt.bv<32>
    %9 = smt.eq %8, %c0_bv32 : !smt.bv<32>
    smt.assert %9
    %10 = smt.bv.smod %c0_bv32, %c0_bv32 : !smt.bv<32>
    %11 = smt.eq %10, %c0_bv32 : !smt.bv<32>
    smt.assert %11
    %12 = smt.bv.shl %c0_bv32, %c0_bv32 : !smt.bv<32>
    %13 = smt.eq %12, %c0_bv32 : !smt.bv<32>
    smt.assert %13
    %14 = smt.bv.lshr %c0_bv32, %c0_bv32 : !smt.bv<32>
    %15 = smt.eq %14, %c0_bv32 : !smt.bv<32>
    smt.assert %15
    %16 = smt.bv.ashr %c0_bv32, %c0_bv32 : !smt.bv<32>
    %17 = smt.eq %16, %c0_bv32 : !smt.bv<32>
    smt.assert %17
    %18 = smt.bv.udiv %c0_bv32, %c0_bv32 : !smt.bv<32>
    %19 = smt.eq %18, %c0_bv32 : !smt.bv<32>
    smt.assert %19
    %20 = smt.bv.sdiv %c0_bv32, %c0_bv32 : !smt.bv<32>
    %21 = smt.eq %20, %c0_bv32 : !smt.bv<32>
    smt.assert %21
    %22 = smt.bv.not %c0_bv32 : !smt.bv<32>
    %23 = smt.eq %22, %c0_bv32 : !smt.bv<32>
    smt.assert %23
    %24 = smt.bv.and %c0_bv32, %c0_bv32 : !smt.bv<32>
    %25 = smt.eq %24, %c0_bv32 : !smt.bv<32>
    smt.assert %25
    %26 = smt.bv.or %c0_bv32, %c0_bv32 : !smt.bv<32>
    %27 = smt.eq %26, %c0_bv32 : !smt.bv<32>
    smt.assert %27
    %28 = smt.bv.xor %c0_bv32, %c0_bv32 : !smt.bv<32>
    %29 = smt.eq %28, %c0_bv32 : !smt.bv<32>
    smt.assert %29
    %30 = smt.bv.cmp slt %c0_bv32, %c0_bv32 : !smt.bv<32>
    smt.assert %30
    %31 = smt.bv.cmp sle %c0_bv32, %c0_bv32 : !smt.bv<32>
    smt.assert %31
    %32 = smt.bv.cmp sgt %c0_bv32, %c0_bv32 : !smt.bv<32>
    smt.assert %32
    %33 = smt.bv.cmp sge %c0_bv32, %c0_bv32 : !smt.bv<32>
    smt.assert %33
    %34 = smt.bv.cmp ult %c0_bv32, %c0_bv32 : !smt.bv<32>
    smt.assert %34
    %35 = smt.bv.cmp ule %c0_bv32, %c0_bv32 : !smt.bv<32>
    smt.assert %35
    %36 = smt.bv.cmp ugt %c0_bv32, %c0_bv32 : !smt.bv<32>
    smt.assert %36
    %37 = smt.bv.cmp uge %c0_bv32, %c0_bv32 : !smt.bv<32>
    smt.assert %37
    %38 = smt.bv.concat %c0_bv32, %c0_bv32 : !smt.bv<32>, !smt.bv<32>
    %39 = smt.bv.extract %38 from 8 : (!smt.bv<64>) -> !smt.bv<16>
    %40 = smt.bv.repeat 2 times %39 : !smt.bv<16>
    %41 = smt.eq %40, %c0_bv32 : !smt.bv<32>
    smt.assert %41
  }
}

"#,
            generic: r#""builtin.module"() ({
  "smt.solver"() ({
    %0 = "smt.bv.constant"() <{value = #smt.bv<0> : !smt.bv<32>}> : () -> !smt.bv<32>
    %1 = "smt.bv.neg"(%0) : (!smt.bv<32>) -> !smt.bv<32>
    %2 = "smt.eq"(%1, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%2) : (!smt.bool) -> ()
    %3 = "smt.bv.add"(%0, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %4 = "smt.eq"(%3, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%4) : (!smt.bool) -> ()
    %5 = "smt.bv.mul"(%0, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %6 = "smt.eq"(%5, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%6) : (!smt.bool) -> ()
    %7 = "smt.bv.urem"(%0, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %8 = "smt.eq"(%7, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%8) : (!smt.bool) -> ()
    %9 = "smt.bv.srem"(%0, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %10 = "smt.eq"(%9, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%10) : (!smt.bool) -> ()
    %11 = "smt.bv.smod"(%0, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %12 = "smt.eq"(%11, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%12) : (!smt.bool) -> ()
    %13 = "smt.bv.shl"(%0, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %14 = "smt.eq"(%13, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%14) : (!smt.bool) -> ()
    %15 = "smt.bv.lshr"(%0, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %16 = "smt.eq"(%15, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%16) : (!smt.bool) -> ()
    %17 = "smt.bv.ashr"(%0, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %18 = "smt.eq"(%17, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%18) : (!smt.bool) -> ()
    %19 = "smt.bv.udiv"(%0, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %20 = "smt.eq"(%19, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%20) : (!smt.bool) -> ()
    %21 = "smt.bv.sdiv"(%0, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %22 = "smt.eq"(%21, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%22) : (!smt.bool) -> ()
    %23 = "smt.bv.not"(%0) : (!smt.bv<32>) -> !smt.bv<32>
    %24 = "smt.eq"(%23, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%24) : (!smt.bool) -> ()
    %25 = "smt.bv.and"(%0, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %26 = "smt.eq"(%25, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%26) : (!smt.bool) -> ()
    %27 = "smt.bv.or"(%0, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %28 = "smt.eq"(%27, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%28) : (!smt.bool) -> ()
    %29 = "smt.bv.xor"(%0, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %30 = "smt.eq"(%29, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%30) : (!smt.bool) -> ()
    %31 = "smt.bv.cmp"(%0, %0) <{pred = 0 : i64}> : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%31) : (!smt.bool) -> ()
    %32 = "smt.bv.cmp"(%0, %0) <{pred = 1 : i64}> : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%32) : (!smt.bool) -> ()
    %33 = "smt.bv.cmp"(%0, %0) <{pred = 2 : i64}> : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%33) : (!smt.bool) -> ()
    %34 = "smt.bv.cmp"(%0, %0) <{pred = 3 : i64}> : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%34) : (!smt.bool) -> ()
    %35 = "smt.bv.cmp"(%0, %0) <{pred = 4 : i64}> : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%35) : (!smt.bool) -> ()
    %36 = "smt.bv.cmp"(%0, %0) <{pred = 5 : i64}> : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%36) : (!smt.bool) -> ()
    %37 = "smt.bv.cmp"(%0, %0) <{pred = 6 : i64}> : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%37) : (!smt.bool) -> ()
    %38 = "smt.bv.cmp"(%0, %0) <{pred = 7 : i64}> : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%38) : (!smt.bool) -> ()
    %39 = "smt.bv.concat"(%0, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<64>
    %40 = "smt.bv.extract"(%39) <{lowBit = 8 : i32}> : (!smt.bv<64>) -> !smt.bv<16>
    %41 = "smt.bv.repeat"(%40) : (!smt.bv<16>) -> !smt.bv<32>
    %42 = "smt.eq"(%41, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%42) : (!smt.bool) -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept smt_dialect_cover_2 {
            input: r#"smt.solver () : () -> () {
  %c0_bv32 = smt.bv.constant #smt.bv<0> : !smt.bv<32>
  %true = smt.constant true
  %false = smt.constant false


  %21 = smt.declare_fun "b" : !smt.bv<32>
  %23 = smt.eq %c0_bv32, %21 : !smt.bv<32>
  smt.assert %23


  %24 = smt.distinct %c0_bv32, %c0_bv32 : !smt.bv<32>
  smt.assert %24


  %20 = smt.declare_fun "a" : !smt.bool
  %38 = smt.ite %20, %c0_bv32, %21 : !smt.bv<32>
  %4 = smt.eq %c0_bv32, %38 : !smt.bv<32>
  smt.assert %4


  %39 = smt.not %true
  %40 = smt.and %39, %true, %false
  %41 = smt.or %40, %39, %true
  %42 = smt.xor %39, %41
  %43 = smt.implies %42, %false
  smt.assert %43


  %44 = smt.declare_fun "func1" : !smt.func<(!smt.bool, !smt.bool) !smt.bool>
  %45 = smt.apply_func %44(%true, %false) : !smt.func<(!smt.bool, !smt.bool) !smt.bool>
  smt.assert %45


  %1 = smt.forall ["a", "b"] {
  ^bb0(%arg2: !smt.int, %arg3: !smt.int):
    %2 = smt.eq %arg2, %arg3 : !smt.int
    smt.yield %2 : !smt.bool
  }
  smt.assert %1


  %2 = smt.exists {
  ^bb0(%arg2: !smt.int, %arg3: !smt.int):
    %3 = smt.eq %arg2, %arg3 : !smt.int
    smt.yield %3 : !smt.bool
  }
  smt.assert %2

  // Test: make sure that open parens from outside quantifier bodies are not
  // propagated into the body.
  %3 = smt.exists {
  ^bb0(%arg2: !smt.int, %arg3: !smt.int):
    %5 = smt.eq %arg2, %arg3 : !smt.int
    smt.yield %5 : !smt.bool
  }
  %5 = smt.exists {
  ^bb0(%arg2: !smt.int, %arg3: !smt.int):
    %6 = smt.eq %arg2, %arg3 : !smt.int
    smt.yield %6 : !smt.bool
  }
  %6 = smt.and %3, %5
  smt.assert %6

  smt.check sat {} unknown {} unsat {}

  smt.reset

  smt.push 1

  smt.pop 1

  smt.set_logic "AUFLIA"

}
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    %c0_bv32 = smt.bv.constant #smt.bv<0> : !smt.bv<32>
    %true = smt.constant true
    %false = smt.constant false
    %b = smt.declare_fun "b" : !smt.bv<32>
    %0 = smt.eq %c0_bv32, %b : !smt.bv<32>
    smt.assert %0
    %1 = smt.distinct %c0_bv32, %c0_bv32 : !smt.bv<32>
    smt.assert %1
    %a = smt.declare_fun "a" : !smt.bool
    %2 = smt.ite %a, %c0_bv32, %b : !smt.bv<32>
    %3 = smt.eq %c0_bv32, %2 : !smt.bv<32>
    smt.assert %3
    %4 = smt.not %true
    %5 = smt.and %4, %true, %false
    %6 = smt.or %5, %4, %true
    %7 = smt.xor %4, %6
    %8 = smt.implies %7, %false
    smt.assert %8
    %func1 = smt.declare_fun "func1" : !smt.func<(!smt.bool, !smt.bool) !smt.bool>
    %9 = smt.apply_func %func1(%true, %false) : !smt.func<(!smt.bool, !smt.bool) !smt.bool>
    smt.assert %9
    %10 = smt.forall ["a", "b"] {
    ^bb0(%arg0: !smt.int, %arg1: !smt.int):
      %15 = smt.eq %arg0, %arg1 : !smt.int
      smt.yield %15 : !smt.bool
    }
    smt.assert %10
    %11 = smt.exists {
    ^bb0(%arg0: !smt.int, %arg1: !smt.int):
      %15 = smt.eq %arg0, %arg1 : !smt.int
      smt.yield %15 : !smt.bool
    }
    smt.assert %11
    %12 = smt.exists {
    ^bb0(%arg0: !smt.int, %arg1: !smt.int):
      %15 = smt.eq %arg0, %arg1 : !smt.int
      smt.yield %15 : !smt.bool
    }
    %13 = smt.exists {
    ^bb0(%arg0: !smt.int, %arg1: !smt.int):
      %15 = smt.eq %arg0, %arg1 : !smt.int
      smt.yield %15 : !smt.bool
    }
    %14 = smt.and %12, %13
    smt.assert %14
    smt.check sat {
    } unknown {
    } unsat {
    }
    smt.reset
    smt.push 1
    smt.pop 1
    smt.set_logic "AUFLIA"
  }
}

"#,
            generic: r#""builtin.module"() ({
  "smt.solver"() ({
    %0 = "smt.bv.constant"() <{value = #smt.bv<0> : !smt.bv<32>}> : () -> !smt.bv<32>
    %1 = "smt.constant"() <{value = true}> : () -> !smt.bool
    %2 = "smt.constant"() <{value = false}> : () -> !smt.bool
    %3 = "smt.declare_fun"() <{namePrefix = "b"}> : () -> !smt.bv<32>
    %4 = "smt.eq"(%0, %3) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%4) : (!smt.bool) -> ()
    %5 = "smt.distinct"(%0, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%5) : (!smt.bool) -> ()
    %6 = "smt.declare_fun"() <{namePrefix = "a"}> : () -> !smt.bool
    %7 = "smt.ite"(%6, %0, %3) : (!smt.bool, !smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %8 = "smt.eq"(%0, %7) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%8) : (!smt.bool) -> ()
    %9 = "smt.not"(%1) : (!smt.bool) -> !smt.bool
    %10 = "smt.and"(%9, %1, %2) : (!smt.bool, !smt.bool, !smt.bool) -> !smt.bool
    %11 = "smt.or"(%10, %9, %1) : (!smt.bool, !smt.bool, !smt.bool) -> !smt.bool
    %12 = "smt.xor"(%9, %11) : (!smt.bool, !smt.bool) -> !smt.bool
    %13 = "smt.implies"(%12, %2) : (!smt.bool, !smt.bool) -> !smt.bool
    "smt.assert"(%13) : (!smt.bool) -> ()
    %14 = "smt.declare_fun"() <{namePrefix = "func1"}> : () -> !smt.func<(!smt.bool, !smt.bool) !smt.bool>
    %15 = "smt.apply_func"(%14, %1, %2) : (!smt.func<(!smt.bool, !smt.bool) !smt.bool>, !smt.bool, !smt.bool) -> !smt.bool
    "smt.assert"(%15) : (!smt.bool) -> ()
    %16 = "smt.forall"() <{boundVarNames = ["a", "b"], weight = 0 : i32}> ({
    ^bb0(%arg6: !smt.int, %arg7: !smt.int):
      %24 = "smt.eq"(%arg6, %arg7) : (!smt.int, !smt.int) -> !smt.bool
      "smt.yield"(%24) : (!smt.bool) -> ()
    }) : () -> !smt.bool
    "smt.assert"(%16) : (!smt.bool) -> ()
    %17 = "smt.exists"() <{weight = 0 : i32}> ({
    ^bb0(%arg4: !smt.int, %arg5: !smt.int):
      %23 = "smt.eq"(%arg4, %arg5) : (!smt.int, !smt.int) -> !smt.bool
      "smt.yield"(%23) : (!smt.bool) -> ()
    }) : () -> !smt.bool
    "smt.assert"(%17) : (!smt.bool) -> ()
    %18 = "smt.exists"() <{weight = 0 : i32}> ({
    ^bb0(%arg2: !smt.int, %arg3: !smt.int):
      %22 = "smt.eq"(%arg2, %arg3) : (!smt.int, !smt.int) -> !smt.bool
      "smt.yield"(%22) : (!smt.bool) -> ()
    }) : () -> !smt.bool
    %19 = "smt.exists"() <{weight = 0 : i32}> ({
    ^bb0(%arg0: !smt.int, %arg1: !smt.int):
      %21 = "smt.eq"(%arg0, %arg1) : (!smt.int, !smt.int) -> !smt.bool
      "smt.yield"(%21) : (!smt.bool) -> ()
    }) : () -> !smt.bool
    %20 = "smt.and"(%18, %19) : (!smt.bool, !smt.bool) -> !smt.bool
    "smt.assert"(%20) : (!smt.bool) -> ()
    "smt.check"() ({
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }) : () -> ()
    "smt.reset"() : () -> ()
    "smt.push"() <{count = 1 : i32}> : () -> ()
    "smt.pop"() <{count = 1 : i32}> : () -> ()
    "smt.set_logic"() <{logic = "AUFLIA"}> : () -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept smt_dialect_cover_3 {
            input: r#"func.func @bitvectors() {
  %c5_bv32 = smt.bv.constant #smt.bv<5> : !smt.bv<32> {smt.some_attr}
  %c92_bv8 = smt.bv.constant #smt.bv<0x5c> : !smt.bv<8> {smt.some_attr}
  %c-1_bv8 = smt.bv.constant #smt.bv<-1> : !smt.bv<8>
  %c-1_bv1_neg = smt.bv.constant #smt.bv<-1> : !smt.bv<1>
  %c-1_bv1_pos = smt.bv.constant #smt.bv<1> : !smt.bv<1>

  %c = smt.bv.constant #smt.bv<0> : !smt.bv<32>

  %0 = smt.bv.neg %c {smt.some_attr} : !smt.bv<32>
  %1 = smt.bv.add %c, %c {smt.some_attr} : !smt.bv<32>
  %3 = smt.bv.mul %c, %c {smt.some_attr} : !smt.bv<32>
  %4 = smt.bv.urem %c, %c {smt.some_attr} : !smt.bv<32>
  %5 = smt.bv.srem %c, %c {smt.some_attr} : !smt.bv<32>
  %7 = smt.bv.smod %c, %c {smt.some_attr} : !smt.bv<32>
  %8 = smt.bv.shl %c, %c {smt.some_attr} : !smt.bv<32>
  %9 = smt.bv.lshr %c, %c {smt.some_attr} : !smt.bv<32>
  %10 = smt.bv.ashr %c, %c {smt.some_attr} : !smt.bv<32>
  %11 = smt.bv.udiv %c, %c {smt.some_attr} : !smt.bv<32>
  %12 = smt.bv.sdiv %c, %c {smt.some_attr} : !smt.bv<32>

  %13 = smt.bv.not %c {smt.some_attr} : !smt.bv<32>
  %14 = smt.bv.and %c, %c {smt.some_attr} : !smt.bv<32>
  %15 = smt.bv.or %c, %c {smt.some_attr} : !smt.bv<32>
  %16 = smt.bv.xor %c, %c {smt.some_attr} : !smt.bv<32>

  %17 = smt.bv.cmp slt %c, %c {smt.some_attr} : !smt.bv<32>
  %18 = smt.bv.cmp sle %c, %c {smt.some_attr} : !smt.bv<32>
  %19 = smt.bv.cmp sgt %c, %c {smt.some_attr} : !smt.bv<32>
  %20 = smt.bv.cmp sge %c, %c {smt.some_attr} : !smt.bv<32>
  %21 = smt.bv.cmp ult %c, %c {smt.some_attr} : !smt.bv<32>
  %22 = smt.bv.cmp ule %c, %c {smt.some_attr} : !smt.bv<32>
  %23 = smt.bv.cmp ugt %c, %c {smt.some_attr} : !smt.bv<32>
  %24 = smt.bv.cmp uge %c, %c {smt.some_attr} : !smt.bv<32>

  %25 = smt.bv.concat %c, %c {smt.some_attr} : !smt.bv<32>, !smt.bv<32>
  %26 = smt.bv.extract %c from 8 {smt.some_attr} : (!smt.bv<32>) -> !smt.bv<16>
  %27 = smt.bv.repeat 2 times %c {smt.some_attr} : !smt.bv<32>

  %29 = smt.bv2int %c {smt.some_attr} : !smt.bv<32>
  %28 = smt.bv2int %c signed {smt.some_attr} : !smt.bv<32>

  return
}
"#,
            custom: r#"module {
  func.func @bitvectors() {
    %c5_bv32 = smt.bv.constant #smt.bv<5> : !smt.bv<32> {smt.some_attr}
    %c92_bv8 = smt.bv.constant #smt.bv<92> : !smt.bv<8> {smt.some_attr}
    %c-1_bv8 = smt.bv.constant #smt.bv<-1> : !smt.bv<8>
    %c-1_bv1 = smt.bv.constant #smt.bv<-1> : !smt.bv<1>
    %c-1_bv1_0 = smt.bv.constant #smt.bv<-1> : !smt.bv<1>
    %c0_bv32 = smt.bv.constant #smt.bv<0> : !smt.bv<32>
    %0 = smt.bv.neg %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %1 = smt.bv.add %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %2 = smt.bv.mul %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %3 = smt.bv.urem %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %4 = smt.bv.srem %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %5 = smt.bv.smod %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %6 = smt.bv.shl %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %7 = smt.bv.lshr %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %8 = smt.bv.ashr %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %9 = smt.bv.udiv %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %10 = smt.bv.sdiv %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %11 = smt.bv.not %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %12 = smt.bv.and %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %13 = smt.bv.or %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %14 = smt.bv.xor %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %15 = smt.bv.cmp slt %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %16 = smt.bv.cmp sle %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %17 = smt.bv.cmp sgt %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %18 = smt.bv.cmp sge %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %19 = smt.bv.cmp ult %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %20 = smt.bv.cmp ule %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %21 = smt.bv.cmp ugt %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %22 = smt.bv.cmp uge %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %23 = smt.bv.concat %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>, !smt.bv<32>
    %24 = smt.bv.extract %c0_bv32 from 8 {smt.some_attr} : (!smt.bv<32>) -> !smt.bv<16>
    %25 = smt.bv.repeat 2 times %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %26 = smt.bv2int %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %27 = smt.bv2int %c0_bv32 signed {smt.some_attr} : !smt.bv<32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "bitvectors"}> ({
    %0 = "smt.bv.constant"() <{value = #smt.bv<5> : !smt.bv<32>}> {smt.some_attr} : () -> !smt.bv<32>
    %1 = "smt.bv.constant"() <{value = #smt.bv<92> : !smt.bv<8>}> {smt.some_attr} : () -> !smt.bv<8>
    %2 = "smt.bv.constant"() <{value = #smt.bv<-1> : !smt.bv<8>}> : () -> !smt.bv<8>
    %3 = "smt.bv.constant"() <{value = #smt.bv<-1> : !smt.bv<1>}> : () -> !smt.bv<1>
    %4 = "smt.bv.constant"() <{value = #smt.bv<-1> : !smt.bv<1>}> : () -> !smt.bv<1>
    %5 = "smt.bv.constant"() <{value = #smt.bv<0> : !smt.bv<32>}> : () -> !smt.bv<32>
    %6 = "smt.bv.neg"(%5) {smt.some_attr} : (!smt.bv<32>) -> !smt.bv<32>
    %7 = "smt.bv.add"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %8 = "smt.bv.mul"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %9 = "smt.bv.urem"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %10 = "smt.bv.srem"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %11 = "smt.bv.smod"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %12 = "smt.bv.shl"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %13 = "smt.bv.lshr"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %14 = "smt.bv.ashr"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %15 = "smt.bv.udiv"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %16 = "smt.bv.sdiv"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %17 = "smt.bv.not"(%5) {smt.some_attr} : (!smt.bv<32>) -> !smt.bv<32>
    %18 = "smt.bv.and"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %19 = "smt.bv.or"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %20 = "smt.bv.xor"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %21 = "smt.bv.cmp"(%5, %5) <{pred = 0 : i64}> {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %22 = "smt.bv.cmp"(%5, %5) <{pred = 1 : i64}> {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %23 = "smt.bv.cmp"(%5, %5) <{pred = 2 : i64}> {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %24 = "smt.bv.cmp"(%5, %5) <{pred = 3 : i64}> {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %25 = "smt.bv.cmp"(%5, %5) <{pred = 4 : i64}> {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %26 = "smt.bv.cmp"(%5, %5) <{pred = 5 : i64}> {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %27 = "smt.bv.cmp"(%5, %5) <{pred = 6 : i64}> {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %28 = "smt.bv.cmp"(%5, %5) <{pred = 7 : i64}> {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %29 = "smt.bv.concat"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<64>
    %30 = "smt.bv.extract"(%5) <{lowBit = 8 : i32}> {smt.some_attr} : (!smt.bv<32>) -> !smt.bv<16>
    %31 = "smt.bv.repeat"(%5) {smt.some_attr} : (!smt.bv<32>) -> !smt.bv<64>
    %32 = "smt.bv2int"(%5) {smt.some_attr} : (!smt.bv<32>) -> !smt.int
    %33 = "smt.bv2int"(%5) <{is_signed}> {smt.some_attr} : (!smt.bv<32>) -> !smt.int
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify smt_rule_cover_0 {
            input: r#""builtin.module"() ({
  "smt.solver"() ({
    %0 = "smt.int.constant"() <{value = 5 : ui4}> : () -> !smt.int
    %1 = "smt.int.constant"() <{value = 10 : ui8}> : () -> !smt.int
    %2 = "smt.int.add"(%0, %0, %0) : (!smt.int, !smt.int, !smt.int) -> !smt.int
    %3 = "smt.eq"(%2, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%3) : (!smt.bool) -> ()
    %4 = "smt.int.mul"(%0, %0, %0) : (!smt.int, !smt.int, !smt.int) -> !smt.int
    %5 = "smt.eq"(%4, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%5) : (!smt.bool) -> ()
    %6 = "smt.int.sub"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %7 = "smt.eq"(%6, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%7) : (!smt.bool) -> ()
    %8 = "smt.int.div"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %9 = "smt.eq"(%8, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%9) : (!smt.bool) -> ()
    %10 = "smt.int.mod"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %11 = "smt.eq"(%10, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%11) : (!smt.bool) -> ()
    %12 = "smt.int.cmp"(%0, %0) <{pred = 1 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%12) : (!smt.bool) -> ()
    %13 = "smt.int.cmp"(%0, %0) <{pred = 0 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%13) : (!smt.bool) -> ()
    %14 = "smt.int.cmp"(%0, %0) <{pred = 3 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%14) : (!smt.bool) -> ()
    %15 = "smt.int.cmp"(%0, %0) <{pred = 2 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%15) : (!smt.bool) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has "smt.assert"(%15) : (!smt.bool) -> ()"#,
        }
        reject_verify smt_rule_cover_1 {
            input: r#""builtin.module"() ({
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "smt.solver"() ({
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %0 = "smt.int.constant"() <{value = 5 : ui4}> : () -> !smt.int
    %1 = "smt.int.constant"() <{value = 10 : ui8}> : () -> !smt.int
    %2 = "smt.int.add"(%0, %0, %0) : (!smt.int, !smt.int, !smt.int) -> !smt.int
    %3 = "smt.eq"(%2, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%3) : (!smt.bool) -> ()
    %4 = "smt.int.mul"(%0, %0, %0) : (!smt.int, !smt.int, !smt.int) -> !smt.int
    %5 = "smt.eq"(%4, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%5) : (!smt.bool) -> ()
    %6 = "smt.int.sub"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %7 = "smt.eq"(%6, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%7) : (!smt.bool) -> ()
    %8 = "smt.int.div"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %9 = "smt.eq"(%8, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%9) : (!smt.bool) -> ()
    %10 = "smt.int.mod"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %11 = "smt.eq"(%10, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%11) : (!smt.bool) -> ()
    %12 = "smt.int.cmp"(%0, %0) <{pred = 1 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%12) : (!smt.bool) -> ()
    %13 = "smt.int.cmp"(%0, %0) <{pred = 0 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%13) : (!smt.bool) -> ()
    %14 = "smt.int.cmp"(%0, %0) <{pred = 3 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%14) : (!smt.bool) -> ()
    %15 = "smt.int.cmp"(%0, %0) <{pred = 2 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%15) : (!smt.bool) -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
    }
}
