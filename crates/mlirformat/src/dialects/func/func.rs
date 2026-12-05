use super::*;
use crate::Registry;
use mlircontext::OperationState;
use crate::Attribute;
use alloc::format;

#[mlir::op(
    "func.func",
    default_dialect = "func",
    custom,
    traits(
        AffineScope,
        AutomaticAllocationScope,
        IsIsolatedFromAbove
    ),
    ods(
        "sym_name" = C::Str,
        "function_type" = C::Type(Some(TypeOf::Function)),
        "sym_visibility" = C::Str,
        "no_inline" = C::Unit
    ),
    types("function_type" = Tp::Function),
    verifier
)]
pub struct FuncOp<'a> {
    pub sym_name: String,
    #[attr]
    pub function_type: Type<'a>,
    pub sym_visibility: Option<String>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    #[attr]
    pub no_inline: bool,
    pub body: RegionId,
}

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
        if self.no_inline {
            let mut attrs = p.attributes(op);
            attrs.push(NamedAttr { name: Str::Borrowed("no_inline"), value: None });
            attrs.sort_by(|a, b| a.name.cmp(&b.name));
            p.attr_dict("attributes ", &attrs, &[])?;
        } else {
            p.attr_dict("attributes ", &p.attributes(op), &[])?;
        }
        if !p.region_empty(parts.body) {
            p.write_char(' ')?;
            p.region_in(Some("func"), parts.body, false)?;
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
        let mut attrs = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
        if let Some(a) = attrs.iter().find(|a| ["sym_name", "sym_visibility", "function_type"].contains(&&*a.name)) {
            return p.err(format!("'{}' is an inferred attribute and should not be specified in the explicit attribute dictionary", a.name));
        }
        let no_inline = attrs.iter().position(|a| a.name == "no_inline" && a.value.is_none()).map(|i| attrs.remove(i)).is_some();
        if entries.iter().any(|(a, ..)| a.is_some()) && entries.iter().any(|(a, ..)| a.is_none()) {
            return p.err("func.func: arguments are either all named or all unnamed");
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
        let body = if p.at(b'{') { p.region_with_entry_in(Some("func"), args)? } else { p.empty_region() };
        let (results, res_dicts): (Vec<_>, Vec<_>) = results.into_iter().unzip();
        let (__sym_name, __function_type, __sym_visibility, __arg_attrs, __res_attrs, __no_inline, __body, __attrs, __loc,) = (sym_name, Type::Function(alloc::boxed::Box::new(FunctionType { inputs, results })), sym_visibility, Attribute::dicts(arg_dicts), Attribute::dicts(res_dicts), no_inline, body, attrs, p.opt_loc()?,);
        let op = FuncOp { sym_name: __sym_name, sym_visibility: __sym_visibility, arg_attrs: __arg_attrs, res_attrs: __res_attrs, no_inline: __no_inline, function_type: __function_type, ..Default::default() };
        let state = FuncOp::state(FuncOpParts { body: __body, __lifetime: core::marker::PhantomData }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for FuncOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let declaration = v.ssa().regions(op).first().is_none_or(|r| v.ssa().blocks(*r).is_empty());
            let public = match crate::Op::prop(self, "sym_visibility").as_ref() {
                None => true,
                Some(Attribute::Str { lit, .. }) => lit.trim_matches('"') == "public",
                Some(_) => false,
            };
            if declaration && public {
                return Err("symbol declaration cannot have public visibility".into());
            }
            let crate::Type::Function(ft) = &self.function_type else { return Ok(()) };
            for (prop, what, n) in [("arg_attrs", "argument", ft.inputs.len()), ("res_attrs", "result", ft.results.len())] {
                // (a property, or written in the attribute dictionary)
                let own = crate::Op::prop(self, prop);
                let value = own.as_ref().or_else(|| v.ssa().attrs(op).iter().find(|a| a.name == prop).and_then(|a| a.value.as_ref()));
                if let Some(Attribute::Array(xs)) = value
                    && xs.len() != n
                {
                    let whose = if what == "argument" { "arguments" } else { "results" };
                    return Err(format!("expects {what} attribute array to have the same number of elements as the number of function {whose}, got {}, but expected {n}", xs.len()));
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept func_accept_0 {
            input: r#"func.func private @foo()
"#,
            custom: r#"module {
  func.func private @foo()
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "foo", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_accept_1 {
            input: r#"func.func @main() {return}
"#,
            custom: r#"module {
  func.func @main() {
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_accept_2 {
            input: r#"func.func @foo() {
  return
}
"#,
            custom: r#"module {
  func.func @foo() {
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "foo"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify func_reject_verify_3 {
            input: r#"func.func @invalid_public_declaration()
"#,
            error: r#"'func.func' op symbol declaration cannot have public visibility"#,
        }
        reject_verify func_reject_verify_4 {
            input: r#"func.func private @invalid_arg_attrs() attributes { arg_attrs = [{}] }
"#,
            error: r#"'func.func' op expects argument attribute array to have the same number of elements as the number of function arguments, got 1, but expected 0"#,
        }
        accept func_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "foo", sym_visibility = "private", no_inline = unit}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func private @foo() attributes {no_inline}
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), no_inline, sym_name = "foo", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "foo", sym_visibility = "private", arg_attrs = []}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func private @foo()
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{arg_attrs = [], function_type = () -> (), sym_name = "foo", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "foo", sym_visibility = "private", res_attrs = []}> ({
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func private @foo()
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), res_attrs = [], sym_name = "foo", sym_visibility = "private"}> ({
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
