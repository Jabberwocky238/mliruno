use alloc::string::String;
use alloc::vec;
use alloc::format;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use crate::Attribute;
use crate::FunctionType;
use crate::NamedAttr;
use crate::Op;
use crate::Parse;
use crate::Print;
use crate::Parser;
use crate::Printer;
use crate::R;
use crate::Reborrow;
use crate::RegionId;
use crate::Str;
use crate::Type;
use crate::ValueId;
use crate::mlir;

#[mlir::op("func.return", format = "attr-dict ($operands^ `:` type($operands))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [FuncOp], IsTerminator, MemRefsNormalizable, ReturnLike), effects())]
pub struct Return<'a> {
    #[slot(types)]
    pub operands: Vec<ValueId>,
    pub types: Vec<Type<'a>>,
}

#[mlir::op("func.call", format = "$callee `(` $operands `)` attr-dict `:` functional-type($operands, $results)", results(results), traits(MemRefsNormalizable))]
pub struct Call<'a> {
    pub callee: Attribute<'a>,
    #[slot(arg_types)]
    pub operands: Vec<ValueId>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub no_inline: bool,
    pub arg_types: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[mlir::op("func.func", custom, traits(AffineScope, AutomaticAllocationScope, IsIsolatedFromAbove))]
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

impl Print for FuncOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Type::Function(ty) = &self.function_type else { return Err(fmt::Error) };
        p.op_name(Self::spec().name)?;
        if let Some(v) = &self.sym_visibility {
            write!(p, " {v}")?;
        }
        p.write_char(' ')?;
        p.sym_name(&self.sym_name)?;
        let args = p.entry_args(self.body).unwrap_or_default();
        p.func_signature(ty, &args, self.arg_attrs.as_ref(), self.res_attrs.as_ref())?;
        if self.no_inline {
            let mut attrs = self.attrs.reborrow();
            attrs.push(NamedAttr { name: Str::Borrowed("no_inline"), value: None });
            attrs.sort_by(|a, b| a.name.cmp(&b.name));
            p.attr_dict("attributes ", &attrs, &[])?;
        } else {
            p.attr_dict("attributes ", &self.attrs, &[])?;
        }
        if !p.region_empty(self.body) {
            p.write_char(' ')?;
            p.region_in(Some("func"), self.body, false)?;
        }
        p.loc(&self.loc)
    }
}

impl Parse for FuncOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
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
        let body = if p.at(b'{') { p.region_in(Some("func"))? } else { p.empty_region() };
        let mut args = Vec::new();
        let (mut inputs, mut arg_dicts) = (Vec::new(), Vec::new());
        for (arg, ty, d) in entries {
            if let Some((name, loc)) = arg {
                args.push(p.new_arg(name, ty.clone(), loc));
            }
            inputs.push(ty);
            arg_dicts.push(d);
        }
        if !args.is_empty() || inputs.is_empty() {
            p.set_entry(body, args);
        }
        let (results, res_dicts): (Vec<_>, Vec<_>) = results.into_iter().unzip();
        let op = FuncOp {
            sym_name,
            function_type: Type::Function(alloc::boxed::Box::new(FunctionType { inputs, results })),
            sym_visibility,
            arg_attrs: Attribute::dicts(arg_dicts),
            res_attrs: Attribute::dicts(res_dicts),
            no_inline,
            body,
            attrs,
            loc: p.opt_loc()?,
        };
        Self::owned(op, p)
    }
}

#[mlir::op("func.constant", format = "$value attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct Constant<'a> {
    pub value: Attribute<'a>,
    pub result: Type<'a>,
}

#[mlir::op("func.call_indirect", custom, results(results))]
pub struct CallIndirect<'a> {
    #[slot(callee_ty)]
    pub callee: ValueId,
    #[slot(arg_types, name = "calleeOperands")]
    pub callee_operands: Vec<ValueId>,
    pub callee_ty: Type<'a>,
    pub arg_types: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

impl Print for CallIndirect<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.callee)?;
        p.write_char('(')?;
        p.values(&self.callee_operands, ", ")?;
        p.write_char(')')?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.callee_ty)?;
        p.loc(&self.loc)
    }
}

impl Parse for CallIndirect<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let callee = p.value()?;
        p.expect("(")?;
        let callee_operands = p.list(")", Parser::value)?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.fn_ty()?;
        let (arg_types, results) = (ty.inputs.clone(), ty.results.clone());
        let op = CallIndirect { callee, callee_operands, callee_ty: Type::Function(alloc::boxed::Box::new(ty)), arg_types, results, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

#[mlir::dialect(
    "func",
    ops = [FuncOp, Return, Call, Constant, CallIndirect],
    materializer
)]
pub struct FuncDialect;
