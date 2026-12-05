#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use crate::FunctionType;
use alloc::format;
use alloc::string::String;
use alloc::vec;

/// `shape.func`: Shape function
///
/// An operation with a name containing a single `SSACFG` region which
/// represents a shape transfer function or helper function for shape transfer
/// function.
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "shape.func",
    default_dialect = "shape",
    custom,
    traits(
        AffineScope,
        AutomaticAllocationScope,
        IsIsolatedFromAbove
    ),
    ods(
        "sym_name" = C::Str,
        "function_type" = C::Type(Some(TypeOf::Function)),
        "sym_visibility" = C::Str
    ),
    types("function_type" = Tp::Function)
)]
pub struct FuncOp<'a> {
    pub sym_name: String,
    #[attr]
    pub function_type: Type<'a>,
    pub sym_visibility: Option<String>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub body: RegionId,
}

/// As `func.func` (`function_interface_impl::printFunctionOp`)
impl<'a> crate::Print<'a> for FuncOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = FuncOp::parts(p.ssa(), op);
        let Type::Function(ty) = &self.function_type else { return Err(fmt::Error) };
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        if let Some(v) = &self.sym_visibility {
            write!(p, " {v}")?;
        }
        p.write_char(' ')?;
        p.sym_name(&self.sym_name)?;
        let args = p.entry_args(parts.body).unwrap_or_default();
        p.func_signature(ty, &args, self.arg_attrs.as_ref(), self.res_attrs.as_ref())?;
        p.attr_dict("attributes ", &p.attributes(op), &[])?;
        if !p.region_empty(parts.body) {
            p.write_char(' ')?;
            p.region_in(Some("shape"), parts.body, false)?;
        }
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for FuncOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let sym_visibility = ["private", "public", "nested"].into_iter().find(|v| p.eat_kw(v)).map(String::from);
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
            Vec::new()
        } else if p.eat("(") {
            p.list(")", |p| Ok((p.ty()?, p.opt_dict()?)))?
        } else {
            vec![(p.ty()?, Vec::new())]
        };
        let attrs = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
        if let Some(a) = attrs.iter().find(|a| ["sym_name", "sym_visibility", "function_type"].contains(&&*a.name)) {
            return p.err(format!("'{}' is an inferred attribute and should not be specified in the explicit attribute dictionary", a.name));
        }
        if entries.iter().any(|(a, ..)| a.is_some()) && entries.iter().any(|(a, ..)| a.is_none()) {
            return p.err("shape.func: arguments are either all named or all unnamed");
        }
        let mut args = Vec::new();
        let (mut inputs, mut arg_dicts) = (Vec::new(), Vec::new());
        for (arg, ty, d) in entries {
            if let Some((name, loc)) = arg {
                args.push((Str::from(name), ty.clone(), loc));
            }
            inputs.push(ty);
            arg_dicts.push(d);
        }
        let body = if p.at(b'{') { p.region_with_entry_in(Some("shape"), args)? } else { p.empty_region() };
        let (results, res_dicts): (Vec<_>, Vec<_>) = results.into_iter().unzip();
        let (__sym_name, __function_type, __sym_visibility, __arg_attrs, __res_attrs, __body, __attrs, __loc,) = (sym_name, Type::Function(alloc::boxed::Box::new(FunctionType { inputs, results })), sym_visibility, Attribute::dicts(arg_dicts), Attribute::dicts(res_dicts), body, attrs, p.opt_loc()?,);
        let op = FuncOp { sym_name: __sym_name, sym_visibility: __sym_visibility, arg_attrs: __arg_attrs, res_attrs: __res_attrs, function_type: __function_type, ..Default::default() };
        let state = FuncOp::state(FuncOpParts { body: __body, __lifetime: core::marker::PhantomData }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}


#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept func_hand {
            input: r#"shape.function_library @shape_lib {
  func @same_result_shape(%arg: !shape.value_shape) -> !shape.shape {
    %0 = shape_of %arg : !shape.value_shape -> !shape.shape
    return %0 : !shape.shape
  }
} mapping {
  test.same_operand_result_type = @same_result_shape
}
"#,
            custom: r#"module {
  shape.function_library @shape_lib {
    func @same_result_shape(%arg0: !shape.value_shape) -> !shape.shape {
      %0 = shape_of %arg0 : !shape.value_shape -> !shape.shape
      return %0 : !shape.shape
    }
  } mapping {test.same_operand_result_type = @same_result_shape}
}

"#,
            generic: r#""builtin.module"() ({
  "shape.function_library"() <{mapping = {test.same_operand_result_type = @same_result_shape}, sym_name = "shape_lib"}> ({
    "shape.func"() <{function_type = (!shape.value_shape) -> !shape.shape, sym_name = "same_result_shape"}> ({
    ^bb0(%arg0: !shape.value_shape):
      %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
      "shape.return"(%0) : (!shape.shape) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_0 {
            input: r#""builtin.module"() ({
  "shape.function_library"() <{mapping = {test.same_operand_result_type = @same_result_shape}, sym_name = "shape_lib"}> ({
    "shape.func"() <{function_type = (!shape.value_shape) -> !shape.shape, sym_name = "same_result_shape", sym_visibility = "private"}> ({
    ^bb0(%arg0: !shape.value_shape):
      %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
      "shape.return"(%0) : (!shape.shape) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  shape.function_library @shape_lib {
    func private @same_result_shape(%arg0: !shape.value_shape) -> !shape.shape {
      %0 = shape_of %arg0 : !shape.value_shape -> !shape.shape
      return %0 : !shape.shape
    }
  } mapping {test.same_operand_result_type = @same_result_shape}
}

"#,
            generic: r#""builtin.module"() ({
  "shape.function_library"() <{mapping = {test.same_operand_result_type = @same_result_shape}, sym_name = "shape_lib"}> ({
    "shape.func"() <{function_type = (!shape.value_shape) -> !shape.shape, sym_name = "same_result_shape", sym_visibility = "private"}> ({
    ^bb0(%arg0: !shape.value_shape):
      %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
      "shape.return"(%0) : (!shape.shape) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_variant_hand_cover_0 {
            input: r#"shape.function_library @lib {
  func @f(%a: !shape.value_shape {sh.x}) -> (!shape.shape {sh.y}) {
    %0 = shape_of %a : !shape.value_shape -> !shape.shape
    return %0 : !shape.shape
  }
} mapping {
  test.op = @f
}
"#,
            custom: r#"module {
  shape.function_library @lib {
    func @f(%arg0: !shape.value_shape {sh.x}) -> (!shape.shape {sh.y}) {
      %0 = shape_of %arg0 : !shape.value_shape -> !shape.shape
      return %0 : !shape.shape
    }
  } mapping {test.op = @f}
}

"#,
            generic: r#""builtin.module"() ({
  "shape.function_library"() <{mapping = {test.op = @f}, sym_name = "lib"}> ({
    "shape.func"() <{arg_attrs = [{sh.x}], function_type = (!shape.value_shape) -> !shape.shape, res_attrs = [{sh.y}], sym_name = "f"}> ({
    ^bb0(%arg0: !shape.value_shape):
      %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
      "shape.return"(%0) : (!shape.shape) -> ()
    }) : () -> ()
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
