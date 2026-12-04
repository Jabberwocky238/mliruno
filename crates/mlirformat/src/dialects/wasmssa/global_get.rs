#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.global_get`: Returns the value of the global passed as argument.
///
/// Retrieves the value of the global passed as argument and stores it in a
/// variable
///
/// Example:
///
/// ```mlir
/// // Gets the value of `@global_0` and stores its value in %a
/// %a = wasmssa.global_get @global_0 : i32
/// ```
#[mlir::op(
    "wasmssa.global_get",
    format = "$global attr-dict `:` type($global_val)",
    results(global_val),
    traits(ConstantExprOpTrait),
    ods("global" = C::FlatSymbolRef),
    types("global_val" = Tp::Or(&[
        Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        Tp::Float(FloatKind::F32),
        Tp::Float(FloatKind::F64),
        Tp::Int(
            Some(128),
            Some(Sign::Signless)
        ),
        Tp::Dialect("wasmssa.funcref"),
        Tp::Dialect("wasmssa.externref")
    ]))
)]
pub struct GlobalGetOp<'a> {
    pub global: Attribute<'a>,
    pub global_val: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept global_get_accept_0 {
            input: r#"module {
  wasmssa.import_global "from_js" from "env" as @global_0 : i32

  wasmssa.global @global_1 i32 : {
    %0 = wasmssa.const 10 : i32
    wasmssa.return %0 : i32
  }
  wasmssa.global @global_2 i32 mutable : {
    %0 = wasmssa.const 17 : i32
    wasmssa.return %0 : i32
  }
  wasmssa.global @global_3 i32 mutable : {
    %0 = wasmssa.const 10 : i32
    wasmssa.return %0 : i32
  }
  wasmssa.global @global_4 i32 : {
    %0 = wasmssa.global_get @global_0 : i32
    wasmssa.return %0 : i32
  }
}
"#,
            custom: r#"module {
  wasmssa.import_global "from_js" from "env" as @global_0 : i32
  wasmssa.global @global_1 i32 : {
    %0 = wasmssa.const 10 : i32
    wasmssa.return %0 : i32
  }
  wasmssa.global @global_2 i32 mutable : {
    %0 = wasmssa.const 17 : i32
    wasmssa.return %0 : i32
  }
  wasmssa.global @global_3 i32 mutable : {
    %0 = wasmssa.const 10 : i32
    wasmssa.return %0 : i32
  }
  wasmssa.global @global_4 i32 : {
    %0 = wasmssa.global_get @global_0 : i32
    wasmssa.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.import_global"() <{importName = "from_js", moduleName = "env", sym_name = "global_0", type = i32}> : () -> ()
  "wasmssa.global"() <{sym_name = "global_1", type = i32}> ({
    %3 = "wasmssa.const"() <{value = 10 : i32}> : () -> i32
    "wasmssa.return"(%3) : (i32) -> ()
  }) : () -> ()
  "wasmssa.global"() <{isMutable, sym_name = "global_2", type = i32}> ({
    %2 = "wasmssa.const"() <{value = 17 : i32}> : () -> i32
    "wasmssa.return"(%2) : (i32) -> ()
  }) : () -> ()
  "wasmssa.global"() <{isMutable, sym_name = "global_3", type = i32}> ({
    %1 = "wasmssa.const"() <{value = 10 : i32}> : () -> i32
    "wasmssa.return"(%1) : (i32) -> ()
  }) : () -> ()
  "wasmssa.global"() <{sym_name = "global_4", type = i32}> ({
    %0 = "wasmssa.global_get"() <{global = @global_0}> : () -> i32
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_get_accept_1 {
            input: r#"wasmssa.global @global_i32 i32 mutable : {
  %0 = wasmssa.const 66560 : i32
  wasmssa.return %0 : i32
}

wasmssa.global @global_i64 i64 mutable : {
  %0 = wasmssa.const 37017 : i64
  wasmssa.return %0 : i64
}

wasmssa.global @global_f32 f32 mutable : {
  %0 = wasmssa.const 0.125 : f32
  wasmssa.return %0 : f32
}

wasmssa.global @global_f64 f64 mutable : {
  %0 = wasmssa.const 3.14 : f64
  wasmssa.return %0 : f64
}

wasmssa.global @global_user0 i32 mutable : {
  %0 = wasmssa.global_get @global_top_define : i32
  wasmssa.return %0 : i32
}

wasmssa.import_global "extern_global_var" from "module" as @global_top_define nested : i32
"#,
            custom: r#"module {
  wasmssa.global @global_i32 i32 mutable : {
    %0 = wasmssa.const 66560 : i32
    wasmssa.return %0 : i32
  }
  wasmssa.global @global_i64 i64 mutable : {
    %0 = wasmssa.const 37017 : i64
    wasmssa.return %0 : i64
  }
  wasmssa.global @global_f32 f32 mutable : {
    %0 = wasmssa.const 1.250000e-01 : f32
    wasmssa.return %0 : f32
  }
  wasmssa.global @global_f64 f64 mutable : {
    %0 = wasmssa.const 3.140000e+00 : f64
    wasmssa.return %0 : f64
  }
  wasmssa.global @global_user0 i32 mutable : {
    %0 = wasmssa.global_get @global_top_define : i32
    wasmssa.return %0 : i32
  }
  wasmssa.import_global "extern_global_var" from "module" as @global_top_define : i32
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.global"() <{isMutable, sym_name = "global_i32", type = i32}> ({
    %4 = "wasmssa.const"() <{value = 66560 : i32}> : () -> i32
    "wasmssa.return"(%4) : (i32) -> ()
  }) : () -> ()
  "wasmssa.global"() <{isMutable, sym_name = "global_i64", type = i64}> ({
    %3 = "wasmssa.const"() <{value = 37017 : i64}> : () -> i64
    "wasmssa.return"(%3) : (i64) -> ()
  }) : () -> ()
  "wasmssa.global"() <{isMutable, sym_name = "global_f32", type = f32}> ({
    %2 = "wasmssa.const"() <{value = 1.250000e-01 : f32}> : () -> f32
    "wasmssa.return"(%2) : (f32) -> ()
  }) : () -> ()
  "wasmssa.global"() <{isMutable, sym_name = "global_f64", type = f64}> ({
    %1 = "wasmssa.const"() <{value = 3.140000e+00 : f64}> : () -> f64
    "wasmssa.return"(%1) : (f64) -> ()
  }) : () -> ()
  "wasmssa.global"() <{isMutable, sym_name = "global_user0", type = i32}> ({
    %0 = "wasmssa.global_get"() <{global = @global_top_define}> : () -> i32
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
  "wasmssa.import_global"() <{importName = "extern_global_var", moduleName = "module", sym_name = "global_top_define", type = i32}> : () -> ()
}) : () -> ()

"#,
        }
    }
}
