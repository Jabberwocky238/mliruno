#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.wait.asyncmark`: Wait until N or fewer async operation groups are unexecuted
///
/// This operation, along with `rocdl.asyncmark`, forms the compiler-provided
/// framework for explicitly tracking asynchronous operations.
///
/// At the point where a wait.asyncmark operation is executed, all async operations
/// that were parts of any async group (established by asyncmark in program order)
/// other than the `count` previously-added ones will have finished executing.
///
/// For more detail, including on how this mechanism composes with function calls,
/// see [the LLVM documentation on async tracking](/llvm/docs/AMDGPUAsyncOperations.rst).
///
/// Available on gfx9 and later.
///
/// Example:
/// ```mlir
/// // Wait until at most N async groups remain outstanding.
/// rocdl.wait.asyncmark 1
/// ```
///
/// Usage example:
/// ```mlir
/// rocdl.tensor.load.to.lds ...
/// rocdl.global.async.load.to.lds ...
///
/// rocdl.asyncmark
///
/// rocdl.tensor.load.to.lds ...
/// rocdl.global.async.load.to.lds ...
///
/// rocdl.asyncmark
///
/// rocdl.wait.asyncmark 1 // First group of loads completes after this
/// ```
#[mlir::op(
    "rocdl.wait.asyncmark",
    format = "$count attr-dict",
    ods("count" = C::Int {
        width: 16,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct WaitAsyncmarkOp<'a> {
    #[attr(int = "i16")]
    pub count: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wait_asyncmark_written {
            input: r#"func.func @f() {
  "rocdl.wait.asyncmark"() <{count = 0 : i16}> : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    rocdl.wait.asyncmark 0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "rocdl.wait.asyncmark"() <{count = 0 : i16}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
