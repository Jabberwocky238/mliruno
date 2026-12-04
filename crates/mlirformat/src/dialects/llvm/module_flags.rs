#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.module_flags`: Information about module properties
///
/// Represents the equivalent in MLIR for LLVM's `llvm.module.flags` metadata,
/// which requires a list of metadata triplets (combining kind, name, value),
/// either specified directly by a `ModuleFlagAttr` or defined by an attribute
/// implementing `ModuleFlagAttrInterface` (which is used to wrap the details
/// of metadata combining, provided other verifications, etc.)
///
/// Example:
/// ```mlir
/// llvm.module.flags [
///   #llvm.mlir.module_flag<error, "wchar_size", 4>,
///   #llvm.mlir.module_flag<max, "PIC Level", 2>
/// ]
/// ```
#[mlir::op(
    "llvm.module_flags",
    format = "$flags attr-dict"
)]
pub struct ModuleFlagsOp<'a> {
    pub flags: Attribute<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept module_flags_accept_0 {
            input: r#"llvm.module_flags [#llvm.mlir.module_flag<error, "riscv-isa", ["rv64i2p1", "m2p0"]>]
"#,
            custom: r#"module {
  llvm.module_flags [#llvm.mlir.module_flag<error, "riscv-isa", ["rv64i2p1", "m2p0"]>]
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.module_flags"() <{flags = [#llvm.mlir.module_flag<error, "riscv-isa", ["rv64i2p1", "m2p0"]>]}> : () -> ()
}) : () -> ()

"#,
        }
        accept module_flags_accept_1 {
            input: r#"module {
  llvm.module_flags [#llvm.mlir.module_flag<warning, "Debug Info Version", 3 : i32>]
}
"#,
            custom: r#"module {
  llvm.module_flags [#llvm.mlir.module_flag<warning, "Debug Info Version", 3 : i32>]
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.module_flags"() <{flags = [#llvm.mlir.module_flag<warning, "Debug Info Version", 3 : i32>]}> : () -> ()
}) : () -> ()

"#,
        }
        accept module_flags_accept_2 {
            input: r#"module {
  llvm.module_flags [
    #rocdl.buffer_oob_mode_flag<any>,
    #rocdl.tbuffer_oob_mode_flag<strict>
  ]
}
"#,
            custom: r#"module {
  llvm.module_flags [#rocdl.buffer_oob_mode_flag<any>, #rocdl.tbuffer_oob_mode_flag<strict>]
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.module_flags"() <{flags = [#rocdl.buffer_oob_mode_flag<any>, #rocdl.tbuffer_oob_mode_flag<strict>]}> : () -> ()
}) : () -> ()

"#,
        }
    }
}
