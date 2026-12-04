#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.critical`: critical construct
///
/// The critical construct imposes a restriction on the associated structured
/// block (region) to be executed by only a single thread at a time.
///
/// The optional `name` argument of critical constructs is used to identify
/// them. Unnamed critical constructs behave as though an identical name was
/// specified.
#[mlir::op(
    "omp.critical",
    format = "(`(` $name^ `)`)? $region attr-dict",
    ods("name" = C::FlatSymbolRef)
)]
pub struct CriticalOp<'a> {
    pub name: Option<Attribute<'a>>,
    pub region: RegionId,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept critical_accept_0 {
            input: r#"omp.critical.declare @mutex hint(contended, speculative)

func.func @critical_declare() {
  omp.critical(@mutex) {
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  omp.critical.declare @mutex hint(contended, speculative)
  func.func @critical_declare() {
    omp.critical(@mutex) {
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.critical.declare"() <{hint = 10 : i64, sym_name = "mutex"}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "critical_declare"}> ({
    "omp.critical"() <{name = @mutex}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept critical_accept_1 {
            input: r#"func.func private @foo(index, index)

func.func @critical_block_arg() {
  omp.critical {
  ^bb0(%arg1: index, %arg2: index):
    func.call @foo(%arg1, %arg2) : (index, index) -> ()
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func private @foo(index, index)
  func.func @critical_block_arg() {
    omp.critical {
    ^bb0(%arg0: index, %arg1: index):
      func.call @foo(%arg0, %arg1) : (index, index) -> ()
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "foo", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "critical_block_arg"}> ({
    "omp.critical"() ({
    ^bb0(%arg0: index, %arg1: index):
      "func.call"(%arg0, %arg1) <{callee = @foo}> : (index, index) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
