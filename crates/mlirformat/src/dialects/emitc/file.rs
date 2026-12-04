#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.file`: A file container operation
///
/// A `file` represents a single C/C++ file.
///
/// `mlir-translate` ignores the body of all `emitc.file` ops
/// unless the `-file-id=id` flag is used. With that flag, all `emitc.file` ops
/// with matching id are emitted.
///
/// Example:
///
/// ```mlir
/// emitc.file "main" {
///   emitc.func @func_one() {
///     emitc.return
///   }
/// }
/// ```
#[mlir::op(
    "emitc.file",
    default_dialect = "emitc",
    format = "$id attr-dict-with-keyword $bodyRegion",
    traits(
        HasOnlyGraphRegion,
        IsIsolatedFromAbove,
        NoRegionArguments,
        NoTerminator,
        SingleBlock,
        SymbolTable
    )
)]
pub struct FileOp<'a> {
    pub id: Attribute<'a>,
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept file_accept_0 {
            input: r#"emitc.file "file_one" {
  emitc.func @func_one(%arg: f32) {
    emitc.return
  }
}

emitc.file "file_two" {
  emitc.func @func_two(%arg: f32) {
    emitc.return
  }
}
"#,
            custom: r#"module {
  emitc.file "file_one" {
    func @func_one(%arg0: f32) {
      return
    }
  }
  emitc.file "file_two" {
    func @func_two(%arg0: f32) {
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.file"() <{id = "file_one"}> ({
    "emitc.func"() <{function_type = (f32) -> (), sym_name = "func_one"}> ({
    ^bb0(%arg1: f32):
      "emitc.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
  "emitc.file"() <{id = "file_two"}> ({
    "emitc.func"() <{function_type = (f32) -> (), sym_name = "func_two"}> ({
    ^bb0(%arg0: f32):
      "emitc.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
