#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from emitc_ops.rs ----

/// `emitc.include <"header.h">` (standard) or `emitc.include "header.h"`
#[mlir::op("emitc.include", custom, ods("include" = C::Str, "is_standard_include" = C::Unit))]
pub struct IncludeOp<'a> {
    pub include: Attribute<'a>,
    pub is_standard_include: bool,
}

impl Print for IncludeOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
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

impl Parse for IncludeOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let is_standard_include = p.eat("<");
        p.ws();
        if !p.at(b'"') {
            return p.err("expected string attribute");
        }
        let include = Attribute::Str { lit: p.string()?.into(), ty: None };
        if is_standard_include && !p.eat(">") {
            return p.err("expected trailing '>' for standard include");
        }
        let op = IncludeOp { include, is_standard_include, attrs: alloc::vec::Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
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
