#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Read;
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use crate::{AsmNamed};

/// `smt.int.constant -123` (SMTOps.cpp): the value an APInt of the width MLIR's parser reads it
/// in (four bits a decimal digit), unsigned (`3973 : ui12`), written signed
#[mlir::op(
    "smt.int.constant",
    asm_names = names,
    custom,
    results(result),
    types("result" = Tp::Dialect("smt.int"))
)]
pub struct IntConstantOp<'a> {
    pub value: Attribute<'a>,
    #[dtype(is = "!smt.int")]
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for IntConstantOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let Attribute::Int { lit, ty: Some(Type::Integer { width, .. }) } = &self.value else { return self.print_generic(p) };
        let (lit, width) = (lit.as_ref(), *width);
        let Some(mut limbs) = text_limbs(lit.trim_start_matches('-'), width).filter(|_| width > 0 && !lit.starts_with('-')) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        // (MLIR writes the APInt signed)
        if top_bit(&limbs, width) {
            negate(&mut limbs, width);
            p.write_char('-')?;
        }
        p.write_str(&limbs_text(&limbs))?;
        p.attr_dict("", &self.attrs, &["value"])?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for IntConstantOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for IntConstantOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        p.ws();
        let negative = p.eat("-");
        p.ws();
        let rest = p.rest();
        let n = rest.bytes().take_while(u8::is_ascii_digit).count();
        if n == 0 {
            return p.err("expected integer value");
        }
        let text = &rest[..n];
        p.seek(p.pos() + n);
        // `StringRef::getAsInteger`: four bits a digit after the leading zeros, 64 for zero
        let digits = text.trim_start_matches('0');
        let mut width = if digits.is_empty() { 64 } else { 4 * digits.len() as u32 };
        let mut limbs = text_limbs(digits, width).unwrap_or_default();
        if top_bit(&limbs, width) {
            width += 1;
            limbs.resize(width.div_ceil(32) as usize, 0);
        }
        if negative {
            negate(&mut limbs, width);
        }
        let value = Attribute::Int { lit: Str::Owned(limbs_text(&limbs)), ty: Some(Type::Integer { signedness: crate::Signedness::Unsigned, width }) };
        let attrs = p.opt_dict()?;
        let result = Type::from_text("!smt.int").or_else(|e| p.err(e.msg))?.owned();
        let (__value, __result, __attrs, __loc,) = (value, result, attrs, p.opt_loc()?,);
        let op = IntConstantOp { value: __value, ..Default::default() };
        let state = IntConstantOp::state(p, IntConstantOpParts { result: __result }, __attrs, __loc);
        Ok((op, state))
    }
}

/// MLIR's `smt::IntConstantOp::getAsmResultNames`: `%c<value>`, the value signed as it prints
fn names<'a, O: crate::Registry<'a>>(op: &IntConstantOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    let v = match crate::Op::prop(op, "value").as_ref() {
        Some(Attribute::Int { lit, ty: Some(Type::Integer { width, .. }) }) if *width > 0 && !lit.starts_with('-') => match text_limbs(lit.trim(), *width) {
            Some(mut limbs) if top_bit(&limbs, *width) => {
                negate(&mut limbs, *width);
                format!("-{}", limbs_text(&limbs))
            }
            _ => String::from(lit.trim()),
        },
        Some(Attribute::Int { lit, .. }) => String::from(lit.trim()),
        _ => String::new(),
    };
    vec![Some(format!("c{v}"))]
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept int_constant_accept_0 {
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
        accept int_constant_accept_1 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @schedule_with_param_as_a_bool(%arg0: !transform.any_op {transform.readonly}) {
    %param_as_param = transform.param.constant true -> !transform.param<i1>

    transform.smt.constrain_params(%param_as_param) : (!transform.param<i1>) -> () {
      ^bb0(%param_as_smt_var: !smt.bool):
      %c0 = smt.int.constant 0
      %c1 = smt.int.constant 1
      %falsehood = smt.eq %c0, %c1 : !smt.int
      %true_iff_param_is = smt.or %param_as_smt_var, %falsehood
      smt.assert %true_iff_param_is
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @schedule_with_param_as_a_bool(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.param.constant true -> !transform.param<i1>
    transform.smt.constrain_params(%0) : (!transform.param<i1>) -> () {
    ^bb0(%arg1: !smt.bool):
      %c0 = smt.int.constant 0
      %c1 = smt.int.constant 1
      %1 = smt.eq %c0, %c1 : !smt.int
      %2 = smt.or %arg1, %1
      smt.assert %2
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "schedule_with_param_as_a_bool"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.param.constant"() <{value = true}> : () -> !transform.param<i1>
    "transform.smt.constrain_params"(%0) ({
    ^bb0(%arg1: !smt.bool):
      %1 = "smt.int.constant"() <{value = 0 : ui64}> : () -> !smt.int
      %2 = "smt.int.constant"() <{value = 1 : ui4}> : () -> !smt.int
      %3 = "smt.eq"(%1, %2) : (!smt.int, !smt.int) -> !smt.bool
      %4 = "smt.or"(%arg1, %3) : (!smt.bool, !smt.bool) -> !smt.bool
      "smt.assert"(%4) : (!smt.bool) -> ()
      "smt.yield"() : () -> ()
    }) : (!transform.param<i1>) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept int_constant_accept_2 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @schedule_with_constrained_param(%arg0: !transform.any_op {transform.readonly}) {
    %param_as_param = transform.param.constant 42 -> !transform.param<i64>

    transform.smt.constrain_params(%param_as_param) : (!transform.param<i64>) -> () {
      ^bb0(%param_as_smt_var: !smt.int):
      %c0 = smt.int.constant 0
      %c43 = smt.int.constant 43
      %lower_bound = smt.int.cmp le %c0, %param_as_smt_var
      smt.assert %lower_bound
      %upper_bound = smt.int.cmp le %param_as_smt_var, %c43
      smt.assert %upper_bound
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @schedule_with_constrained_param(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.param.constant 42 : i64 -> !transform.param<i64>
    transform.smt.constrain_params(%0) : (!transform.param<i64>) -> () {
    ^bb0(%arg1: !smt.int):
      %c0 = smt.int.constant 0
      %c43 = smt.int.constant 43
      %1 = smt.int.cmp le %c0, %arg1
      smt.assert %1
      %2 = smt.int.cmp le %arg1, %c43
      smt.assert %2
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "schedule_with_constrained_param"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.param.constant"() <{value = 42 : i64}> : () -> !transform.param<i64>
    "transform.smt.constrain_params"(%0) ({
    ^bb0(%arg1: !smt.int):
      %1 = "smt.int.constant"() <{value = 0 : ui64}> : () -> !smt.int
      %2 = "smt.int.constant"() <{value = 43 : ui8}> : () -> !smt.int
      %3 = "smt.int.cmp"(%1, %arg1) <{pred = 1 : i64}> : (!smt.int, !smt.int) -> !smt.bool
      "smt.assert"(%3) : (!smt.bool) -> ()
      %4 = "smt.int.cmp"(%arg1, %2) <{pred = 1 : i64}> : (!smt.int, !smt.int) -> !smt.bool
      "smt.assert"(%4) : (!smt.bool) -> ()
      "smt.yield"() : () -> ()
    }) : (!transform.param<i64>) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
