#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Represents a Wasm function definition.
///
/// In Wasm function, locals and function arguments are interchangeable.
/// They are for instance both accessed using `local.get` instruction.
///
/// On the other hand, a function type is defined as a pair of tuples of Wasm value types.
/// To model this, the wasm.func operation has:
///
/// - A function type that represents the corresponding Wasm type (tuples of value types)
///
/// - Arguments of the entry block of type `!wasm<local T>`, with T the corresponding type
///  in the function type.
///
/// By default, `wasmssa.func` have nested visibility. Functions exported by the module
/// are marked with the exported attribute. This gives them public visibility.
///
///  Example:
///
/// ```mlir
///  // Internal function with no arguments that returns a float32
///  wasmssa.func @my_f32_func() -> f32
///
///  // Exported function with no arguments that returns a float32
///  wasmssa.func exported @my_f32_func() -> f32
///
///  // A function that takes a local ref argument
///  wasmssa.func @i64_wrap(%a: !wasmssa<local ref to i64>) -> i32
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "wasmssa.func",
    custom,
    traits(
        AffineScope,
        AutomaticAllocationScope,
        IsIsolatedFromAbove
    ),
    ods(
        "sym_name" = C::Str,
        "functionType" = C::Type(Some(TypeOf::Function)),
        "exported" = C::Unit
    ),
    types("functionType" = Tp::Function)
)]
pub struct FuncOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "functionType")]
    pub function_type: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub exported: bool,
    pub body: RegionId,
}

/// `wasmssa.func exported? @f(%a: !wasmssa<local ref to i32>) -> i32 attributes {..} { .. }`: the
/// function type's inputs the locals' types
impl<'a> crate::Parse<'a> for FuncOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let exported = p.eat_kw("exported");
        let sym_name = p.sym_name()?;
        p.expect("(")?;
        let entries = p.list(")", |p| {
            let start = p.here();
            let named = if p.at(b'%') {
                let name = p.sigil('%')?;
                p.expect(":")?;
                Some(name)
            } else {
                None
            };
            let ty = p.ty()?;
            let attrs = p.opt_dict()?;
            let loc = p.opt_loc()?;
            let loc = p.loc_or_file(loc, start);
            Ok((named.map(|name| (name, loc)), ty, attrs))
        })?;
        let results = if !p.eat("->") {
            alloc::vec::Vec::new()
        } else if p.eat("(") {
            p.list(")", |p| Ok((p.ty()?, p.opt_dict()?)))?
        } else {
            alloc::vec![(p.ty()?, alloc::vec::Vec::new())]
        };
        let mut dict = if p.eat_kw("attributes") { p.dict()? } else { alloc::vec::Vec::new() };
        let (mut args, mut inputs, mut arg_dicts) = (alloc::vec::Vec::new(), alloc::vec::Vec::new(), alloc::vec::Vec::new());
        for (arg, ty, d) in entries {
            if let Some((name, loc)) = arg {
                args.push((crate::Str::from(name), ty.clone(), loc));
            }
            inputs.push(local_of(&ty).unwrap_or(ty));
            arg_dicts.push(d);
        }
        let body = if p.at(b'{') { p.region_with_entry(args)? } else { p.empty_region() };
        let (results, res_dicts): (alloc::vec::Vec<_>, alloc::vec::Vec<_>) = results.into_iter().unzip();
        dict.push(crate::op::named("sym_name", Attribute::str(&sym_name)));
        dict.push(crate::op::named("functionType", Attribute::Type(Type::Function(alloc::boxed::Box::new(crate::FunctionType { inputs, results })))));
        if let Some(a) = Attribute::dicts(arg_dicts) {
            dict.push(crate::op::named("arg_attrs", a));
        }
        if let Some(a) = Attribute::dicts(res_dicts) {
            dict.push(crate::op::named("res_attrs", a));
        }
        let mut op = FuncOp { exported, ..Default::default() };
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        Ok((op, FuncOp::state(FuncOpParts { body, __lifetime: core::marker::PhantomData }.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for FuncOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        use core::fmt::Write;
        let parts = FuncOp::parts(p.ssa(), op);
        let (Attribute::Type(Type::Function(ty)), Some(sym_name)) = (&self.function_type, crate::op::str_of(&self.sym_name)) else { return p.generic(op) };
        let args = p.entry_args(parts.body).unwrap_or_default().to_vec();
        if !args.is_empty() && args.len() != ty.inputs.len() {
            return p.generic(op);
        }
        // the signature writes the locals' types
        let shown = crate::FunctionType { inputs: ty.inputs.iter().map(local).collect(), results: ty.results.clone() };
        let attrs = crate::op::visible(p, op, &["sym_name", "functionType", "arg_attrs", "res_attrs", "exported"]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        if self.exported {
            p.write_str(" exported")?;
        }
        p.write_char(' ')?;
        p.sym_name(sym_name)?;
        p.func_signature(&shown, &args, self.arg_attrs.as_ref(), self.res_attrs.as_ref())?;
        p.attr_dict("attributes ", &attrs, &[])?;
        if !p.region_empty(parts.body) {
            p.write_char(' ')?;
            p.region(parts.body, false)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept func_accept_0 {
            input: r#"wasmssa.func @promote_f32_to_f64() -> f64 {
  %0 = wasmssa.const 3.14 : f32
  %1 = wasmssa.promote %0 : f32 to f64
  wasmssa.return %1 : f64
}
"#,
            custom: r#"module {
  wasmssa.func @promote_f32_to_f64() -> f64 {
    %0 = wasmssa.const 3.140000e+00 : f32
    %1 = wasmssa.promote %0 : f32 to f64
    wasmssa.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "promote_f32_to_f64"}> ({
    %0 = "wasmssa.const"() <{value = 3.140000e+00 : f32}> : () -> f32
    %1 = "wasmssa.promote"(%0) : (f32) -> f64
    "wasmssa.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_accept_1 {
            input: r#"module {
  wasmssa.func @func_0() -> f32 {
    %0 = wasmssa.const 2.240000e+00 : f64
    %1 = wasmssa.demote %0 : f64 to f32
    wasmssa.return %1 : f32
  }
}
"#,
            custom: r#"module {
  wasmssa.func @func_0() -> f32 {
    %0 = wasmssa.const 2.240000e+00 : f64
    %1 = wasmssa.demote %0 : f64 to f32
    wasmssa.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "func_0"}> ({
    %0 = "wasmssa.const"() <{value = 2.240000e+00 : f64}> : () -> f64
    %1 = "wasmssa.demote"(%0) : (f64) -> f32
    "wasmssa.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_accept_2 {
            input: r#"module {
  wasmssa.func @i64_wrap(%arg0: !wasmssa<local ref to i64>) -> i32 {
    %0 = wasmssa.local_get %arg0 :  ref to i64
    %1 = wasmssa.wrap %0 : i64 to i32
    wasmssa.return %1 : i32
  }
}
"#,
            custom: r#"module {
  wasmssa.func @i64_wrap(%arg0: !wasmssa<local ref to i64>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.wrap %0 : i64 to i32
    wasmssa.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (i64) -> i32, sym_name = "i64_wrap"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.wrap"(%0) : (i64) -> i32
    "wasmssa.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_0 {
            input: r#"wasmssa.func exported @clz_i32(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %v0 = wasmssa.local_get %arg0 : ref to i32
    %op = wasmssa.clz %v0 : i32
    wasmssa.return %op : i32
}
"#,
            custom: r#"module {
  wasmssa.func exported @clz_i32(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.clz %0 : i32
    wasmssa.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "clz_i32"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    %1 = "wasmssa.clz"(%0) : (i32) -> i32
    "wasmssa.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_1 {
            input: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "promote_f32_to_f64", arg_attrs = []}> ({
    %0 = "wasmssa.const"() <{value = 3.140000e+00 : f32}> : () -> f32
    %1 = "wasmssa.promote"(%0) : (f32) -> f64
    "wasmssa.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  wasmssa.func @promote_f32_to_f64() -> f64 {
    %0 = wasmssa.const 3.140000e+00 : f32
    %1 = wasmssa.promote %0 : f32 to f64
    wasmssa.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{arg_attrs = [], functionType = () -> f64, sym_name = "promote_f32_to_f64"}> ({
    %0 = "wasmssa.const"() <{value = 3.140000e+00 : f32}> : () -> f32
    %1 = "wasmssa.promote"(%0) : (f32) -> f64
    "wasmssa.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_variant_hand_cover_0 {
            input: r#"wasmssa.func @f() -> (i32 {wa.x}) {
  %c = wasmssa.const 1 : i32
  wasmssa.return %c : i32
}
"#,
            custom: r#"module {
  wasmssa.func @f() -> (i32 {wa.x}) {
    %0 = wasmssa.const 1 : i32
    wasmssa.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> i32, res_attrs = [{wa.x}], sym_name = "f"}> ({
    %0 = "wasmssa.const"() <{value = 1 : i32}> : () -> i32
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for FuncOp<'a> {
    /// A function without a body (FunctionOpInterface's `isDeclaration`, `isExternal`)
    fn is_declaration<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> bool {
        ssa.regions(op).first().is_none_or(|r| ssa.blocks(*r).is_empty())
    }
}

impl<'a> crate::ArgAndResultAttrsOpInterface<'a> for FuncOp<'a> {}

impl<'a> crate::CallableOpInterface<'a> for FuncOp<'a> {}

impl<'a> crate::FunctionOpInterface<'a> for FuncOp<'a> {}
