#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.table`: WebAssembly table value
#[mlir::op(
    "wasmssa.table",
    format = "(`exported` $exported^)? $sym_name $type attr-dict",
    ods(
        "sym_name" = C::Str,
        "exported" = C::Unit
    ),
    types("type" = Tp::Dialect("wasmssa.tabletype"))
)]
pub struct TableOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub exported: bool,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept table_accept_0 {
            input: r#"wasmssa.table exported @tab0 !wasmssa<tabletype !wasmssa.externref [0:65536]>

wasmssa.table @tab1 !wasmssa<tabletype !wasmssa.funcref [348:]>
"#,
            custom: r#"module {
  wasmssa.table exported @tab0 !wasmssa<tabletype !wasmssa.externref [0: 65536]>
  wasmssa.table @tab1 !wasmssa<tabletype !wasmssa.funcref [348:]>
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.table"() <{exported, sym_name = "tab0", type = !wasmssa<tabletype !wasmssa.externref [0: 65536]>}> : () -> ()
  "wasmssa.table"() <{sym_name = "tab1", type = !wasmssa<tabletype !wasmssa.funcref [348:]>}> : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for TableOp<'a> {}
