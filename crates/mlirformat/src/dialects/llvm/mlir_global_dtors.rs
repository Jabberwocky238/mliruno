#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.global_dtors`: LLVM dialect global_dtors.
///
/// Specifies a list of destructor functions and priorities. The functions
/// referenced by this array will be called in descending order of priority
/// (i.e. highest first) when the module is unloaded. The order of functions
/// with the same priority is not defined. This operation is translated to
/// LLVM's global_dtors global variable. The destruction functions are run at
/// load time. However, if the associated data is not `#llvm.zero`, functions
/// only run if the data is not discarded.
///
/// Examples:
///
/// ```mlir
/// llvm.func @dtor() {
///   llvm.return
/// }
/// llvm.mlir.global_dtors dtors = [@dtor], priorities = [0],
///                                data = [#llvm.zero]
/// ```
#[mlir::op(
    "llvm.mlir.global_dtors",
    format = "`dtors` `=` $dtors `,` `priorities` `=` $priorities `,` `data` `=` $data attr-dict"
)]
pub struct GlobalDtorsOp<'a> {
    pub dtors: Attribute<'a>,
    pub priorities: Attribute<'a>,
    pub data: Attribute<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mlir_global_dtors_accept_0 {
            input: r#"llvm.mlir.global_dtors dtors = [@foo], priorities = [0 : i32], data = [#llvm.zero]

llvm.func @foo() {
  llvm.return
}
"#,
            custom: r#"module {
  llvm.mlir.global_dtors dtors = [@foo], priorities = [0 : i32], data = [#llvm.zero]
  llvm.func @foo() {
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global_dtors"() <{data = [#llvm.zero], dtors = [@foo], priorities = [0 : i32]}> : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_global_dtors_accept_1 {
            input: r#"llvm.func @dtor() {
  llvm.return
}

llvm.mlir.global_dtors dtors = [@dtor], priorities = [0 : i32], data = [#llvm.zero]
"#,
            custom: r#"module {
  llvm.func @dtor() {
    llvm.return
  }
  llvm.mlir.global_dtors dtors = [@dtor], priorities = [0 : i32], data = [#llvm.zero]
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "dtor", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.mlir.global_dtors"() <{data = [#llvm.zero], dtors = [@dtor], priorities = [0 : i32]}> : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_global_dtors_accept_2 {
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
