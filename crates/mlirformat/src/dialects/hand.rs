//! What the ops of a custom form MLIR's C++ reads and prints share: a template over the
//! generated struct of an op with its parse and print by hand, and the pieces they are made of

use crate::common::{Attribute, NamedAttr, Operation, Str, Template, Type};
use crate::parser::{Parser, R};
use crate::printer::{Printer, Sep};
use crate::ValueId;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::{self, Write};

pub type ParseFn = for<'a> fn(&mut Parser<'a, '_>) -> R<Operation<'a>>;
pub type PrintFn = fn(&Operation<'_>, &mut Printer<'_, '_>) -> Option<fmt::Result>;

/// The template of the generated struct, read and printed by `parse` and `print`
#[inline]
pub fn by_hand(generated: Template, parse: ParseFn, print: PrintFn) -> Template {
    Template { custom: true, parse, print, format: || None, ..generated }
}

/// The property `name` of `op`
pub fn prop<'o, 'a>(op: &'o Operation<'a>, name: &str) -> Option<&'o Attribute<'a>> {
    match &op.properties {
        Some(Attribute::Dict(d)) => d.iter().find(|a| a.name == name).and_then(|a| a.value.as_ref()),
        _ => None,
    }
}

/// Whether `op` has the property `name`, a unit one too
pub fn has_prop(op: &Operation<'_>, name: &str) -> bool {
    matches!(&op.properties, Some(Attribute::Dict(d)) if d.iter().any(|a| a.name == name))
}

/// The properties and attributes of `op` but those of `elide`, by name, as MLIR prints them
/// in one dictionary
pub fn visible<'a>(op: &Operation<'a>, elide: &[&str]) -> Vec<NamedAttr<'a>> {
    let props = match &op.properties {
        Some(Attribute::Dict(d)) => d.as_slice(),
        _ => &[],
    };
    let mut all: Vec<NamedAttr<'a>> = props.iter().chain(&op.attributes).filter(|a| !elide.contains(&&*a.name)).cloned().collect();
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

/// `props` with the inherent attributes of `dict` and the defaults of those left out, and the
/// rest of `dict`
pub fn split<'a>(p: &Parser<'a, '_>, name: &str, mut props: Vec<NamedAttr<'a>>, dict: Vec<NamedAttr<'a>>) -> (Option<Attribute<'a>>, Vec<NamedAttr<'a>>) {
    let inherent = p.opt().op_info(name).map_or(&[][..], |i| i.inherent);
    let mut attrs = Vec::new();
    for a in dict {
        if inherent.contains(&&*a.name) { props.push(a) } else { attrs.push(a) }
    }
    // the properties of a default the text leaves out, as MLIR's parser sets them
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

#[inline]
pub fn named<'a>(name: &str, value: Attribute<'a>) -> NamedAttr<'a> {
    NamedAttr { name: Str::Owned(name.into()), value: (value != Attribute::Unit).then_some(value) }
}

/// Values `%a, %b` as long as one comes
pub fn values<'a>(p: &mut Parser<'a, '_>) -> R<Vec<ValueId>> {
    let mut out = Vec::new();
    while p.at(b'%') {
        out.push(p.value()?);
        if !p.eat(",") {
            break;
        }
    }
    Ok(out)
}

/// Types `t, u` as long as one comes
pub fn types<'a>(p: &mut Parser<'a, '_>) -> R<Vec<Type<'a>>> {
    let mut out = alloc::vec![p.ty()?];
    while p.eat(",") {
        out.push(p.ty()?);
    }
    Ok(out)
}

/// Result types as MLIR writes them after `->`: one bare, else in parentheses
pub fn result_types<'a>(p: &mut Parser<'a, '_>) -> R<Vec<Type<'a>>> {
    if !p.eat("(") {
        return Ok(alloc::vec![p.ty()?]);
    }
    if p.eat(")") {
        return Ok(Vec::new());
    }
    let ts = types(p)?;
    p.expect(")")?;
    Ok(ts)
}

/// Result types as MLIR writes them after `->`
pub fn write_results(p: &mut Printer<'_, '_>, ts: &[Type<'_>]) -> fmt::Result {
    match ts {
        [t] if !matches!(t, Type::Function(_)) => write!(p, "{t}"),
        ts => write!(p, "({})", Sep(ts, ", ")),
    }
}

/// `%x = %v, ...`: the names of the region's arguments, and the values bound to them
pub fn bindings<'a>(p: &mut Parser<'a, '_>) -> R<(Vec<String>, Vec<ValueId>)> {
    let (mut names, mut values) = (Vec::new(), Vec::new());
    p.expect("(")?;
    while !p.eat(")") {
        names.push(String::from(p.sigil('%')?));
        p.expect("=")?;
        values.push(p.value()?);
        p.eat(",");
    }
    Ok((names, values))
}

/// `%x = %v, ...` of the arguments of `r`'s entry block and `values`
pub fn write_bindings(p: &mut Printer<'_, '_>, r: crate::RegionId, values: &[ValueId]) -> Option<fmt::Result> {
    let args = p.entry_args(r)?;
    if args.len() != values.len() {
        return None;
    }
    Some((|| {
        p.write_char('(')?;
        for (i, (a, v)) in args.iter().zip(values).enumerate() {
            if i > 0 {
                p.write_str(", ")?;
            }
            p.value(a.value)?;
            p.write_str(" = ")?;
            p.value(*v)?;
        }
        p.write_char(')')
    })())
}

/// The entry block of `r` gets arguments named `names` of `types` where it has none
pub fn bind_entry<'a>(p: &mut Parser<'a, '_>, r: crate::RegionId, names: Vec<String>, types: &[Type<'a>]) {
    let has = {
        let (ir, _) = p.ir_mut();
        ir.blocks(r).first().is_some_and(|b| !ir.node(*b).args.is_empty())
    };
    if has || names.is_empty() {
        return;
    }
    let args = names.into_iter().zip(types).map(|(n, t)| p.new_arg(n, t.clone(), None)).collect();
    p.set_entry_args(r, args);
}

/// Whether `r`'s entry block has arguments
pub fn entry_has_args(p: &Printer<'_, '_>, r: crate::RegionId) -> bool {
    p.entry_args(r).is_some_and(|a| !a.is_empty())
}

/// The properties of a function-like op its signature stands for
pub const FUNC_PROPS: [&str; 5] = ["sym_name", "function_type", "sym_visibility", "arg_attrs", "res_attrs"];

/// What a function-like op reads before its body and after its signature: the words, like
/// `attributes {...}`, of an op that has more than func.func
pub type FuncExtra<'a, 'p> = &'p mut dyn FnMut(&mut Parser<'a, '_>) -> R<Vec<NamedAttr<'a>>>;

/// `[private] @f(%a: t {attrs}, ...) [-> (t {attrs}, ...)] [attributes {...}] [{ body }]` of
/// MLIR's function interface, as the op `name`; `words` are the unit properties written
/// before the symbol, and `extra` reads what comes between the signature and the body
pub fn parse_func<'a>(p: &mut Parser<'a, '_>, name: &str, ns: Option<&'static str>, words: &[&str], extra: FuncExtra<'a, '_>) -> R<Operation<'a>> {
    let visibility = ["private", "public", "nested"].into_iter().find(|v| p.eat_kw(v));
    let units: Vec<NamedAttr<'a>> = words.iter().filter(|w| p.eat_kw(w)).map(|w| NamedAttr { name: Str::Owned((*w).into()), value: None }).collect();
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
        alloc::vec![(p.ty()?, Vec::new())]
    };
    let mut props = extra(p)?;
    props.extend(units);
    let dict = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
    if let Some(a) = dict.iter().find(|a| ["sym_name", "sym_visibility", "function_type"].contains(&&*a.name)) {
        return p.err(alloc::format!("'{}' is an inferred attribute and should not be specified in the explicit attribute dictionary", a.name));
    }
    if entries.iter().any(|(a, ..)| a.is_some()) && entries.iter().any(|(a, ..)| a.is_none()) {
        return p.err("expected SSA identifier");
    }
    let body = if p.at(b'{') { p.region_in(ns)? } else { p.empty_region() };
    let (mut args, mut inputs, mut arg_dicts) = (Vec::new(), Vec::new(), Vec::new());
    for (arg, ty, d) in entries {
        if let Some((n, loc)) = arg {
            args.push(p.new_arg(n, ty.clone(), loc));
        }
        inputs.push(ty);
        arg_dicts.push(d);
    }
    if !args.is_empty() || inputs.is_empty() {
        p.set_entry(body, args);
    }
    let (results, res_dicts): (Vec<_>, Vec<_>) = results.into_iter().unzip();
    props.push(named("sym_name", Attribute::str(&sym_name)));
    props.push(named("function_type", Attribute::Type(Type::Function(alloc::boxed::Box::new(crate::FunctionType { inputs, results })))));
    // with the dictionary: a property where the op has one, else discardable
    let mut dict = dict;
    if let Some(v) = visibility {
        dict.push(named("sym_visibility", Attribute::str(v)));
    }
    if let Some(a) = Attribute::dicts(arg_dicts) {
        props.push(named("arg_attrs", a));
    }
    if let Some(a) = Attribute::dicts(res_dicts) {
        props.push(named("res_attrs", a));
    }
    let (properties, attributes) = split(p, name, props, dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: Str::Owned(name.into()), properties, attributes, regions: alloc::vec![body], loc, ..Operation::default() })
}

/// The string of the string attribute `a`
pub fn str_of<'o>(a: &'o Attribute<'_>) -> Option<&'o str> {
    match a {
        Attribute::Str { lit, ty: None } => Some(lit),
        _ => None,
    }
}

/// A function-like op as [`parse_func`] reads it; `extra` writes what comes between the
/// signature and `attributes`, and `elide` names what it wrote
pub fn print_func(op: &Operation<'_>, p: &mut Printer<'_, '_>, ns: Option<&'static str>, words: &[&str], elide: &[&str], extra: &dyn Fn(&mut Printer<'_, '_>) -> fmt::Result) -> Option<fmt::Result> {
    let [body] = op.regions.as_slice() else { return None };
    if !op.operands.is_empty() || !op.ty.results.is_empty() || !op.successors.is_empty() {
        return None;
    }
    let Attribute::Type(Type::Function(ty)) = prop(op, "function_type")? else { return None };
    let sym_name = str_of(prop(op, "sym_name")?)?;
    // a property of most, a discardable attribute of the ops that have no such property
    let visibility = match prop(op, "sym_visibility").or_else(|| op.attributes.iter().find(|a| a.name == "sym_visibility").and_then(|a| a.value.as_ref())) {
        Some(v) => Some(str_of(v)?),
        None => None,
    };
    let args = p.entry_args(*body).unwrap_or_default();
    if !args.is_empty() && args.len() != ty.inputs.len() {
        return None;
    }
    let mut hidden: Vec<&str> = FUNC_PROPS.to_vec();
    hidden.extend(elide);
    hidden.extend(words);
    let units: Vec<&str> = words.iter().copied().filter(|w| has_prop(op, w) && prop(op, w).is_none()).collect();
    let attrs = visible(op, &hidden);
    Some((|| {
        p.op_name(&op.name)?;
        if let Some(v) = visibility {
            write!(p, " {v}")?;
        }
        for w in &units {
            write!(p, " {w}")?;
        }
        p.write_char(' ')?;
        p.sym_name(sym_name)?;
        p.func_signature(ty, &args, prop(op, "arg_attrs"), prop(op, "res_attrs"))?;
        extra(p)?;
        p.attr_dict("attributes ", &attrs, &[])?;
        if !p.region_empty(*body) {
            p.write_char(' ')?;
            p.region_in(ns, *body, false)?;
        }
        p.loc(&op.loc)
    })())
}

/// The template of the function-like op `O` of `generated`, read and printed as MLIR's
/// function interface
pub fn func<O: crate::Op<'static>>(generated: Template) -> Template {
    fn parse<'a, O: crate::Op<'static>>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        parse_func(p, O::spec().name, None, &[], &mut |_| Ok(Vec::new()))
    }
    fn print(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
        print_func(op, p, None, &[], &[], &|_| Ok(()))
    }
    by_hand(generated, parse::<O>, print)
}

/// The `affine_map<body>` attribute, by the alias the text names it with where there is one
pub fn map_attr<'a>(p: &Parser<'a, '_>, body: &str) -> Attribute<'a> {
    match p.alias_named(&alloc::format!("affine_map<{body}>")) {
        Some(name) => Attribute::Extended { ext: alloc::boxed::Box::new(crate::Extended { name: Str::Owned(name.into()), body: None, params: Vec::new() }), ty: None },
        None => Attribute::Builtin { name: Str::Borrowed("affine_map"), body: Str::Owned(alloc::format!("<{body}>")), ty: None },
    }
}

/// The body of the affine map `a`, through an alias, as the parser has it
pub fn map_text(p: &Parser<'_, '_>, a: &Attribute<'_>) -> Option<String> {
    let alias = |n: &str| p.alias(n).map(String::from);
    super::affine_ops::map_body(a, &alias)
}

/// The body of the affine map `a`, through an alias, as the printer has it
pub fn map_shown(p: &Printer<'_, '_>, a: &Attribute<'_>) -> Option<String> {
    let alias = |n: &str| p.alias(n).map(String::from);
    super::affine_ops::map_body(a, &alias)
}

/// `(d0, .., d{n-1}) -> (d{n-k}, .., d{n-1})`
pub fn minor_identity(n: usize, k: usize) -> String {
    let dims = (0..n).map(|i| alloc::format!("d{i}")).collect::<Vec<_>>();
    alloc::format!("({}) -> ({})", dims.join(", "), dims[n.saturating_sub(k)..].join(", "))
}

/// `operandSegmentSizes = array<i32: ..>`
pub fn segments<'a>(sizes: &[usize]) -> NamedAttr<'a> {
    named("operandSegmentSizes", Attribute::DenseArray { ty: Type::int(32), values: sizes.iter().map(|n| Str::Owned(alloc::format!("{n}"))).collect() })
}

/// `(4, %n, 8)` between `open` and `close`: the static values with the sentinel where a value
/// is, and the values
pub fn mixed<'a>(p: &mut Parser<'a, '_>, open: &str, close: &str) -> R<(Attribute<'a>, Vec<ValueId>)> {
    p.expect(open)?;
    let (mut statics, mut dynamic) = (Vec::new(), Vec::new());
    while !p.eat(close) {
        if p.at(b'%') {
            dynamic.push(p.value()?);
            statics.push(Str::Borrowed(crate::parser::SENTINEL));
        } else {
            let neg = p.eat("-");
            let n: i64 = p.number()?;
            statics.push(Str::Owned(alloc::format!("{}", if neg { -n } else { n })));
        }
        p.eat(",");
    }
    Ok((Attribute::DenseArray { ty: Type::int(64), values: statics.into() }, dynamic))
}

/// `statics` with `dynamic` where the sentinel is, between `open` and `close`
pub fn write_mixed(p: &mut Printer<'_, '_>, open: &str, close: &str, statics: &[i64], dynamic: &[ValueId]) -> fmt::Result {
    let mut next = dynamic.iter();
    p.write_str(open)?;
    for (i, s) in statics.iter().enumerate() {
        p.write_str(if i > 0 { ", " } else { "" })?;
        match *s == i64::MIN {
            true => p.value(*next.next().ok_or(fmt::Error)?)?,
            false => write!(p, "{s}")?,
        }
    }
    p.write_str(close)
}

/// The number of values `statics` stands for
#[inline]
pub fn dynamic_count(statics: &[i64]) -> usize {
    statics.iter().filter(|s| **s == i64::MIN).count()
}

/// The sizes of `operandSegmentSizes` of `op`
pub fn sizes(op: &Operation<'_>) -> Option<Vec<usize>> {
    prop(op, "operandSegmentSizes")?.dense_values()?.into_iter().map(|n| usize::try_from(n).ok()).collect()
}
