#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.memory`: WebAssembly memory definition
///
/// Define a memory to be used by the program.
/// Multiple memories can be defined in the same module.
///
/// By default, `wasmssa.memory` have nested visibility. Memory exported by
/// the module are marked with the exported attribute. This gives them public
/// visibility.
///
///  Example:
///
/// ```mlir
///  // Define the `mem_0` (internal)  memory with defined size bounds of [0:65536]
///  wasmssa.memory @mem_0 !wasmssa<limit[0:65536]>
///
///  // Define the `mem_1` exported  memory with minimal size of 512
///  wasmssa.memory exported @mem_1 !wasmssa<limit[512:]>
/// ```
#[mlir::op(
    "wasmssa.memory",
    format = "(`exported` $exported^)? $sym_name $limits attr-dict",
    ods(
        "sym_name" = C::Str,
        "exported" = C::Unit
    ),
    types("limits" = Tp::Dialect("wasmssa.limit"))
)]
pub struct MemOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub limits: Attribute<'a>,
    pub exported: bool,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept memory_accept_0 {
            input: r#"wasmssa.memory @mem1 !wasmssa<limit[512:]>

wasmssa.memory exported @mem2 !wasmssa<limit[0:65536]>
"#,
            custom: r#"module {
  wasmssa.memory @mem1 !wasmssa<limit[512:]>
  wasmssa.memory exported @mem2 !wasmssa<limit[0: 65536]>
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.memory"() <{limits = !wasmssa<limit[512:]>, sym_name = "mem1"}> : () -> ()
  "wasmssa.memory"() <{exported, limits = !wasmssa<limit[0: 65536]>, sym_name = "mem2"}> : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for MemOp<'a> {}
