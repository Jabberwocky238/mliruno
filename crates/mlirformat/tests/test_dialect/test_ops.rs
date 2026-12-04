//! The test ops of a custom form of C++ (TestOpDefs.cpp, TestOpsSyntax.cpp), written as an
//! outside crate writes its own: with mlirformat's public interface alone

use core::fmt::{self, Write};
use mlirformat::{mlir, BlockArg, BlockNode, Op, Operation, Parse, Parser, Print, Printer, Template, R};
use mlircontext::{Attribute, FunctionType, NamedAttr, RegionId, Sep, Str, Type, ValueId};

use super::test;

/// The ops read and printed as their `Operation`s (their custom forms reach past their structs:
/// the names their results are written with, ops they make in their regions)
pub fn templates() -> Vec<Template> {
    fn by_hand(generated: Template, parse: for<'a> fn(&mut Parser<'a, '_>) -> R<Operation<'a>>, print: fn(&Operation<'_>, &mut Printer<'_, '_>) -> Option<fmt::Result>) -> Template {
        Template { custom: true, parse, print, format: || None, ..generated }
    }
    vec![
        Template { result_names: names_attr, ..by_hand(test::StringAttrPrettyNameOp::template(), parse_pretty_name, print_pretty_name) },
        Template { result_names: names_attr, ..test::CustomResultsNameOp::template() },
        by_hand(test::WrappingRegionOp::template(), parse_wrapping, print_wrapping),
        by_hand(test::PrettyPrintedRegionOp::template(), parse_pretty_region, print_pretty_region),
        by_hand(test::PolyForOp::template(), parse_polyfor, print_polyfor),
        by_hand(test::TestWithBoundsRegionOp::template(), parse_bounds, print_bounds),
        by_hand(test::AffineScopeOp::template(), parse_scope, print_scope),
        by_hand(test::SingleNoTerminatorCustomAsmOp::template(), parse_no_terminator, print_no_terminator),
        by_hand(test::TestOpWithNiceProperties::template(), parse_nice, print_nice),
    ]
}

/// The properties (the inherent attributes of op `name` in `dict`, the defaults of those left
/// out) and the rest of `dict`
fn split<'a>(p: &Parser<'a, '_>, name: &str, dict: Vec<NamedAttr<'a>>) -> (Option<Attribute<'a>>, Vec<NamedAttr<'a>>) {
    let inherent: Vec<&str> = p.opt().spec(name).map(|s| s.inherent().collect()).unwrap_or_default();
    let (mut props, mut attrs) = (Vec::new(), Vec::new());
    for a in dict {
        if inherent.iter().any(|k| *k == &*a.name) { props.push(a) } else { attrs.push(a) }
    }
    if let Some(t) = p.opt().template(name) {
        for d in (t.defaults)() {
            if !props.iter().any(|a| a.name == d.name) {
                props.push(d);
            }
        }
    }
    props.sort_by(|a, b| a.name.cmp(&b.name));
    ((!props.is_empty()).then_some(Attribute::Dict(props)), attrs)
}

/// The properties and attributes of `op`, by name
fn all_attrs<'a>(op: &Operation<'a>) -> Vec<NamedAttr<'a>> {
    let props = match &op.properties {
        Some(Attribute::Dict(d)) => d.as_slice(),
        _ => &[],
    };
    let mut all: Vec<NamedAttr<'a>> = props.iter().chain(&op.attributes).cloned().collect();
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

/// The results named by the strings of the op's `names` (`getAsmResultNames`, TestOpDefs.cpp)
fn names_attr(op: &Operation<'_>) -> Vec<Option<String>> {
    match all_attrs(op).into_iter().find(|a| a.name == "names").and_then(|a| a.value) {
        Some(Attribute::Array(ns)) => ns
            .iter()
            .map(|n| match n {
                Attribute::Str { lit, .. } => Some(lit.to_string()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// `%x, %y = test.string_attr_pretty_name attributes {..}`: an `i32` for each name, `names` from
/// them unless the dict has it (TestOpDefs.cpp)
fn parse_pretty_name<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
    const NAME: &str = "test.string_attr_pretty_name";
    let count = p.result_count();
    let written: Vec<(Str<'a>, u32)> = p.result_names().to_vec();
    let mut dict = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
    if count > 0 && !dict.iter().any(|a| a.name == "names") {
        let names = written.iter().flat_map(|(n, k)| {
            let n = if n.starts_with(|c: char| c.is_ascii_digit()) { "" } else { &**n };
            core::iter::repeat_n(Attribute::str(n), *k as usize)
        });
        dict.push(NamedAttr { name: "names".into(), value: Some(Attribute::Array(names.collect())) });
    }
    let (properties, attributes) = split(p, NAME, dict);
    let loc = p.opt_loc()?;
    let ty = FunctionType { inputs: Vec::new(), results: vec![Type::int(32); count] };
    Ok(Operation { name: NAME.into(), properties, attributes, ty, loc, ..Operation::default() })
}

fn print_pretty_name(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
    let attrs = all_attrs(op);
    let names = attrs.iter().find(|a| a.name == "names").and_then(|a| a.value.as_ref());
    let agree = match names {
        Some(Attribute::Array(ns)) if ns.len() == op.results.len() => ns.iter().zip(&op.results).all(|(n, v)| match n {
            Attribute::Str { lit, .. } => p.value_text(*v).strip_prefix('%') == Some(&**lit),
            _ => false,
        }),
        _ => false,
    };
    Some((|| {
        p.op_name(&op.name)?;
        p.attr_dict("attributes ", &attrs, if agree { &["names"] } else { &[] })?;
        p.loc(&op.loc)
    })())
}

/// `test.wrapping_region wraps "some.op"(..) : (..) -> (..)`: the op in its region, returned by
/// a `test.return` (TestOpsSyntax.cpp)
fn parse_wrapping<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
    p.expect_lit("wraps")?;
    if !p.at(b'"') {
        return p.err("expected a generic op");
    }
    let inner = p.op()?;
    let results = inner.ty.results.clone();
    let loc = inner.loc.clone();
    let ret = Operation { name: "test.return".into(), operands: inner.results.clone(), ty: FunctionType { inputs: results.clone(), results: Vec::new() }, loc: loc.clone(), ..Operation::default() };
    let (ir, seg) = p.ir_mut();
    let r = ir.region(seg);
    ir.block(r, BlockNode { args: Vec::new(), ops: vec![inner, ret] });
    Ok(Operation { name: "test.wrapping_region".into(), regions: vec![r], ty: FunctionType { inputs: Vec::new(), results }, loc, ..Operation::default() })
}

fn print_wrapping(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
    let [r] = op.regions.as_slice() else { return None };
    let [b] = p.blocks_of(*r)[..] else { return None };
    let ops = p.ops_of(b);
    let [inner, ret] = ops.as_slice() else { return None };
    if ret.name != "test.return" || ret.operands != inner.results || !op.attributes.is_empty() || op.properties.is_some() || inner.loc != op.loc {
        return None;
    }
    Some((|| {
        p.op_name(&op.name)?;
        p.write_str(" wraps ")?;
        p.generic(inner)
    })())
}

/// `test.pretty_printed_region %a, %b start test.special.op end : (t, t) -> t`: a block of two
/// `t` arguments, the op of them and a `test.return` of its result; else `(%a, %b) ({..}) : ..`
/// (TestOpsSyntax.cpp)
fn parse_pretty_region<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
    const NAME: &str = "test.pretty_printed_region";
    let operands = p.values()?;
    if !p.eat_kw("start") {
        p.expect("(")?;
        let mut regions = vec![p.region()?];
        while p.eat(",") {
            regions.push(p.region()?);
        }
        p.expect(")")?;
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.fn_ty()?;
        let (properties, attributes) = split(p, NAME, dict);
        let loc = p.opt_loc()?;
        return Ok(Operation { name: NAME.into(), operands, properties, attributes, regions, ty, loc, ..Operation::default() });
    }
    let inner = p.ident()?;
    p.expect_lit("end")?;
    p.expect(":")?;
    let ty = p.fn_ty()?;
    let loc = p.opt_loc()?;
    if ty.inputs.len() != operands.len() {
        return p.err("as many operand types as operands");
    }
    let Some(t) = ty.inputs.first().cloned() else { return p.err("an operand at least") };
    let (lhs, rhs) = (p.new_arg("arg", t.clone(), loc.clone()), p.new_arg("arg", t.clone(), loc.clone()));
    let (ir, seg) = p.ir_mut();
    let res = ir.value(seg);
    let special = Operation { results: vec![res], name: Str::Owned(inner.into()), operands: vec![lhs.value, rhs.value], ty: FunctionType { inputs: vec![t.clone(); 2], results: vec![t.clone()] }, loc: loc.clone(), ..Operation::default() };
    let ret = Operation { name: "test.return".into(), operands: vec![res], ty: FunctionType { inputs: vec![t], results: Vec::new() }, loc: loc.clone(), ..Operation::default() };
    let r = ir.region(seg);
    ir.block(r, BlockNode { args: Vec::new(), ops: vec![special, ret] });
    p.set_entry(r, vec![lhs, rhs]);
    Ok(Operation { name: NAME.into(), operands, regions: vec![r], ty, loc, ..Operation::default() })
}

fn print_pretty_region(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
    let [r] = op.regions.as_slice() else { return None };
    let first = p.blocks_of(*r).first().and_then(|b| p.ops_of(*b).into_iter().next())?;
    if op.ty.inputs.len() != op.operands.len() || !op.attributes.is_empty() || op.properties.is_some() {
        return None;
    }
    Some((|| {
        p.op_name(&op.name)?;
        p.write_char(' ')?;
        p.values(&op.operands, ", ")?;
        if first.name == "test.special.op" {
            p.write_str(" start test.special.op end")?;
        } else {
            p.write_str(" (")?;
            p.region(*r, true)?;
            p.write_char(')')?;
        }
        write!(p, " : {}", op.ty)?;
        p.loc(&op.loc)
    })())
}

/// `test.polyfor %i, %j {..}`: the `index` arguments of the region's entry block
/// (TestOpsSyntax.cpp)
fn parse_polyfor<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
    let mut names = Vec::new();
    while p.at(b'%') {
        names.push(p.sigil('%')?);
        if !p.eat(",") {
            break;
        }
    }
    let loc0 = None;
    let args: Vec<BlockArg<'a>> = names.into_iter().map(|n| p.new_arg(n, Type::Index, loc0.clone())).collect();
    let r = p.region()?;
    p.set_entry_args(r, args);
    let loc = p.opt_loc()?;
    Ok(Operation { name: "test.polyfor".into(), regions: vec![r], loc, ..Operation::default() })
}

fn print_polyfor(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
    let [r] = op.regions.as_slice() else { return None };
    let args = p.entry_args(*r)?;
    if !op.attributes.is_empty() || op.properties.is_some() || args.iter().any(|a| a.ty != Type::Index) {
        return None;
    }
    Some((|| {
        p.op_name(&op.name)?;
        p.write_char(' ')?;
        for (i, a) in args.iter().enumerate() {
            if i > 0 {
                p.write_str(", ")?;
            }
            p.value(a.value)?;
        }
        p.write_char(' ')?;
        p.region(*r, false)?;
        p.loc(&op.loc)
    })())
}

/// `test.with_bounds_region {umin = .., ..} %x : t {..}` (TestOpDefs.cpp)
fn parse_bounds<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
    const NAME: &str = "test.with_bounds_region";
    let dict = p.opt_dict()?;
    let arg = p.block_arg()?;
    let r = p.region()?;
    p.set_entry_args(r, vec![arg]);
    let (properties, attributes) = split(p, NAME, dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: NAME.into(), properties, attributes, regions: vec![r], loc, ..Operation::default() })
}

fn print_bounds(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
    let [r] = op.regions.as_slice() else { return None };
    let [arg] = &p.entry_args(*r)?[..] else { return None };
    let arg = arg.clone();
    let attrs = all_attrs(op);
    Some((|| {
        p.op_name(&op.name)?;
        p.attr_dict("", &attrs, &[])?;
        p.write_char(' ')?;
        p.block_arg(&arg)?;
        p.write_char(' ')?;
        p.region(*r, false)?;
        p.loc(&op.loc)
    })())
}

/// `test.affine_scope {..}` (TestOpDefs.cpp)
fn parse_scope<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
    let r = p.region()?;
    let loc = p.opt_loc()?;
    Ok(Operation { name: "test.affine_scope".into(), regions: vec![r], loc, ..Operation::default() })
}

fn print_scope(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
    let [r] = op.regions.as_slice() else { return None };
    if !op.attributes.is_empty() || op.properties.is_some() || p.entry_has_args(*r) {
        return None;
    }
    Some((|| {
        p.op_name(&op.name)?;
        p.write_char(' ')?;
        p.region(*r, false)?;
        p.loc(&op.loc)
    })())
}

/// `test.single_no_terminator_custom_asm_op{..}` (TestOpDefs.cpp): the region right after the
/// name
fn parse_no_terminator<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
    let r = p.region()?;
    let loc = p.opt_loc()?;
    Ok(Operation { name: "test.single_no_terminator_custom_asm_op".into(), regions: vec![r], loc, ..Operation::default() })
}

fn print_no_terminator(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
    let [r] = op.regions.as_slice() else { return None };
    if !op.attributes.is_empty() || op.properties.is_some() || p.entry_has_args(*r) {
        return None;
    }
    Some((|| {
        p.op_name(&op.name)?;
        p.region(*r, false)?;
        p.loc(&op.loc)
    })())
}

/// `test.region_if %a, %b: t, u -> (r) then {..} else {..} join {..}`
#[mlir::op(
    "test.region_if",
    custom,
    results(results)
)]
pub struct RegionIfOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    #[region(name = "thenRegion")]
    pub then_region: RegionId,
    #[region(name = "elseRegion")]
    pub else_region: RegionId,
    #[region(name = "joinRegion")]
    pub join_region: RegionId,
    pub operand_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

impl Print for RegionIfOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.values(&self.operand, ", ")?;
        write!(p, ": {}", Sep(&self.operand_ty, ", "))?;
        if !self.results.is_empty() {
            p.write_str(" -> ")?;
            p.arrow_types(&self.results)?;
        }
        p.write_str(" then ")?;
        p.region(self.then_region, true)?;
        p.write_str(" else ")?;
        p.region(self.else_region, true)?;
        p.write_str(" join ")?;
        p.region(self.join_region, true)?;
        p.attr_dict("", &self.attrs, &[])
    }
}

impl Parse for RegionIfOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let operand = p.values()?;
        p.expect(":")?;
        let operand_ty = p.types()?;
        if operand.len() != operand_ty.len() {
            return p.err("as many types as operands");
        }
        let results = if p.eat("->") { p.arrow_types()? } else { Vec::new() };
        p.expect_lit("then")?;
        let then_region = p.region()?;
        p.expect_lit("else")?;
        let else_region = p.region()?;
        p.expect_lit("join")?;
        let join_region = p.region()?;
        let op = RegionIfOp { operand, then_region, else_region, join_region, operand_ty, results, attrs: p.opt_dict()?, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `test.with_nice_properties "foo bar" is -3`: property `prop`, `{label = "foo bar", value = -3
/// : i32}`, in its own syntax (`customPrintProperties`, TestDialect.cpp)
fn parse_nice<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
    const NAME: &str = "test.with_nice_properties";
    let label = if p.at(b'"') { Attribute::Str { lit: p.string()?.into(), ty: None } } else { Attribute::str(p.ident()?) };
    p.expect_lit("is")?;
    let neg = p.eat("-");
    let n: i128 = p.number()?;
    let value = Attribute::of_int(if neg { -n } else { n }, Type::int(32));
    let prop = Attribute::Dict(vec![NamedAttr { name: "label".into(), value: Some(label) }, NamedAttr { name: "value".into(), value: Some(value) }]);
    let attributes = p.opt_dict()?;
    let loc = p.opt_loc()?;
    let properties = Some(Attribute::Dict(vec![NamedAttr { name: "prop".into(), value: Some(prop) }]));
    Ok(Operation { name: NAME.into(), properties, attributes, loc, ..Operation::default() })
}

fn print_nice(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
    let Some(Attribute::Dict(props)) = &op.properties else { return None };
    let [NamedAttr { name, value: Some(Attribute::Dict(prop)) }] = props.as_slice() else { return None };
    let field = |k: &str| prop.iter().find(|a| a.name == k).and_then(|a| a.value.as_ref());
    let (Some(Attribute::Str { lit, .. }), Some(value)) = (field("label"), field("value")) else { return None };
    let value = value.int().ok()?;
    if name != "prop" || prop.len() != 2 {
        return None;
    }
    let keyword = lit.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && lit.chars().all(|c| c.is_ascii_alphanumeric() || "_$.".contains(c));
    Some((|| {
        p.op_name(&op.name)?;
        if keyword { write!(p, " {lit}")? } else { write!(p, " \"{lit}\"")? }
        write!(p, " is {value}")?;
        p.attr_dict("", &op.attributes, &[])?;
        p.loc(&op.loc)
    })())
}
