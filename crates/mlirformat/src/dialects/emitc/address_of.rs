#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `emitc.address_of %v : !emitc.lvalue<t>` (EmitC.td): the result `!emitc.ptr<t>`
#[mlir::op(
    "emitc.address_of",
    custom,
    results(result),
    types(
        "reference" = Tp::Dialect("emitc.lvalue"),
        "result" = Tp::Dialect("emitc.ptr")
    )
)]
pub struct AddressOfOp<'a> {
    #[slot(reference_ty)]
    pub reference: crate::ValueId,
    pub reference_ty: crate::Type<'a>,
    pub result: crate::Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for AddressOfOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.reference)?;
        write!(p, " : {}", self.reference_ty)?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for AddressOfOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> Parse<'a> for AddressOfOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let reference = p.value()?;
        p.expect(":")?;
        let reference_ty = p.ty()?;
        let attrs = p.opt_dict()?;
        let crate::Type::Extended(e) = &reference_ty else { return p.err("expected an `!emitc.lvalue`") };
        let (true, Some(inner)) = (e.name == "emitc.lvalue", e.inner()) else { return p.err("expected an `!emitc.lvalue`") };
        let result = match Parser::read(&alloc::format!("!emitc.ptr<{inner}>"), |q| q.ty()) {
            Ok(t) => t.owned(),
            Err(e) => return p.err(alloc::format!("{e:?}")),
        };
        let (__reference, __reference_ty, __result, __attrs, __loc,) = (reference, reference_ty, result, attrs, p.opt_loc()?,);
        let op = AddressOfOp { reference_ty: __reference_ty, ..Default::default() };
        let state = AddressOfOp::state(AddressOfOpParts { reference: __reference, result: __result }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept address_of_accept_0 {
            input: r#"emitc.func @lvalue_variables(%v1: i32, %v2: i32) -> i32 {
  %val = emitc.mul %v1, %v2 : (i32, i32) -> i32
  %variable = "emitc.variable"() {value = #emitc.opaque<"">} : () -> !emitc.lvalue<i32> 
  emitc.assign %val : i32 to %variable : !emitc.lvalue<i32>
  %addr = emitc.address_of %variable : !emitc.lvalue<i32>
  emitc.call @zero (%addr) : (!emitc.ptr<i32>) -> ()
  %updated_val = emitc.load %variable : !emitc.lvalue<i32>
  %neg_one = "emitc.constant"() {value = -1 : i32} : () -> i32
  emitc.assign %neg_one : i32 to %variable : !emitc.lvalue<i32>
  emitc.return %updated_val : i32
}


emitc.func @zero(%arg0: !emitc.ptr<i32>) attributes {specifiers = ["extern"]}
"#,
            custom: r#"module {
  emitc.func @lvalue_variables(%arg0: i32, %arg1: i32) -> i32 {
    %0 = mul %arg0, %arg1 : (i32, i32) -> i32
    %1 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    assign %0 : i32 to %1 : <i32>
    %2 = address_of %1 : !emitc.lvalue<i32>
    call @zero(%2) : (!emitc.ptr<i32>) -> ()
    %3 = load %1 : <i32>
    %4 = "emitc.constant"() <{value = -1 : i32}> : () -> i32
    assign %4 : i32 to %1 : <i32>
    return %3 : i32
  }
  emitc.func @zero(!emitc.ptr<i32>) attributes {specifiers = ["extern"]}
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.func"() <{function_type = (i32, i32) -> i32, sym_name = "lvalue_variables"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "emitc.mul"(%arg0, %arg1) : (i32, i32) -> i32
    %1 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    "emitc.assign"(%1, %0) : (!emitc.lvalue<i32>, i32) -> ()
    %2 = "emitc.address_of"(%1) : (!emitc.lvalue<i32>) -> !emitc.ptr<i32>
    "emitc.call"(%2) <{callee = @zero}> : (!emitc.ptr<i32>) -> ()
    %3 = "emitc.load"(%1) : (!emitc.lvalue<i32>) -> i32
    %4 = "emitc.constant"() <{value = -1 : i32}> : () -> i32
    "emitc.assign"(%1, %4) : (!emitc.lvalue<i32>, i32) -> ()
    "emitc.return"(%3) : (i32) -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = (!emitc.ptr<i32>) -> (), specifiers = ["extern"], sym_name = "zero"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::Parse<'a> for AddressOfOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.err("`AddressOfOp`: its custom form is not read yet (phase 4 2c)")
    }
}
