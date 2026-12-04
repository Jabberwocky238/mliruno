#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `wasmssa.local of type i32` (WasmSSAOps.td): the result `!wasmssa<local ref to i32>`
#[mlir::op(
    "wasmssa.local",
    custom,
    results(result),
    types(
        "type" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Int(
                Some(128),
                Some(Sign::Signless)
            ),
            Tp::Dialect("wasmssa.funcref"),
            Tp::Dialect("wasmssa.externref")
        ]),
        "result" = Tp::Dialect("wasmssa.local")
    )
)]
pub struct LocalOp<'a> {
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl crate::op::Print for LocalOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        use crate::op::Op;
        use core::fmt::Write;
        let Attribute::Type(t) = &self.type_ else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        write!(p, " of type {t}")?;
        p.attr_dict("", &self.attrs, &[])
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for LocalOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> Parse<'a> for LocalOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        use crate::op::Op;
        p.expect_lit("of")?;
        p.expect_lit("type")?;
        let t = p.ty()?;
        let attrs = p.opt_dict()?;
        let result = match Parser::read(&format!("!wasmssa<local ref to {t}>"), |q| q.ty()) {
            Ok(r) => r.owned(),
            Err(e) => return p.err(format!("{e:?}")),
        };
        let (__type_, __result, __attrs, __loc,) = (Attribute::Type(t), result, attrs, p.opt_loc()?,);
        let op = LocalOp { type_: __type_, ..Default::default() };
        let state = LocalOp::state(p, LocalOpParts { result: __result }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept local_accept_0 {
            input: r#"module {
  wasmssa.func @func_0() -> f32 {
    %0 = wasmssa.local of type f32
    %1 = wasmssa.local of type f32
    %2 = wasmssa.const 8.000000e+00 : f32
    %3 = wasmssa.const 1.200000e+01 : f32
    %4 = wasmssa.add %2 %3 : f32
    wasmssa.return %4 : f32
  }
  wasmssa.func @func_1() -> i32 {
    %0 = wasmssa.local of type i32
    %1 = wasmssa.local of type i32
    %2 = wasmssa.const 8 : i32
    %3 = wasmssa.const 12 : i32
    %4 = wasmssa.add %2 %3 : i32
    wasmssa.return %4 : i32
  }
  wasmssa.func @func_2(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.const 3 : i32
    wasmssa.return %0 : i32
  }
}
"#,
            custom: r#"module {
  wasmssa.func @func_0() -> f32 {
    %0 = wasmssa.local of type f32
    %1 = wasmssa.local of type f32
    %2 = wasmssa.const 8.000000e+00 : f32
    %3 = wasmssa.const 1.200000e+01 : f32
    %4 = wasmssa.add %2 %3 : f32
    wasmssa.return %4 : f32
  }
  wasmssa.func @func_1() -> i32 {
    %0 = wasmssa.local of type i32
    %1 = wasmssa.local of type i32
    %2 = wasmssa.const 8 : i32
    %3 = wasmssa.const 12 : i32
    %4 = wasmssa.add %2 %3 : i32
    wasmssa.return %4 : i32
  }
  wasmssa.func @func_2(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.const 3 : i32
    wasmssa.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "func_0"}> ({
    %6 = "wasmssa.local"() <{type = f32}> : () -> !wasmssa<local ref to f32>
    %7 = "wasmssa.local"() <{type = f32}> : () -> !wasmssa<local ref to f32>
    %8 = "wasmssa.const"() <{value = 8.000000e+00 : f32}> : () -> f32
    %9 = "wasmssa.const"() <{value = 1.200000e+01 : f32}> : () -> f32
    %10 = "wasmssa.add"(%8, %9) : (f32, f32) -> f32
    "wasmssa.return"(%10) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> i32, sym_name = "func_1"}> ({
    %1 = "wasmssa.local"() <{type = i32}> : () -> !wasmssa<local ref to i32>
    %2 = "wasmssa.local"() <{type = i32}> : () -> !wasmssa<local ref to i32>
    %3 = "wasmssa.const"() <{value = 8 : i32}> : () -> i32
    %4 = "wasmssa.const"() <{value = 12 : i32}> : () -> i32
    %5 = "wasmssa.add"(%3, %4) : (i32, i32) -> i32
    "wasmssa.return"(%5) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (i32) -> i32, sym_name = "func_2"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %0 = "wasmssa.const"() <{value = 3 : i32}> : () -> i32
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept local_accept_1 {
            input: r#"wasmssa.func exported @func_0() -> f32 {
  %0 = wasmssa.local of type f32
  %1 = wasmssa.local of type f32
  %2 = wasmssa.const 8.000000e+00 : f32
  wasmssa.local_set %0 : ref to f32 to %2 : f32
  %3 = wasmssa.local_get %0 : ref to f32
  %4 = wasmssa.const 1.200000e+01 : f32
  %5 = wasmssa.local_tee %1 : ref to f32 to %4 : f32
  %6 = wasmssa.add %3 %5 : f32
  wasmssa.return %6 : f32
}

wasmssa.func exported @func_1() -> i32 {
  %0 = wasmssa.local of type i32
  %1 = wasmssa.local of type i32
  %2 = wasmssa.const 8 : i32
  wasmssa.local_set %0 : ref to i32 to %2 : i32
  %3 = wasmssa.local_get %0 : ref to i32
  %4 = wasmssa.const 12 : i32
  %5 = wasmssa.local_tee %1 : ref to i32 to %4 : i32
  %6 = wasmssa.add %3 %5 : i32
  wasmssa.return %6 : i32
}

wasmssa.func exported @func_2(%arg0: !wasmssa<local ref to i32>) -> i32 {
  %1 = wasmssa.const 3 : i32
  wasmssa.local_set %arg0 : ref to i32 to %1 : i32
  %2 = wasmssa.local_get %arg0 : ref to i32
  wasmssa.return %2 : i32
}
"#,
            custom: r#"module {
  wasmssa.func exported @func_0() -> f32 {
    %0 = wasmssa.local of type f32
    %1 = wasmssa.local of type f32
    %2 = wasmssa.const 8.000000e+00 : f32
    wasmssa.local_set %0 : ref to f32 to %2 : f32
    %3 = wasmssa.local_get %0 : ref to f32
    %4 = wasmssa.const 1.200000e+01 : f32
    %5 = wasmssa.local_tee %1 : ref to f32 to %4 : f32
    %6 = wasmssa.add %3 %5 : f32
    wasmssa.return %6 : f32
  }
  wasmssa.func exported @func_1() -> i32 {
    %0 = wasmssa.local of type i32
    %1 = wasmssa.local of type i32
    %2 = wasmssa.const 8 : i32
    wasmssa.local_set %0 : ref to i32 to %2 : i32
    %3 = wasmssa.local_get %0 : ref to i32
    %4 = wasmssa.const 12 : i32
    %5 = wasmssa.local_tee %1 : ref to i32 to %4 : i32
    %6 = wasmssa.add %3 %5 : i32
    wasmssa.return %6 : i32
  }
  wasmssa.func exported @func_2(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.const 3 : i32
    wasmssa.local_set %arg0 : ref to i32 to %0 : i32
    %1 = wasmssa.local_get %arg0 : ref to i32
    wasmssa.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = () -> f32, sym_name = "func_0"}> ({
    %9 = "wasmssa.local"() <{type = f32}> : () -> !wasmssa<local ref to f32>
    %10 = "wasmssa.local"() <{type = f32}> : () -> !wasmssa<local ref to f32>
    %11 = "wasmssa.const"() <{value = 8.000000e+00 : f32}> : () -> f32
    "wasmssa.local_set"(%9, %11) : (!wasmssa<local ref to f32>, f32) -> ()
    %12 = "wasmssa.local_get"(%9) : (!wasmssa<local ref to f32>) -> f32
    %13 = "wasmssa.const"() <{value = 1.200000e+01 : f32}> : () -> f32
    %14 = "wasmssa.local_tee"(%10, %13) : (!wasmssa<local ref to f32>, f32) -> f32
    %15 = "wasmssa.add"(%12, %14) : (f32, f32) -> f32
    "wasmssa.return"(%15) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = () -> i32, sym_name = "func_1"}> ({
    %2 = "wasmssa.local"() <{type = i32}> : () -> !wasmssa<local ref to i32>
    %3 = "wasmssa.local"() <{type = i32}> : () -> !wasmssa<local ref to i32>
    %4 = "wasmssa.const"() <{value = 8 : i32}> : () -> i32
    "wasmssa.local_set"(%2, %4) : (!wasmssa<local ref to i32>, i32) -> ()
    %5 = "wasmssa.local_get"(%2) : (!wasmssa<local ref to i32>) -> i32
    %6 = "wasmssa.const"() <{value = 12 : i32}> : () -> i32
    %7 = "wasmssa.local_tee"(%3, %6) : (!wasmssa<local ref to i32>, i32) -> i32
    %8 = "wasmssa.add"(%5, %7) : (i32, i32) -> i32
    "wasmssa.return"(%8) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "func_2"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %0 = "wasmssa.const"() <{value = 3 : i32}> : () -> i32
    "wasmssa.local_set"(%arg0, %0) : (!wasmssa<local ref to i32>, i32) -> ()
    %1 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    "wasmssa.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::Parse<'a> for LocalOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.err("`LocalOp`: its custom form is not read yet (phase 4 2c)")
    }
}
