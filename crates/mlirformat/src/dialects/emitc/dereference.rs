#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `emitc.dereference %p : !emitc.ptr<t>` (EmitC.td): the result `!emitc.lvalue<t>`
#[mlir::op(
    "emitc.dereference",
    custom,
    results(result),
    types(
        "pointer" = Tp::Dialect("emitc.ptr"),
        "result" = Tp::Dialect("emitc.lvalue")
    )
)]
pub struct DereferenceOp<'a> {
    #[slot(pointer_ty)]
    pub pointer: crate::ValueId,
    pub pointer_ty: crate::Type<'a>,
    pub result: crate::Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for DereferenceOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.pointer)?;
        write!(p, " : {}", self.pointer_ty)?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for DereferenceOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> Parse<'a> for DereferenceOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let pointer = p.value()?;
        p.expect(":")?;
        let pointer_ty = p.ty()?;
        let attrs = p.opt_dict()?;
        let crate::Type::Extended(e) = &pointer_ty else { return p.err("expected an `!emitc.ptr`") };
        let (true, Some(inner)) = (e.name == "emitc.ptr", e.inner()) else { return p.err("expected an `!emitc.ptr`") };
        let result = match Parser::read(&alloc::format!("!emitc.lvalue<{inner}>"), |q| q.ty()) {
            Ok(t) => t.owned(),
            Err(e) => return p.err(alloc::format!("{e:?}")),
        };
        let (__pointer, __pointer_ty, __result, __attrs, __loc,) = (pointer, pointer_ty, result, attrs, p.opt_loc()?,);
        let op = DereferenceOp { pointer_ty: __pointer_ty, ..Default::default() };
        let state = DereferenceOp::state(DereferenceOpParts { pointer: __pointer, result: __result }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dereference_upstream {
            input: r#"func.func @dereference(%arg0: !emitc.ptr<i32>) {
  %1 = emitc.dereference %arg0 : !emitc.ptr<i32>
  return
}
"#,
            custom: r#"module {
  func.func @dereference(%arg0: !emitc.ptr<i32>) {
    %0 = emitc.dereference %arg0 : !emitc.ptr<i32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!emitc.ptr<i32>) -> (), sym_name = "dereference"}> ({
  ^bb0(%arg0: !emitc.ptr<i32>):
    %0 = "emitc.dereference"(%arg0) : (!emitc.ptr<i32>) -> !emitc.lvalue<i32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::Parse<'a> for DereferenceOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.err("`DereferenceOp`: its custom form is not read yet (phase 4 2c)")
    }
}
