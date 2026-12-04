#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.global_ctors`: LLVM dialect global_ctors.
///
/// Specifies a list of constructor functions, priorities, and associated data.
/// The functions referenced by this array will be called in ascending order
/// of priority (i.e. lowest first) when the module is loaded. The order of
/// functions with the same priority is not defined. This operation is
/// translated to LLVM's global_ctors global variable. The initializer
/// functions are run at load time. However, if the associated data is not
/// `#llvm.zero`, functions only run if the data is not discarded.
///
/// Examples:
///
/// ```mlir
/// llvm.func @ctor() {
///   ...
///   llvm.return
/// }
/// llvm.mlir.global_ctors ctors = [@ctor], priorities = [0],
///                                data = [#llvm.zero]
/// ```
#[mlir::op(
    "llvm.mlir.global_ctors",
    format = "`ctors` `=` $ctors `,` `priorities` `=` $priorities `,` `data` `=` $data attr-dict"
)]
pub struct GlobalCtorsOp<'a> {
    pub ctors: Attribute<'a>,
    pub priorities: Attribute<'a>,
    pub data: Attribute<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mlir_global_ctors_accept_0 {
            input: r#"llvm.mlir.global_ctors ctors = [@foo], priorities = [0 : i32], data = [#llvm.zero]

llvm.func @foo() {
  llvm.return
}
"#,
            custom: r#"module {
  llvm.mlir.global_ctors ctors = [@foo], priorities = [0 : i32], data = [#llvm.zero]
  llvm.func @foo() {
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global_ctors"() <{ctors = [@foo], data = [#llvm.zero], priorities = [0 : i32]}> : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_global_ctors_accept_1 {
            input: r#"llvm.func @ctor() {
  llvm.return
}

llvm.mlir.global_ctors ctors = [@ctor], priorities = [0 : i32], data = [#llvm.zero]
"#,
            custom: r#"module {
  llvm.func @ctor() {
    llvm.return
  }
  llvm.mlir.global_ctors ctors = [@ctor], priorities = [0 : i32], data = [#llvm.zero]
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "ctor", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.mlir.global_ctors"() <{ctors = [@ctor], data = [#llvm.zero], priorities = [0 : i32]}> : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_global_ctors_accept_2 {
            input: r#"llvm.mlir.global_ctors ctors = [], priorities = [], data = []

llvm.mlir.global_dtors dtors = [], priorities = [], data = []
"#,
            custom: r#"module {
  llvm.mlir.global_ctors ctors = [], priorities = [], data = []
  llvm.mlir.global_dtors dtors = [], priorities = [], data = []
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global_ctors"() <{ctors = [], data = [], priorities = []}> : () -> ()
  "llvm.mlir.global_dtors"() <{data = [], dtors = [], priorities = []}> : () -> ()
}) : () -> ()

"#,
        }
    }
}
