#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `wasmssa.import_global "name" from "module" as @g mutable : i32` (WasmSSAOps.cpp): no
/// attribute dictionary (an op with more is generic)
#[mlir::op(
    "wasmssa.import_global",
    custom,
    ods(
        "sym_name" = C::Str,
        "moduleName" = C::Str,
        "importName" = C::Str,
        "isMutable" = C::Unit
    ),
    types("type" = Tp::Or(&[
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
pub struct GlobalImportOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "moduleName")]
    pub module_name: Attribute<'a>,
    #[attr(name = "importName")]
    pub import_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    #[attr(name = "isMutable")]
    pub is_mutable: bool,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl crate::op::Print for GlobalImportOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        use crate::op::Op;
        use core::fmt::Write;
        let (Some(name), Some(module), Some(sym), Attribute::Type(t), true) = (str_of(&self.import_name), str_of(&self.module_name), str_of(&self.sym_name), &self.type_, self.attrs.is_empty()) else {
            return self.print_generic(p);
        };
        p.op_name(Self::spec().name)?;
        write!(p, " \"{name}\" from \"{module}\" as @{sym}")?;
        if self.is_mutable {
            p.write_str(" mutable")?;
        }
        write!(p, " : {t}")
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for GlobalImportOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for GlobalImportOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        use crate::op::Op;
        let import_name = Attribute::Str { lit: p.string()?.into(), ty: None };
        p.expect_lit("from")?;
        let module_name = Attribute::Str { lit: p.string()?.into(), ty: None };
        p.expect_lit("as")?;
        let sym_name = Attribute::Str { lit: p.sym_name()?.into(), ty: None };
        // a keyword or string other than `mutable` (a visibility, `nested`) MLIR reads and drops
        p.ws();
        let is_mutable = match p.peek() {
            Some(b'"') => p.string().map(|s| s == "mutable")?,
            Some(c) if c.is_ascii_alphabetic() || c == b'_' => p.ident()? == "mutable",
            _ => false,
        };
        p.expect(":")?;
        let type_ = Attribute::Type(p.ty()?);
        let (__sym_name, __module_name, __import_name, __type_, __is_mutable, __attrs, __loc,) = (sym_name, module_name, import_name, type_, is_mutable, Vec::new(), p.opt_loc()?,);
        let op = GlobalImportOp { sym_name: __sym_name, module_name: __module_name, import_name: __import_name, type_: __type_, is_mutable: __is_mutable, ..Default::default() };
        let state = GlobalImportOp::state(p, GlobalImportOpParts { __lifetime: core::marker::PhantomData }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept import_global_accept_0 {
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
        accept import_global_accept_1 {
            input: r#"module {
  wasmssa.import_func "foo" from "my_module" as @func_0 {sym_visibility = "nested", type = (i32) -> ()}
  wasmssa.import_func "bar" from "my_module" as @func_1 {sym_visibility = "nested", type = (i32) -> ()}
  wasmssa.import_table "table" from "my_module" as @table_0 {sym_visibility = "nested", type = !wasmssa<tabletype !wasmssa.funcref [2:]>}
  wasmssa.import_mem "mem" from "my_module" as @mem_0 {limits = !wasmssa<limit[2:]>, sym_visibility = "nested"}
  wasmssa.import_global "glob" from "my_module" as @global_0 : i32
  wasmssa.import_global "glob_mut" from "my_other_module" as @global_1 mutable : i32
}
"#,
            custom: r#"module {
  wasmssa.import_func "foo" from "my_module" as @func_0 {sym_visibility = "nested", type = (i32) -> ()}
  wasmssa.import_func "bar" from "my_module" as @func_1 {sym_visibility = "nested", type = (i32) -> ()}
  wasmssa.import_table "table" from "my_module" as @table_0 {sym_visibility = "nested", type = !wasmssa<tabletype !wasmssa.funcref [2:]>}
  wasmssa.import_mem "mem" from "my_module" as @mem_0 {limits = !wasmssa<limit[2:]>, sym_visibility = "nested"}
  wasmssa.import_global "glob" from "my_module" as @global_0 : i32
  wasmssa.import_global "glob_mut" from "my_other_module" as @global_1 mutable : i32
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.import_func"() <{importName = "foo", moduleName = "my_module", sym_name = "func_0", type = (i32) -> ()}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.import_func"() <{importName = "bar", moduleName = "my_module", sym_name = "func_1", type = (i32) -> ()}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.import_table"() <{importName = "table", moduleName = "my_module", sym_name = "table_0", type = !wasmssa<tabletype !wasmssa.funcref [2:]>}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.import_mem"() <{importName = "mem", limits = !wasmssa<limit[2:]>, moduleName = "my_module", sym_name = "mem_0"}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.import_global"() <{importName = "glob", moduleName = "my_module", sym_name = "global_0", type = i32}> : () -> ()
  "wasmssa.import_global"() <{importName = "glob_mut", isMutable, moduleName = "my_other_module", sym_name = "global_1", type = i32}> : () -> ()
}) : () -> ()

"#,
        }
        accept import_global_accept_2 {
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
