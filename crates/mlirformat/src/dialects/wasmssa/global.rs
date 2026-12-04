#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `wasmssa.global exported @g i32 mutable : { .. }` (WasmSSAOps.cpp): the region with its
/// terminator, left out when empty; no attribute dictionary (an op with more is generic)
#[mlir::op(
    "wasmssa.global",
    custom,
    traits(
        AffineScope,
        AutomaticAllocationScope,
        ConstantExpressionInitializerOpTrait,
        IsIsolatedFromAbove
    ),
    ods(
        "sym_name" = C::Str,
        "isMutable" = C::Unit,
        "exported" = C::Unit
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
pub struct GlobalOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    #[attr(name = "isMutable")]
    pub is_mutable: bool,
    pub exported: bool,
    pub initializer: crate::RegionId,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl crate::op::Print for GlobalOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        use crate::op::Op;
        use core::fmt::Write;
        let (Some(sym), Attribute::Type(t), true) = (str_of(&self.sym_name), &self.type_, self.attrs.is_empty()) else {
            return self.print_generic(p);
        };
        p.op_name(Self::spec().name)?;
        if self.exported {
            p.write_str(" exported")?;
        }
        write!(p, " @{sym} {t}")?;
        if self.is_mutable {
            p.write_str(" mutable")?;
        }
        p.write_str(" :")?;
        if !p.region_empty(self.initializer) {
            p.write_char(' ')?;
            p.region(self.initializer, false)?;
        }
        Ok(())
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for GlobalOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for GlobalOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        use crate::op::Op;
        let exported = p.eat_kw("exported");
        let sym_name = Attribute::Str { lit: p.sym_name()?.into(), ty: None };
        let type_ = Attribute::Type(p.ty()?);
        let is_mutable = p.eat_kw("mutable");
        p.expect(":")?;
        p.ws();
        let initializer = if p.at(b'{') { p.region()? } else { p.empty_region() };
        let (__sym_name, __type_, __is_mutable, __exported, __initializer, __attrs, __loc,) = (sym_name, type_, is_mutable, exported, initializer, Vec::new(), p.opt_loc()?,);
        let op = GlobalOp { sym_name: __sym_name, type_: __type_, is_mutable: __is_mutable, exported: __exported, ..Default::default() };
        let state = GlobalOp::state(p, GlobalOpParts { initializer: __initializer, __lifetime: core::marker::PhantomData }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept global_accept_0 {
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
        accept global_accept_1 {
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
        accept global_cover_0 {
            input: r#""builtin.module"() ({
  "wasmssa.import_global"() <{importName = "from_js", moduleName = "env", sym_name = "global_0", type = i32}> : () -> ()
  "wasmssa.global"() <{sym_name = "global_1", type = i32, exported = unit}> ({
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
            custom: r#"module {
  wasmssa.import_global "from_js" from "env" as @global_0 : i32
  wasmssa.global exported @global_1 i32 : {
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
  "wasmssa.global"() <{exported, sym_name = "global_1", type = i32}> ({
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
    }
}
