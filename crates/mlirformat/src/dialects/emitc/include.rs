#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

// ---- from emitc_ops.rs ----

/// `emitc.include <"header.h">` (standard) or `emitc.include "header.h"`
#[mlir::op(
    "emitc.include",
    custom,
    ods(
        "include" = C::Str,
        "is_standard_include" = C::Unit
    )
)]
pub struct IncludeOp<'a> {
    pub include: Attribute<'a>,
    pub is_standard_include: bool,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for IncludeOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let Attribute::Str { lit, .. } = &self.include else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        if self.is_standard_include {
            write!(p, " <\"{lit}\">")?;
        } else {
            write!(p, " \"{lit}\"")?;
        }
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for IncludeOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for IncludeOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let is_standard_include = p.eat("<");
        p.ws();
        if !p.at(b'"') {
            return p.err("expected string attribute");
        }
        let include = Attribute::Str { lit: p.string()?.into(), ty: None };
        if is_standard_include && !p.eat(">") {
            return p.err("expected trailing '>' for standard include");
        }
        let (__include, __is_standard_include, __attrs, __loc,) = (include, is_standard_include, alloc::vec::Vec::new(), p.opt_loc()?,);
        let op = IncludeOp { include: __include, is_standard_include: __is_standard_include, ..Default::default() };
        let state = IncludeOp::state(p, IncludeOpParts { __lifetime: core::marker::PhantomData }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept include_accept_0 {
            input: r#"func.func @no_extra_semicolon(%arg0: i1) {
  emitc.if %arg0 {
    emitc.include "myheader.h"
    emitc.if %arg0 {
    }
    emitc.verbatim "return;"
  }
  return
}
"#,
            custom: r#"module {
  func.func @no_extra_semicolon(%arg0: i1) {
    emitc.if %arg0 {
      include "myheader.h"
      if %arg0 {
      }
      verbatim "return;"
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "no_extra_semicolon"}> ({
  ^bb0(%arg0: i1):
    "emitc.if"(%arg0) ({
      "emitc.include"() <{include = "myheader.h"}> : () -> ()
      "emitc.if"(%arg0) ({
        "emitc.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      "emitc.verbatim"() <{value = "return;"}> : () -> ()
      "emitc.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept include_cover_0 {
            input: r#"emitc.include <"test.h">
"#,
            custom: r#"module {
  emitc.include <"test.h">
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.include"() <{include = "test.h", is_standard_include}> : () -> ()
}) : () -> ()

"#,
        }
    }
}
