//! The spirv ops of a custom form of MLIR's C++: `spirv.module` and `spirv.func`

use super::hand::{self, by_hand, named, prop, split, str_of, visible};
use crate::common::{Attribute, Op, Operation, Str, Template};
use crate::mlir;
use crate::parser::{Parser, R};
use crate::printer::Printer;
use crate::spirv;
use alloc::vec::Vec;
use core::fmt::{self, Write};

pub fn templates() -> Vec<Template> {
    alloc::vec![
        by_hand(spirv::ModuleOp::template(), parse_module, print_module),
        by_hand(spirv::FuncOp::template(), parse_func, print_func),
        by_hand(spirv::IAddCarryOp::template(), parse_extended::<0>, print_extended),
        by_hand(spirv::ISubBorrowOp::template(), parse_extended::<1>, print_extended),
        by_hand(spirv::SMulExtendedOp::template(), parse_extended::<2>, print_extended),
        by_hand(spirv::UMulExtendedOp::template(), parse_extended::<3>, print_extended),
        by_hand(spirv::SpecConstantOperationOp::template(), parse_spec_operation, print_spec_operation),
    ]
}

/// `wraps "spirv.IAdd"(%a, %b) : (i32, i32) -> i32`: the op of the region, which yields its result
fn parse_spec_operation<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
    p.expect_lit("wraps")?;
    let inner = p.nested_generic()?;
    let results = inner.ty.results.clone();
    let yielded = Operation {
        name: Str::Borrowed("spirv.mlir.yield"),
        operands: inner.results.clone(),
        ty: crate::common::FunctionType { inputs: results.clone(), results: Vec::new() },
        ..Operation::default()
    };
    let region = p.empty_region();
    p.block_of(region, alloc::vec![inner, yielded]);
    let ty = crate::common::FunctionType { inputs: Vec::new(), results };
    Ok(Operation { name: Str::Borrowed("spirv.SpecConstantOperation"), regions: alloc::vec![region], ty, ..Operation::default() })
}

fn print_spec_operation(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
    let &[r] = &op.regions[..] else { return None };
    let &[b] = &p.blocks_of(r)[..] else { return None };
    let ops = p.ops_of(b);
    let [inner, yielded] = &ops[..] else { return None };
    let plain = op.attributes.is_empty() && op.properties.is_none() && inner.regions.is_empty() && inner.successors.is_empty();
    if !plain || &*yielded.name != "spirv.mlir.yield" || yielded.operands != inner.results {
        return None;
    }
    Some((|| {
        p.op_name(&op.name)?;
        p.write_str(" wraps ")?;
        p.generic(inner)
    })())
}

/// `spirv.module [@name] Logical GLSL450 [requires #spirv.vce<..>] [attributes {..}] { .. }`
fn parse_module<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
    let mut props = Vec::new();
    if p.at(b'@') {
        let name = p.sym_name()?;
        props.push(named("sym_name", Attribute::str(&name)));
    }
    let addressing = p.ident()?;
    props.push(named("addressing_model", Attribute::dialect_with("spirv.addressing_model", addressing)));
    let memory = p.ident()?;
    props.push(named("memory_model", Attribute::dialect_with("spirv.memory_model", memory)));
    if p.eat_kw("requires") {
        props.push(named("vce_triple", p.attr()?));
    }
    let dict = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
    let body = p.region()?;
    // (at least one block, as MLIR makes it)
    p.ensure_block(body, "bb0");
    let (properties, attributes) = split(p, "spirv.module", props, dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: Str::Borrowed("spirv.module"), properties, attributes, regions: alloc::vec![body], loc, ..Operation::default() })
}

fn print_module(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
    let [body] = op.regions.as_slice() else { return None };
    let addressing = prop(op, "addressing_model")?.case_of("spirv.addressing_model")?;
    let memory = prop(op, "memory_model")?.case_of("spirv.memory_model")?;
    let sym_name = match prop(op, "sym_name") {
        Some(a) => Some(str_of(a)?),
        None => None,
    };
    let vce = prop(op, "vce_triple");
    let attrs = visible(op, &["sym_name", "addressing_model", "memory_model", "vce_triple"]);
    Some((|| {
        p.op_name(&op.name)?;
        if let Some(n) = sym_name {
            p.write_char(' ')?;
            p.sym_name(n)?;
        }
        write!(p, " {addressing} {memory}")?;
        if let Some(v) = vce {
            write!(p, " requires {v}")?;
        }
        p.attr_dict("attributes ", &attrs, &[])?;
        p.write_char(' ')?;
        p.region(*body, false)?;
        p.loc(&op.loc)
    })())
}

/// `spirv.func @f(%a: t) -> t "None" [attributes {..}] { .. }`
fn parse_func<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
    let mut control = |p: &mut Parser<'a, '_>| {
        let control = p.string()?;
        Ok(alloc::vec![named("function_control", Attribute::dialect_with("spirv.function_control", control))])
    };
    hand::parse_func_as(p, "spirv.func", None, &[], &mut control, false)
}

fn print_func(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
    let control = prop(op, "function_control")?.case_of("spirv.function_control")?;
    hand::print_func_as(op, p, None, &[], &["function_control"], &|p| write!(p, " \"{control}\""), false)
}

/// The type of an attribute where it has one (`1 : i32`, `true`, `dense<..> : vector<..>`)
fn attr_type<'a>(a: &Attribute<'a>) -> Option<crate::Type<'a>> {
    match a {
        Attribute::Bool(_) => Some(crate::Type::I1),
        Attribute::Int { ty, .. } => Some(ty.clone().unwrap_or(crate::Type::int(64))),
        Attribute::Float { ty, .. } => Some(ty.clone().unwrap_or(crate::Type::Float(crate::common::FloatKind::F64))),
        Attribute::Builtin { ty, .. } | Attribute::Extended { ty, .. } => ty.clone(),
        _ => None,
    }
}

/// `spirv.Constant 1 : i32`, `spirv.Constant [..] : !spirv.array<..>`: the value, then the type
/// where the value has none of its own or is an array or a struct
#[mlir::op("spirv.Constant", custom, results(constant), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct ConstantOp<'a> {
    pub value: Attribute<'a>,
    pub constant: crate::Type<'a>,
}

impl ConstantOp<'_> {
    fn aggregate(t: &crate::Type<'_>) -> bool {
        matches!(t, crate::Type::Extended(e) if e.name == "spirv.array" || e.name == "spirv.struct")
    }
}

impl crate::common::Print for ConstantOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        // the custom form has no attributes; nor a type the value does not tell, but where the
        // type is an array or a struct
        let shown = attr_type(&self.value);
        if !self.attrs.is_empty() || (!Self::aggregate(&self.constant) && shown.as_ref() != Some(&self.constant)) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        write!(p, " {}", self.value)?;
        if Self::aggregate(&self.constant) {
            write!(p, " : {}", self.constant)?;
        }
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for ConstantOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let value = p.attr()?;
        let mut ty = attr_type(&value);
        let tensor = |t: &Option<crate::Type<'_>>| matches!(t, Some(crate::Type::Shaped(s)) if s.kind == crate::common::ShapedKind::Tensor);
        if ty.is_none() || tensor(&ty) {
            p.expect(":")?;
            ty = Some(p.ty()?);
        } else if matches!(&ty, Some(crate::Type::Extended(e)) if e.name == "spirv.arm.tensor") && p.eat(":") {
            ty = Some(p.ty()?);
        }
        let Some(constant) = ty else { return p.err("expected a type") };
        let op = ConstantOp { value, constant, attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// An integer of no type as an `i32`
fn i32(a: Attribute<'_>) -> Attribute<'_> {
    match a {
        Attribute::Int { lit, ty: None } => Attribute::Int { lit, ty: Some(crate::Type::int(32)) },
        a => a,
    }
}

/// The symbol name of a string attribute
fn symbol_text(a: &Attribute<'_>) -> Option<alloc::string::String> {
    a.text().ok().map(|s| alloc::string::String::from(&*s))
}

/// `spirv.SpecConstant @sym spec_id(1) = 42 : i32`
#[mlir::op("spirv.SpecConstant", custom)]
pub struct SpecConstantOp<'a> {
    pub sym_name: Attribute<'a>,
    pub default_value: Attribute<'a>,
}

impl crate::common::Print for SpecConstantOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let spec_id = self.attrs.iter().find(|a| a.name == "spec_id").and_then(|a| a.value.as_ref());
        let others = self.attrs.iter().any(|a| a.name != "spec_id");
        let (Some(name), false) = (symbol_text(&self.sym_name), others) else { return self.print_generic(p) };
        if spec_id.is_some_and(|s| !matches!(s, Attribute::Int { .. })) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.sym_name(&name)?;
        if let Some(Attribute::Int { lit, .. }) = spec_id {
            write!(p, " spec_id({lit})")?;
        }
        write!(p, " = {}", self.default_value)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for SpecConstantOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let sym_name = Attribute::str(&p.sym_name()?);
        let mut attrs = Vec::new();
        if p.eat_kw("spec_id") {
            p.expect("(")?;
            // (an integer written untyped: an i64, as MLIR reads it)
            let id = match p.attr()? {
                Attribute::Int { lit, ty: None } => Attribute::Int { lit, ty: Some(crate::Type::int(64)) },
                a => a,
            };
            p.expect(")")?;
            attrs.push(crate::common::NamedAttr { name: "spec_id".into(), value: Some(id) });
        }
        p.expect("=")?;
        let default_value = p.attr()?;
        let op = SpecConstantOp { sym_name, default_value, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `spirv.GlobalVariable @var initializer(@init) bind(0, 1) built_in("..") {..} : !spirv.ptr<..>`
#[mlir::op("spirv.GlobalVariable", custom)]
pub struct GlobalVariableOp<'a> {
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub sym_name: Attribute<'a>,
    pub initializer: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub location: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub binding: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub descriptor_set: Option<Attribute<'a>>,
    pub built_in: Option<Attribute<'a>>,
    #[attr(dialect = "spirv.linkage_attributes")]
    pub linkage_attributes: Option<Attribute<'a>>,
}

impl crate::common::Print for GlobalVariableOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Some(name), Attribute::Type(ty)) = (symbol_text(&self.sym_name), &self.type_) else { return self.print_generic(p) };
        let initializer = match &self.initializer {
            None => None,
            Some(Attribute::SymbolRef(path)) if path.len() == 1 => Some(&*path[0]),
            Some(_) => return self.print_generic(p),
        };
        let bind = match (&self.descriptor_set, &self.binding) {
            (Some(Attribute::Int { lit: set, .. }), Some(Attribute::Int { lit: b, .. })) => Some((set, b)),
            _ => None,
        };
        let built_in = match &self.built_in {
            Some(a @ Attribute::Str { .. }) => a.text().ok(),
            _ => None,
        };
        // the rest in the attribute dictionary, by name
        let mut rest: Vec<crate::common::NamedAttr<'_>> = self.attrs.iter().filter(|a| a.name != "storage_class").cloned().collect();
        let none = None;
        let kept = [
            ("location", &self.location),
            ("linkage_attributes", &self.linkage_attributes),
            ("descriptor_set", if bind.is_none() { &self.descriptor_set } else { &none }),
            ("binding", if bind.is_none() { &self.binding } else { &none }),
            ("built_in", if built_in.is_none() { &self.built_in } else { &none }),
        ];
        for (name, a) in kept {
            if let Some(a) = a {
                rest.push(crate::common::NamedAttr { name: name.into(), value: Some(a.clone()) });
            }
        }
        rest.sort_by(|a, b| a.name.cmp(&b.name));
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.sym_name(&name)?;
        if let Some(init) = initializer {
            p.write_str(" initializer(")?;
            p.sym_name(init)?;
            p.write_char(')')?;
        }
        if let Some((set, b)) = bind {
            write!(p, " bind({set}, {b})")?;
        }
        if let Some(b) = built_in {
            write!(p, " built_in({})", Attribute::str(&b))?;
        }
        p.attr_dict("", &rest, &[])?;
        write!(p, " : {ty}")?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for GlobalVariableOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let sym_name = Attribute::str(&p.sym_name()?);
        let mut initializer = None;
        if p.eat_kw("initializer") {
            p.expect("(")?;
            initializer = Some(p.attr()?);
            p.expect(")")?;
        }
        let (mut descriptor_set, mut binding, mut built_in) = (None, None, None);
        if p.eat_kw("bind") {
            p.expect("(")?;
            descriptor_set = Some(i32(p.attr()?));
            p.expect(",")?;
            binding = Some(i32(p.attr()?));
            p.expect(")")?;
        } else if p.eat_kw("built_in") {
            p.expect("(")?;
            built_in = Some(p.attr()?);
            p.expect(")")?;
        }
        let (mut location, mut linkage_attributes, mut attrs) = (None, None, Vec::new());
        for a in p.opt_dict()? {
            let v = a.value.clone();
            match &*a.name {
                "location" => location = v,
                "linkage_attributes" => linkage_attributes = v,
                "descriptor_set" => descriptor_set = v,
                "binding" => binding = v,
                "built_in" => built_in = v,
                "initializer" => initializer = v,
                _ => attrs.push(a),
            }
        }
        p.expect(":")?;
        let ty = p.ty()?;
        if pointer(&ty).is_none() {
            return p.err("expected spirv.ptr type");
        }
        let type_ = Attribute::Type(ty);
        let op = GlobalVariableOp { type_, sym_name, initializer, location, binding, descriptor_set, built_in, linkage_attributes, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// ` ["Volatile|Aligned", 4]`: the memory access, and its alignment where it is aligned (`None`
/// where these are not of the custom form)
fn memory_access_text(access: &Option<Attribute<'_>>, alignment: &Option<Attribute<'_>>) -> Option<alloc::string::String> {
    let Some(access) = access else { return alignment.is_none().then(alloc::string::String::new) };
    let Attribute::Extended { ext, .. } = access else { return None };
    let case = ext.inner()?;
    let aligned = case.split('|').any(|c| c.trim() == "Aligned");
    let mut out = alloc::format!(" [{}", Attribute::str(case));
    match alignment {
        Some(Attribute::Int { lit, .. }) if aligned => out.push_str(&alloc::format!(", {lit}")),
        None => {}
        Some(_) => return None,
    }
    out.push(']');
    Some(out)
}

/// The memory access and the alignment of `["Aligned", 4]`, nothing where there is no `[`
fn memory_access<'a>(p: &mut Parser<'a, '_>) -> R<(Option<Attribute<'a>>, Option<Attribute<'a>>)> {
    if !p.eat("[") {
        return Ok((None, None));
    }
    let case = p.string()?;
    let mut alignment = None;
    if case.split('|').any(|c| c.trim() == "Aligned") {
        p.expect(",")?;
        alignment = Some(i32(p.attr()?));
    }
    p.expect("]")?;
    Ok((Some(Attribute::dialect_with("spirv.memory_access", case)), alignment))
}

/// The storage class and the pointee of a `!spirv.ptr<pointee, class>`
fn pointer<'t>(t: &crate::Type<'t>) -> Option<(alloc::string::String, crate::Type<'static>)> {
    match crate::dialects::spirv_types::SpirvType::try_from(t).ok()? {
        crate::dialects::spirv_types::SpirvType::Ptr { pointee, storage } => Some((storage, *pointee)),
        _ => None,
    }
}

/// `"Function"`, then the pointer to the type: what a load or store reads
fn class_and_pointer<'a>(p: &mut Parser<'a, '_>) -> R<alloc::string::String> {
    Ok(alloc::string::String::from(p.string()?))
}

/// `spirv.Load "Function" %ptr ["Aligned", 4] {..} : f32`
#[mlir::op("spirv.Load", custom, results(value))]
pub struct LoadOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: crate::ValueId,
    #[attr(dialect = "spirv.memory_access")]
    pub memory_access: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub alignment: Option<Attribute<'a>>,
    pub ptr_ty: crate::Type<'a>,
    pub value: crate::Type<'a>,
}

impl crate::common::Print for LoadOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Some((class, pointee)) = pointer(&self.ptr_ty) else { return self.print_generic(p) };
        if pointee != self.value || self.attrs.iter().any(|a| a.name == "memory_access" || a.name == "alignment") {
            return self.print_generic(p);
        }
        let Some(access) = memory_access_text(&self.memory_access, &self.alignment) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        write!(p, " {} ", Attribute::str(&class))?;
        p.value(self.ptr)?;
        p.write_str(&access)?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.value)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for LoadOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let class = class_and_pointer(p)?;
        let ptr = p.value()?;
        let (memory_access, alignment) = memory_access(p)?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let value = p.ty()?;
        let ptr_ty = crate::dialects::spirv_types::SpirvType::ptr(value.clone(), &class);
        let op = LoadOp { ptr, memory_access, alignment, ptr_ty, value, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `spirv.Store "Function" %ptr, %value ["Aligned", 4] : f32 {..}`
#[mlir::op("spirv.Store", custom)]
pub struct StoreOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: crate::ValueId,
    #[slot(value_ty)]
    pub value: crate::ValueId,
    #[attr(dialect = "spirv.memory_access")]
    pub memory_access: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub alignment: Option<Attribute<'a>>,
    pub ptr_ty: crate::Type<'a>,
    pub value_ty: crate::Type<'a>,
}

impl crate::common::Print for StoreOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Some((class, pointee)) = pointer(&self.ptr_ty) else { return self.print_generic(p) };
        if pointee != self.value_ty || self.attrs.iter().any(|a| a.name == "memory_access" || a.name == "alignment") {
            return self.print_generic(p);
        }
        let Some(access) = memory_access_text(&self.memory_access, &self.alignment) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        write!(p, " {} ", Attribute::str(&class))?;
        p.value(self.ptr)?;
        p.write_str(", ")?;
        p.value(self.value)?;
        p.write_str(&access)?;
        write!(p, " : {}", self.value_ty)?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for StoreOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let class = class_and_pointer(p)?;
        let ptr = p.value()?;
        p.expect(",")?;
        let value = p.value()?;
        let (memory_access, alignment) = memory_access(p)?;
        p.expect(":")?;
        let value_ty = p.ty()?;
        let attrs = p.opt_dict()?;
        let ptr_ty = crate::dialects::spirv_types::SpirvType::ptr(value_ty.clone(), &class);
        let op = StoreOp { ptr, value, memory_access, alignment, ptr_ty, value_ty, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// ` bind(0, 1)` and ` built_in("..")` of the attributes, then the rest of them
fn write_decorations(p: &mut Printer<'_, '_>, attrs: &[crate::common::NamedAttr<'_>], elide: &[&str]) -> fmt::Result {
    let get = |n: &str| attrs.iter().find(|a| a.name == n).and_then(|a| a.value.as_ref());
    let mut elided: Vec<&str> = elide.to_vec();
    if let (Some(Attribute::Int { lit: set, .. }), Some(Attribute::Int { lit: b, .. })) = (get("descriptor_set"), get("binding")) {
        write!(p, " bind({set}, {b})")?;
        elided.extend(["descriptor_set", "binding"]);
    }
    if let Some(b @ Attribute::Str { .. }) = get("built_in")
        && let Ok(text) = b.text()
    {
        write!(p, " built_in({})", Attribute::str(&text))?;
        elided.push("built_in");
    }
    p.attr_dict("", attrs, &elided)
}

/// `bind(0, 1)` or `built_in("..")`, then an attribute dictionary
fn decorations<'a>(p: &mut Parser<'a, '_>) -> R<Vec<crate::common::NamedAttr<'a>>> {
    let mut attrs = Vec::new();
    if p.eat_kw("bind") {
        p.expect("(")?;
        let set = i32(p.attr()?);
        p.expect(",")?;
        let b = i32(p.attr()?);
        p.expect(")")?;
        attrs.push(crate::common::NamedAttr { name: "descriptor_set".into(), value: Some(set) });
        attrs.push(crate::common::NamedAttr { name: "binding".into(), value: Some(b) });
    } else if p.eat_kw("built_in") {
        p.expect("(")?;
        let b = p.attr()?;
        p.expect(")")?;
        attrs.push(crate::common::NamedAttr { name: "built_in".into(), value: Some(b) });
    }
    attrs.extend(p.opt_dict()?);
    Ok(attrs)
}

/// `spirv.Variable init(%v) bind(0, 1) {..} : !spirv.ptr<f32, Function>`
#[mlir::op("spirv.Variable", custom, results(pointer))]
pub struct VariableOp<'a> {
    #[slot(initializer_ty)]
    pub initializer: Vec<crate::ValueId>,
    #[attr(dialect = "spirv.storage_class")]
    pub storage_class: Attribute<'a>,
    pub initializer_ty: Vec<crate::Type<'a>>,
    pub pointer: crate::Type<'a>,
}

impl crate::common::Print for VariableOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Some((class, pointee)) = pointer(&self.pointer) else { return self.print_generic(p) };
        let stored = matches!(&self.storage_class, Attribute::Extended { ext, .. } if ext.inner() == Some(&*class));
        if !stored || self.initializer.len() > 1 || self.initializer_ty.iter().any(|t| *t != pointee) || self.attrs.iter().any(|a| a.name == "storage_class") {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        if let [init] = self.initializer.as_slice() {
            p.write_str(" init(")?;
            p.value(*init)?;
            p.write_char(')')?;
        }
        write_decorations(p, &self.attrs, &[])?;
        write!(p, " : {}", self.pointer)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for VariableOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let mut initializer = Vec::new();
        if p.eat_kw("init") {
            p.expect("(")?;
            initializer.push(p.value()?);
            p.expect(")")?;
        }
        let attrs = decorations(p)?;
        p.expect(":")?;
        let pointer_ty = p.ty()?;
        let Some((class, pointee)) = pointer(&pointer_ty) else { return p.err("expected spirv.ptr type") };
        let initializer_ty = if initializer.is_empty() { Vec::new() } else { alloc::vec![pointee] };
        let storage_class = Attribute::dialect_with("spirv.storage_class", &class);
        let op = VariableOp { initializer, storage_class, initializer_ty, pointer: pointer_ty, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// The type of what `indices` pick out of `t`, nothing where they pick nothing
fn element_at<'t>(t: &crate::Type<'t>, indices: &Attribute<'_>) -> Option<crate::Type<'static>> {
    use crate::dialects::spirv_types::SpirvType;
    // at least one index, each within its composite (as the C++ checks)
    let Attribute::Array(xs) = indices else { return None };
    if xs.is_empty() {
        return None;
    }
    let mut t: crate::Type<'static> = t.owned();
    for x in xs {
        let Attribute::Int { lit, .. } = x else { return None };
        let i: usize = lit.parse().ok()?;
        t = match &t {
            crate::Type::Shaped(s) if s.kind == crate::common::ShapedKind::Vector => {
                let within = match s.shape.as_deref() {
                    Some([crate::common::Dim::Static(n), ..]) => (i as u64) < *n as u64,
                    _ => true,
                };
                within.then(|| (*s.elem).clone())?
            }
            _ => match SpirvType::try_from(&t).ok()? {
                SpirvType::Struct { members: Some(ms), .. } => ms.into_iter().nth(i)?.ty,
                SpirvType::Array { len, .. } if i >= len as usize => return None,
                SpirvType::Matrix { cols, .. } if i >= cols as usize => return None,
                st => st.element()?.owned(),
            },
        };
    }
    Some(t)
}

/// `spirv.CompositeExtract %v[0 : i32] : vector<4xf32>`
#[mlir::op("spirv.CompositeExtract", custom, results(component), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, UsableInSpecConstantOp), effects())]
pub struct CompositeExtractOp<'a> {
    #[slot(composite_ty)]
    pub composite: crate::ValueId,
    pub indices: Attribute<'a>,
    pub composite_ty: crate::Type<'a>,
    pub component: crate::Type<'a>,
}

impl crate::common::Print for CompositeExtractOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        if !self.attrs.is_empty() || element_at(&self.composite_ty, &self.indices).as_ref() != Some(&self.component) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.composite)?;
        write!(p, "{} : {}", self.indices, self.composite_ty)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for CompositeExtractOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let composite = p.value()?;
        let indices = p.attr()?;
        p.expect(":")?;
        let composite_ty = p.ty()?;
        let Some(component) = element_at(&composite_ty, &indices) else { return p.err("indices pick no element of the composite type") };
        let op = CompositeExtractOp { composite, indices, composite_ty, component, attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `spirv.CompositeInsert %x, %v[0 : i32] : f32 into vector<4xf32>`
#[mlir::op("spirv.CompositeInsert", custom, results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, UsableInSpecConstantOp), effects())]
pub struct CompositeInsertOp<'a> {
    #[slot(object_ty)]
    pub object: crate::ValueId,
    #[slot(composite_ty)]
    pub composite: crate::ValueId,
    pub indices: Attribute<'a>,
    pub object_ty: crate::Type<'a>,
    pub composite_ty: crate::Type<'a>,
    pub result: crate::Type<'a>,
}

impl crate::common::Print for CompositeInsertOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        if !self.attrs.is_empty() || self.result != self.composite_ty {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.object)?;
        p.write_str(", ")?;
        p.value(self.composite)?;
        write!(p, "{} : {} into {}", self.indices, self.object_ty, self.composite_ty)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for CompositeInsertOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let object = p.value()?;
        p.expect(",")?;
        let composite = p.value()?;
        let indices = p.attr()?;
        p.expect(":")?;
        let object_ty = p.ty()?;
        p.expect_lit("into")?;
        let composite_ty = p.ty()?;
        let op = CompositeInsertOp { object, composite, indices, object_ty, result: composite_ty.clone(), composite_ty, attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `spirv.SpecConstantComposite @sym (@a, @b) : !spirv.array<2 x i32>`
#[mlir::op("spirv.SpecConstantComposite", custom)]
pub struct SpecConstantCompositeOp<'a> {
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub sym_name: Attribute<'a>,
    pub constituents: Attribute<'a>,
}

impl crate::common::Print for SpecConstantCompositeOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Some(name), Attribute::Type(ty), Attribute::Array(parts)) = (symbol_text(&self.sym_name), &self.type_, &self.constituents) else { return self.print_generic(p) };
        if !self.attrs.is_empty() || parts.is_empty() {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.sym_name(&name)?;
        write!(p, " ({}) : {ty}", crate::printer::Sep(parts, ", "))?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for SpecConstantCompositeOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let sym_name = Attribute::str(&p.sym_name()?);
        p.expect("(")?;
        let parts = p.list(")", Parser::attr)?;
        p.expect(":")?;
        let type_ = Attribute::Type(p.ty()?);
        let op = SpecConstantCompositeOp { type_, sym_name, constituents: Attribute::Array(parts), attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `spirv.EXT.SpecConstantCompositeReplicate @sym (@a) : !spirv.array<2 x i32>`
#[mlir::op("spirv.EXT.SpecConstantCompositeReplicate", custom)]
pub struct EXTSpecConstantCompositeReplicateOp<'a> {
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub sym_name: Attribute<'a>,
    pub constituent: Attribute<'a>,
}

impl crate::common::Print for EXTSpecConstantCompositeReplicateOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Some(name), Attribute::Type(ty), true) = (symbol_text(&self.sym_name), &self.type_, self.attrs.is_empty()) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.sym_name(&name)?;
        write!(p, " ({}) : {ty}", self.constituent)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for EXTSpecConstantCompositeReplicateOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let sym_name = Attribute::str(&p.sym_name()?);
        p.expect("(")?;
        p.ws();
        if !p.at(b'@') {
            return p.err("expected a symbol reference");
        }
        let constituent = p.attr()?;
        p.expect(")")?;
        p.expect(":")?;
        let type_ = Attribute::Type(p.ty()?);
        let op = EXTSpecConstantCompositeReplicateOp { type_, sym_name, constituent, attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `spirv.ARM.GraphEntryPoint @graph, @var1, @var2`
#[mlir::op("spirv.ARM.GraphEntryPoint", custom)]
pub struct GraphEntryPointARMOp<'a> {
    #[attr(name = "fn")]
    pub fn_: Attribute<'a>,
    pub interface: Attribute<'a>,
}

impl crate::common::Print for GraphEntryPointARMOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Attribute::Array(vars), true) = (&self.interface, self.attrs.is_empty()) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        write!(p, " {}", self.fn_)?;
        if !vars.is_empty() {
            write!(p, ", {}", crate::printer::Sep(vars, ", "))?;
        }
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for GraphEntryPointARMOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let fn_ = p.attr()?;
        let mut vars = Vec::new();
        while p.eat(",") {
            vars.push(p.attr()?);
        }
        let op = GraphEntryPointARMOp { fn_, interface: Attribute::Array(vars), attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// The case of an enum attribute of `name`: `#spirv.execution_model<GLCompute>`
fn case_in<'s>(a: &'s Attribute<'_>, name: &str) -> Option<&'s str> {
    match a {
        Attribute::Extended { ext, .. } if ext.name == name => ext.inner(),
        _ => None,
    }
}

/// `spirv.EntryPoint "GLCompute" @fn, @var1, @var2`
#[mlir::op("spirv.EntryPoint", custom)]
pub struct EntryPointOp<'a> {
    #[attr(dialect = "spirv.execution_model")]
    pub execution_model: Attribute<'a>,
    #[attr(name = "fn")]
    pub fn_: Attribute<'a>,
    pub interface: Attribute<'a>,
}

impl crate::common::Print for EntryPointOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Some(model), Attribute::Array(vars)) = (case_in(&self.execution_model, "spirv.execution_model"), &self.interface) else { return self.print_generic(p) };
        if !self.attrs.is_empty() {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        write!(p, " {} {}", Attribute::str(model), self.fn_)?;
        if !vars.is_empty() {
            write!(p, ", {}", crate::printer::Sep(vars, ", "))?;
        }
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for EntryPointOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let model = p.string()?;
        let fn_ = p.attr()?;
        let mut vars = Vec::new();
        while p.eat(",") {
            vars.push(p.attr()?);
        }
        let execution_model = Attribute::dialect_with("spirv.execution_model", model);
        let op = EntryPointOp { execution_model, fn_, interface: Attribute::Array(vars), attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `spirv.ExecutionMode @fn "LocalSize", 32, 1, 1`
#[mlir::op("spirv.ExecutionMode", custom)]
pub struct ExecutionModeOp<'a> {
    #[attr(name = "fn")]
    pub fn_: Attribute<'a>,
    #[attr(dialect = "spirv.execution_mode")]
    pub execution_mode: Attribute<'a>,
    pub values: Attribute<'a>,
}

impl crate::common::Print for ExecutionModeOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Some(mode), Attribute::Array(values)) = (case_in(&self.execution_mode, "spirv.execution_mode"), &self.values) else { return self.print_generic(p) };
        let ints: Option<Vec<&str>> = values.iter().map(|v| if let Attribute::Int { lit, .. } = v { Some(&**lit) } else { None }).collect();
        let (Some(ints), true) = (ints, self.attrs.is_empty()) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        write!(p, " {} {}", self.fn_, Attribute::str(mode))?;
        if !ints.is_empty() {
            write!(p, ", {}", ints.join(", "))?;
        }
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for ExecutionModeOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let fn_ = p.attr()?;
        let mode = p.string()?;
        let mut values = Vec::new();
        while p.eat(",") {
            values.push(i32(p.attr()?));
        }
        let execution_mode = Attribute::dialect_with("spirv.execution_mode", mode);
        let op = ExecutionModeOp { fn_, execution_mode, values: Attribute::Array(values), attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// ` control(Unroll)` but for `None`, then ` -> types`, then the region with its terminators
fn write_structured(p: &mut Printer<'_, '_>, control: Option<&str>, results: &[crate::Type<'_>], body: crate::RegionId) -> fmt::Result {
    if let Some(c) = control.filter(|c| *c != "None") {
        write!(p, " control({c})")?;
    }
    if !results.is_empty() {
        write!(p, " -> {}", crate::printer::Sep(results, ", "))?;
    }
    p.write_char(' ')?;
    p.region(body, false)
}

/// The control (`None` where it is left out), the result types and the region
fn structured<'a>(p: &mut Parser<'a, '_>, control: &str) -> R<(Attribute<'a>, Vec<crate::Type<'a>>, crate::RegionId)> {
    let case = if p.eat_kw("control") {
        p.expect("(")?;
        let c = p.ident()?;
        p.expect(")")?;
        c
    } else {
        "None"
    };
    let results = if p.eat("->") { hand::types(p)? } else { Vec::new() };
    let body = p.region()?;
    Ok((Attribute::dialect_with(control, case), results, body))
}

/// `spirv.mlir.loop control(Unroll) -> i32 { .. }`
#[mlir::op("spirv.mlir.loop", custom, results(results))]
pub struct LoopOp<'a> {
    #[attr(dialect = "spirv.loop_control")]
    pub loop_control: Attribute<'a>,
    pub body: crate::RegionId,
    pub results: Vec<crate::Type<'a>>,
}

impl crate::common::Print for LoopOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Some(control) = case_in(&self.loop_control, "spirv.loop_control") else { return self.print_generic(p) };
        if !self.attrs.is_empty() || control.contains('|') || p.entry_args(self.body).is_some_and(|a| !a.is_empty()) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        write_structured(p, Some(control), &self.results, self.body)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for LoopOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let (loop_control, results, body) = structured(p, "spirv.loop_control")?;
        let op = LoopOp { loop_control, body, results, attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `spirv.mlir.selection control(Flatten) -> i32 { .. }`
#[mlir::op("spirv.mlir.selection", custom, results(results))]
pub struct SelectionOp<'a> {
    #[attr(dialect = "spirv.selection_control")]
    pub selection_control: Attribute<'a>,
    pub body: crate::RegionId,
    pub results: Vec<crate::Type<'a>>,
}

impl crate::common::Print for SelectionOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Some(control) = case_in(&self.selection_control, "spirv.selection_control") else { return self.print_generic(p) };
        if !self.attrs.is_empty() || control.contains('|') || p.entry_args(self.body).is_some_and(|a| !a.is_empty()) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        write_structured(p, Some(control), &self.results, self.body)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for SelectionOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let (selection_control, results, body) = structured(p, "spirv.selection_control")?;
        let op = SelectionOp { selection_control, body, results, attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `^bb1(%x, %y : i32, f32)`, or `^bb1` for no operands
fn write_successor(p: &mut Printer<'_, '_>, b: crate::BlockId, operands: &[crate::ValueId], types: &[crate::Type<'_>]) -> fmt::Result {
    p.successor(b)?;
    if !operands.is_empty() {
        p.write_char('(')?;
        p.values(operands, ", ")?;
        write!(p, " : {})", crate::printer::Sep(types, ", "))?;
    }
    Ok(())
}

fn successor<'a>(p: &mut Parser<'a, '_>) -> R<(crate::BlockId, Vec<crate::ValueId>, Vec<crate::Type<'a>>)> {
    let b = p.successor()?;
    if !p.eat("(") {
        return Ok((b, Vec::new(), Vec::new()));
    }
    let vs = hand::values(p)?;
    p.expect(":")?;
    let ts = hand::types(p)?;
    p.expect(")")?;
    if vs.len() != ts.len() {
        return p.err("as many types as operands");
    }
    Ok((b, vs, ts))
}

/// `spirv.BranchConditional %c [1, 2], ^bb1(%x : i32), ^bb2`
#[mlir::op("spirv.BranchConditional", custom, traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, IsTerminator), effects())]
pub struct BranchConditionalOp<'a> {
    #[slot(condition_ty)]
    pub condition: crate::ValueId,
    #[slot(true_target_operands_ty, name = "trueTargetOperands")]
    pub true_target_operands: Vec<crate::ValueId>,
    #[slot(false_target_operands_ty, name = "falseTargetOperands")]
    pub false_target_operands: Vec<crate::ValueId>,
    pub branch_weights: Option<Attribute<'a>>,
    #[successor(name = "trueTarget")]
    pub true_target: crate::BlockId,
    #[successor(name = "falseTarget")]
    pub false_target: crate::BlockId,
    #[dtype(is = i1)]
    pub condition_ty: crate::Type<'a>,
    pub true_target_operands_ty: Vec<crate::Type<'a>>,
    pub false_target_operands_ty: Vec<crate::Type<'a>>,
}

impl crate::common::Print for BranchConditionalOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let weights: Option<Option<Vec<&str>>> = match &self.branch_weights {
            None => Some(None),
            Some(Attribute::Array(ws)) => ws.iter().map(|w| if let Attribute::Int { lit, .. } = w { Some(&**lit) } else { None }).collect::<Option<Vec<_>>>().map(Some),
            Some(_) => None,
        };
        let (Some(weights), true) = (weights, self.attrs.is_empty()) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.condition)?;
        if let Some(ws) = weights {
            write!(p, " [{}]", ws.join(", "))?;
        }
        p.write_str(", ")?;
        write_successor(p, self.true_target, &self.true_target_operands, &self.true_target_operands_ty)?;
        p.write_str(", ")?;
        write_successor(p, self.false_target, &self.false_target_operands, &self.false_target_operands_ty)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for BranchConditionalOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let condition = p.value()?;
        let mut branch_weights = None;
        if p.eat("[") {
            let t = i32(p.attr()?);
            p.expect(",")?;
            let f = i32(p.attr()?);
            p.expect("]")?;
            branch_weights = Some(Attribute::Array(alloc::vec![t, f]));
        }
        p.expect(",")?;
        let (true_target, true_target_operands, true_target_operands_ty) = successor(p)?;
        p.expect(",")?;
        let (false_target, false_target_operands, false_target_operands_ty) = successor(p)?;
        let op = BranchConditionalOp {
            condition,
            true_target_operands,
            false_target_operands,
            branch_weights,
            true_target,
            false_target,
            condition_ty: crate::Type::I1,
            true_target_operands_ty,
            false_target_operands_ty,
            attrs: Vec::new(),
            loc: p.opt_loc()?,
        };
        Self::owned(op, p)
    }
}

/// The ops of two results in a struct (`parseArithmeticExtendedBinaryOp`, SPIRVOps.cpp)
const EXTENDED: [&str; 4] = ["spirv.IAddCarry", "spirv.ISubBorrow", "spirv.SMulExtended", "spirv.UMulExtended"];

/// The text of the first member of `!spirv.struct<(t, u)>`, of two members
fn first_member(t: &crate::common::Type<'_>) -> Option<alloc::string::String> {
    let crate::common::Type::Extended(e) = t else { return None };
    if e.name != "spirv.struct" {
        return None;
    }
    let inner = e.inner()?.trim().strip_prefix('(')?;
    let (mut depth, mut first, mut members) = (0i32, None, 1);
    for (i, c) in inner.char_indices() {
        match c {
            '<' | '(' | '[' | '{' => depth += 1,
            '>' | ']' | '}' if depth > 0 => depth -= 1,
            ')' if depth > 0 => depth -= 1,
            ',' | ')' if depth == 0 => {
                first.get_or_insert(i);
                if c == ')' {
                    break;
                }
                members += 1;
            }
            _ => {}
        }
    }
    let first = first?;
    (members == 2).then(|| inner[..first].trim().into())
}

/// `spirv.IAddCarry {attrs} %a, %b : !spirv.struct<(t, t)>`: both operands the first member's type
fn parse_extended<'a, const K: usize>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
    let name = EXTENDED[K];
    let dict = p.opt_dict()?;
    let operands = hand::values(p)?;
    p.expect(":")?;
    let result = p.ty()?;
    let Some(member) = first_member(&result) else { return p.err("expected spirv.struct type with two members") };
    let member = match Parser::read(&member, |q| q.ty()) {
        Ok(t) => t.owned(),
        Err(e) => return p.err(alloc::format!("{e:?}")),
    };
    let inputs = operands.iter().map(|_| member.clone()).collect();
    let (properties, attributes) = split(p, name, Vec::new(), dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: Str::Borrowed(name), operands, properties, attributes, ty: crate::common::FunctionType { inputs, results: alloc::vec![result] }, loc, ..Operation::default() })
}

fn print_extended(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
    let [result] = op.ty.results.as_slice() else { return None };
    let member = first_member(result)?;
    if op.ty.inputs.iter().any(|t| alloc::format!("{t}") != member) {
        return None;
    }
    let attrs = visible(op, &[]);
    Some((|| {
        p.op_name(&op.name)?;
        p.write_char(' ')?;
        if !attrs.is_empty() {
            p.attr_dict("", &attrs, &[])?;
        }
        p.values(&op.operands, ", ")?;
        write!(p, " : {result}")?;
        p.loc(&op.loc)
    })())
}

/// `!spirv.ptr<pointee, class>`
fn pointer_to<'a>(pointee: &crate::Type<'_>, class: &str) -> Option<crate::Type<'a>> {
    Parser::read(&alloc::format!("!spirv.ptr<{pointee}, {class}>"), |q| q.ty()).ok().map(|t| t.owned())
}

/// `spirv.CopyMemory  "Function" %t,  "Function" %s ["Volatile"],  ["Aligned", 4] : f32`
/// (MemoryOps.cpp), MLIR's spacing kept
#[mlir::op("spirv.CopyMemory", custom)]
pub struct CopyMemoryOp<'a> {
    #[slot(target_ty)]
    pub target: crate::ValueId,
    #[slot(source_ty)]
    pub source: crate::ValueId,
    #[attr(dialect = "spirv.memory_access")]
    pub memory_access: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub alignment: Option<Attribute<'a>>,
    #[attr(dialect = "spirv.memory_access")]
    pub source_memory_access: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub source_alignment: Option<Attribute<'a>>,
    pub target_ty: crate::Type<'a>,
    pub source_ty: crate::Type<'a>,
}

impl crate::common::Print for CopyMemoryOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Some((target_class, pointee)), Some((source_class, _))) = (pointer(&self.target_ty), pointer(&self.source_ty)) else { return self.print_generic(p) };
        let Some(first) = memory_access_text(&self.memory_access, &self.alignment) else { return self.print_generic(p) };
        // (MLIR prints the target's where the source has none, which reads back as the
        // source's: the source's own here, the text read back the op)
        let Some(second) = memory_access_text(&self.source_memory_access, &self.source_alignment) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        write!(p, "  \"{target_class}\" ")?;
        p.value(self.target)?;
        write!(p, ",  \"{source_class}\" ")?;
        p.value(self.source)?;
        write!(p, "{first}, {second}")?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {pointee}")
    }
}

impl crate::common::Parse for CopyMemoryOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let target_class = p.string()?;
        let target = p.value()?;
        p.expect(",")?;
        let source_class = p.string()?;
        let source = p.value()?;
        let read = memory_access;
        let (memory_access, alignment) = read(p)?;
        let (source_memory_access, source_alignment) = if p.eat(",") { read(p)? } else { (None, None) };
        let mut attrs = p.opt_dict()?;
        p.expect(":")?;
        let pointee = p.ty()?;
        attrs.extend(p.opt_dict()?);
        let (Some(target_ty), Some(source_ty)) = (pointer_to(&pointee, &target_class), pointer_to(&pointee, &source_class)) else { return p.err("no pointer of the storage class") };
        let op = CopyMemoryOp { target, source, memory_access, alignment, source_memory_access, source_alignment, target_ty, source_ty, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `spirv.ExecutionModeId @fn "LocalSizeId" @x, @y, @z` (SPIRVOps.cpp): the values symbols
#[mlir::op("spirv.ExecutionModeId", custom)]
pub struct ExecutionModeIdOp<'a> {
    #[attr(name = "fn")]
    pub fn_: Attribute<'a>,
    #[attr(dialect = "spirv.execution_mode")]
    pub execution_mode: Attribute<'a>,
    pub values: Attribute<'a>,
}

impl crate::common::Print for ExecutionModeIdOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Some(mode), Attribute::Array(values)) = (case_in(&self.execution_mode, "spirv.execution_mode"), &self.values) else { return self.print_generic(p) };
        if !self.attrs.is_empty() || !values.iter().all(|v| matches!(v, Attribute::SymbolRef(s) if s.len() == 1)) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        write!(p, " {} {} ", self.fn_, Attribute::str(mode))?;
        for (i, v) in values.iter().enumerate() {
            write!(p, "{}{v}", if i > 0 { ", " } else { "" })?;
        }
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for ExecutionModeIdOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let fn_ = p.attr()?;
        let mode = p.string()?;
        let mut values = Vec::new();
        loop {
            let v = p.attr()?;
            if !matches!(&v, Attribute::SymbolRef(s) if s.len() == 1) {
                return p.err("invalid kind of attribute specified");
            }
            values.push(v);
            if !p.eat(",") {
                break;
            }
        }
        let execution_mode = Attribute::dialect_with("spirv.execution_mode", mode);
        let op = ExecutionModeIdOp { fn_, execution_mode, values: Attribute::Array(values), attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
