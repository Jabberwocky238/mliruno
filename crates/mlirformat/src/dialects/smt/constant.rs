#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use crate::{AsmNamed, Operation};

/// `smt.constant`: Produce a constant boolean
///
/// Produces the constant expressions 'true' and 'false' as described in the
/// [Core theory](https://smtlib.cs.uiowa.edu/Theories/Core.smt2) of the SMT-LIB
/// Standard 2.7.
#[mlir::op(
    "smt.constant",
    asm_names = names,
    format = "$value attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike
    ),
    effects(),
    ods("value" = C::Bool),
    types("result" = Tp::Dialect("smt.bool"))
)]
pub struct BoolConstantOp<'a> {
    pub value: Attribute<'a>,
    #[dtype(is = "!smt.bool")]
    pub result: Type<'a>,
}

/// MLIR's `smt::BoolConstantOp::getAsmResultNames`: `%true` / `%false`
fn names<'a, O: crate::Registry<'a>>(op: &BoolConstantOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    vec![Some(String::from(if matches!(crate::Op::prop(op, "value").as_ref(), Some(Attribute::Bool(true))) { "true" } else { "false" }))]
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept constant_accept_0 {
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
    }
}
