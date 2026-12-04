use crate::common::{Attribute, Extended, NamedAttr, Op, Operation, Parse, Print, Str, Type};
use crate::{RegionId, ValueId};
use crate::printer::{Printer, Sep};
use crate::mlir;
use crate::parser::{Parser, R};
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::{self, Write};

#[mlir::op("linalg.generic", custom, results(result_tensors), traits(AttrSizedOperandSegments, ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock, SingleBlockImplicitTerminator = Yield), effects(custom))]
pub struct Generic<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    pub indexing_maps: Attribute<'a>,
    pub iterator_types: Attribute<'a>,
    pub doc: Option<Attribute<'a>>,
    pub library_call: Option<Attribute<'a>>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub result_tensors: Vec<Type<'a>>,
}

impl<'a> Generic<'a> {
    fn iterator_names(types: &Attribute<'_>) -> Option<Vec<String>> {
        let Attribute::Array(xs) = types else { return None };
        xs.iter()
            .map(|x| match x {
                Attribute::Extended { ext, .. } if let Extended { name, body: Some(b), .. } = &**ext && name == "linalg.iterator_type" => {
                    b.strip_prefix('<').and_then(|b| b.strip_suffix('>')).map(String::from)
                }
                _ => None,
            })
            .collect()
    }

    fn iterator_types(names: &Attribute<'a>) -> Option<Attribute<'a>> {
        let Attribute::Array(xs) = names else { return None };
        let types = xs.iter().map(|x| match x {
            Attribute::Str { lit, ty: None } => Some(Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Borrowed("linalg.iterator_type"), body: Some(Str::Owned(alloc::format!("<{lit}>"))), params: Vec::new() }), ty: None }),
            _ => None,
        });
        types.collect::<Option<_>>().map(Attribute::Array)
    }

    fn operands(p: &mut Parser<'a, '_>) -> R<(Vec<ValueId>, Vec<Type<'a>>)> {
        p.expect("(")?;
        let mut values = alloc::vec![p.value()?];
        while p.eat(",") {
            values.push(p.value()?);
        }
        p.expect(":")?;
        let types = p.list(")", |p| p.ty())?;
        Ok((values, types))
    }
}

impl Print for Generic<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Some(names) = Self::iterator_names(&self.iterator_types) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_str(" {")?;
        if let Some(d) = &self.doc {
            write!(p, "doc = {d}, ")?;
        }
        write!(p, "indexing_maps = {}, iterator_types = [", self.indexing_maps)?;
        for (i, n) in names.iter().enumerate() {
            write!(p, "{}\"{n}\"", if i > 0 { ", " } else { "" })?;
        }
        p.write_char(']')?;
        if let Some(l) = &self.library_call {
            write!(p, ", library_call = {l}")?;
        }
        p.write_char('}')?;
        if !self.inputs.is_empty() {
            operands(p, "ins", &self.inputs, &self.inputs_ty)?;
        }
        if !self.outputs.is_empty() {
            operands(p, "outs", &self.outputs, &self.outputs_ty)?;
        }
        p.attr_dict("attrs =  ", &self.attrs, &[])?;
        if !p.region_empty(self.region) {
            p.write_char(' ')?;
            p.region(self.region, true)?;
        }
        match &self.result_tensors[..] {
            [] => {}
            [t] => write!(p, " -> {t}")?,
            ts => write!(p, " -> ({})", Sep(ts, ", "))?,
        }
        p.loc(&self.loc)
    }
}

impl Parse for Generic<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let (mut indexing_maps, mut iterator_types, mut doc, mut library_call, mut attrs) = (None, None, None, None, Vec::new());
        for a in p.dict_or_alias()? {
            match (&*a.name, a.value) {
                ("indexing_maps", Some(v)) => indexing_maps = Some(v),
                ("iterator_types", Some(v)) => iterator_types = Generic::iterator_types(&v),
                ("doc", Some(v)) => doc = Some(v),
                ("library_call", Some(v)) => library_call = Some(v),
                (name, value) => attrs.push(NamedAttr { name: Str::Owned(String::from(name)), value }),
            }
        }
        let (Some(indexing_maps), Some(iterator_types)) = (indexing_maps, iterator_types) else {
            return p.err("linalg.generic: indexing_maps and iterator_types (strings)");
        };
        attrs.extend(p.opt_dict()?);
        let (inputs, inputs_ty) = if p.eat_kw("ins") { Generic::operands(p)? } else { (Vec::new(), Vec::new()) };
        let (outputs, outputs_ty) = if p.eat_kw("outs") { Generic::operands(p)? } else { (Vec::new(), Vec::new()) };
        if p.eat_kw("attrs") {
            p.expect("=")?;
            attrs.extend(p.opt_dict()?);
        }
        let region = p.region()?;
        let result_tensors = if p.eat("->") { p.results_ty()? } else { Vec::new() };
        let op = Generic { inputs, outputs, indexing_maps, iterator_types, doc, library_call, region, inputs_ty, outputs_ty, result_tensors, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

#[mlir::op("linalg.yield", custom, traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, ReturnLike), effects())]
pub struct Yield<'a> {
    #[slot(values_ty)]
    pub values: Vec<ValueId>,
    pub values_ty: Vec<Type<'a>>,
}

impl Print for Yield<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        if !self.values.is_empty() {
            let ids = p.ids();
            write!(p, " {}", ids.vs(&self.values, ", "))?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        if !self.values.is_empty() {
            write!(p, " : {}", Sep(&self.values_ty, ", "))?;
        }
        p.loc(&self.loc)
    }
}

impl Parse for Yield<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let mut values = Vec::new();
        if p.at(b'%') {
            values.push(p.value()?);
            while p.eat(",") {
                values.push(p.value()?);
            }
        }
        let attrs = p.opt_dict()?;
        let values_ty = if values.is_empty() { Vec::new() } else {
            p.expect(":")?;
            let mut ts = alloc::vec![p.ty()?];
            while p.eat(",") {
                ts.push(p.ty()?);
            }
            ts
        };
        let op = Yield { values, values_ty, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

pub enum Scalar<'s> {
    Arg(usize),
    Const(&'s str),
    Index(i64),
    Unary(&'s str, &'s Scalar<'s>),
    Binary(&'s str, &'s Scalar<'s>, &'s Scalar<'s>),
    Ternary(&'s str, &'s Scalar<'s>, &'s Scalar<'s>, &'s Scalar<'s>),
    Cast(Cast<'s>, Ty<'s>, &'s Scalar<'s>),
}

pub enum Cast<'s> {
    Signed,
    Unsigned,
    Attr(&'s str),
}

pub enum Ty<'s> {
    Arg(usize),
    Named(&'s str),
}

type Typed<'a> = (ValueId, Type<'a>);

struct RegionBuilder<'o, 'a> {
    opt: &'o crate::MlirOpt,
    ir: &'o mut crate::Ir<'a>,
    seg: u32,
    attrs: &'o [NamedAttr<'a>],
    fns: &'o [(&'o str, &'o str)],
    args: Vec<Typed<'a>>,
    ops: Vec<Operation<'a>>,
}

impl<'o, 'a> RegionBuilder<'o, 'a> {
    fn new(p: &'o mut Parser<'a, '_>, attrs: &'o [NamedAttr<'a>], fns: &'o [(&'o str, &'o str)], operands: &[Type<'a>]) -> Self {
        let opt = p.opt();
        let (ir, seg) = p.ir_mut();
        let elem = |t: &Type<'a>| match t {
            Type::Shaped(s) if matches!(s.kind, crate::common::ShapedKind::MemRef | crate::common::ShapedKind::Tensor) => (*s.elem).clone(),
            t => t.clone(),
        };
        let args = operands.iter().enumerate().map(|(i, t)| (Self::named(ir, seg, alloc::format!("__a{i}")), elem(t))).collect();
        RegionBuilder { opt, ir, seg, attrs, fns, args, ops: Vec::new() }
    }

    /// A new value named `name`
    fn named(ir: &mut crate::Ir<'a>, seg: u32, name: String) -> ValueId {
        let v = ir.value(seg);
        let head = ir.names.head(seg, name);
        ir.names.name(v, Some(crate::Name { head, index: None }));
        v
    }

    fn emit(&mut self, name: &str, operands: &[&Typed<'a>], result: Option<Type<'a>>, given: Vec<NamedAttr<'a>>) -> Typed<'a> {
        let inherent = self.opt.op_info(name).map_or(&[][..], |i| i.inherent);
        let (props, mut attributes): (Vec<_>, Vec<_>) = given.into_iter().partition(|a| inherent.contains(&&*a.name));
        let mut all: Vec<NamedAttr<'a>> = self.opt.defaults(name).into_iter().filter(|d| !props.iter().any(|p| p.name == d.name)).collect();
        all.extend(props);
        all.sort_by(|x, y| x.name.cmp(&y.name));
        attributes.sort_by(|x, y| x.name.cmp(&y.name));
        let v = Self::named(self.ir, self.seg, alloc::format!("__v{}", self.ops.len()));
        self.ops.push(Operation {
            results: result.iter().map(|_| v).collect(),
            name: Str::Owned(String::from(name)),
            operands: operands.iter().map(|o| o.0).collect(),
            properties: (!all.is_empty()).then_some(Attribute::Dict(all)),
            attributes,
            ty: crate::common::FunctionType { inputs: operands.iter().map(|o| o.1.clone()).collect(), results: result.iter().cloned().collect() },
            ..Operation::default()
        });
        (v, result.unwrap_or(Type::NoneType))
    }

    #[inline]
    fn float(t: &Type<'_>) -> bool {
        matches!(t, Type::Float(_))
    }

    #[inline]
    fn integer(t: &Type<'_>) -> bool {
        matches!(t, Type::Integer { .. })
    }

    fn cast(&mut self, v: Typed<'a>, to: &Type<'a>, unsigned: bool) -> Typed<'a> {
        let from = v.1.clone();
        if from == *to {
            return v;
        }
        let width = |t: &Type<'_>| t.bit_width().unwrap_or(0);
        if let Type::Complex(te) = to {
            return self.to_complex(v, te, unsigned);
        }
        let op = match (&from, to) {
            (f, Type::Integer { .. }) if Self::float(f) => if unsigned { "arith.fptoui" } else { "arith.fptosi" },
            (Type::Index, Type::Integer { .. }) => "arith.index_cast",
            (f, t) if Self::integer(f) && Self::integer(t) && width(t) > width(f) => if unsigned { "arith.extui" } else { "arith.extsi" },
            (f, t) if Self::integer(f) && Self::integer(t) && width(t) < width(f) => "arith.trunci",
            (f, t) if Self::integer(f) && Self::float(t) => if unsigned { "arith.uitofp" } else { "arith.sitofp" },
            (f, t) if Self::float(f) && Self::float(t) && width(t) > width(f) => "arith.extf",
            (f, t) if Self::float(f) && Self::float(t) && width(t) < width(f) => "arith.truncf",
            _ => return v,
        };
        self.emit(op, &[&v], Some(to.clone()), Vec::new())
    }

    fn to_complex(&mut self, v: Typed<'a>, te: &Type<'a>, unsigned: bool) -> Typed<'a> {
        let to = Type::Complex(alloc::boxed::Box::new(te.clone()));
        let width = |t: &Type<'_>| t.bit_width().unwrap_or(0);
        match v.1.clone() {
            Type::Complex(fe) if Self::float(&fe) && Self::float(te) => {
                let re = self.emit("complex.re", &[&v], Some((*fe).clone()), Vec::new());
                let im = self.emit("complex.im", &[&v], Some((*fe).clone()), Vec::new());
                let op = if width(te) < width(&fe) { "arith.truncf" } else { "arith.extf" };
                let re = self.emit(op, &[&re], Some(te.clone()), Vec::new());
                let im = self.emit(op, &[&im], Some(te.clone()), Vec::new());
                self.emit("complex.create", &[&re, &im], Some(to), Vec::new())
            }
            t if Self::float(&t) || Self::integer(&t) => {
                let mut from = v;
                if Self::integer(&t) {
                    from = self.emit(if unsigned { "arith.uitofp" } else { "arith.sitofp" }, &[&from], Some(te.clone()), Vec::new());
                } else if width(&t) < width(te) {
                    from = self.emit("arith.extf", &[&from], Some(te.clone()), Vec::new());
                } else if width(&t) > width(te) {
                    from = self.emit("arith.truncf", &[&from], Some(te.clone()), Vec::new());
                }
                let zero = Attribute::Float { lit: Str::Borrowed("0.000000e+00"), ty: Some(te.clone()) };
                let zero = self.emit("arith.constant", &[], Some(te.clone()), alloc::vec![NamedAttr { name: Str::Borrowed("value"), value: Some(zero) }]);
                self.emit("complex.create", &[&from, &zero], Some(to), Vec::new())
            }
            _ => v,
        }
    }

    fn unary(&mut self, f: &str, a: Typed<'a>) -> Option<Typed<'a>> {
        if !Self::float(&a.1) {
            return None;
        }
        let ty = a.1.clone();
        let name = match f {
            "exp" => "math.exp",
            "log" => "math.log",
            "abs" => "math.absf",
            "ceil" => "math.ceil",
            "floor" => "math.floor",
            "negf" => "arith.negf",
            "round" => "math.round",
            "sqrt" => "math.sqrt",
            "rsqrt" => "math.rsqrt",
            "tanh" => "math.tanh",
            "erf" => "math.erf",
            "sin" => "math.sin",
            "cos" => "math.cos",
            "tan" => "math.tan",
            "acos" => "math.acos",
            "acosh" => "math.acosh",
            "asin" => "math.asin",
            "asinh" => "math.asinh",
            "atan" => "math.atan",
            "atanh" => "math.atanh",
            "log10" => "math.log10",
            "log1p" => "math.log1p",
            "log2" => "math.log2",
            "square" => return Some(self.emit("arith.mulf", &[&a, &a], Some(ty), Vec::new())),
            "reciprocal" => {
                let one = Attribute::Float { lit: Str::Borrowed("1.000000e+00"), ty: Some(ty.clone()) };
                let one = self.emit("arith.constant", &[], Some(ty.clone()), alloc::vec![NamedAttr { name: Str::Borrowed("value"), value: Some(one) }]);
                return Some(self.emit("arith.divf", &[&one, &a], Some(ty), Vec::new()));
            }
            _ => return None,
        };
        Some(self.emit(name, &[&a], Some(ty), Vec::new()))
    }

    fn binary(&mut self, f: &str, a: Typed<'a>, b: Typed<'a>) -> Option<Typed<'a>> {
        let complex = matches!(a.1, Type::Complex(_)) && matches!(b.1, Type::Complex(_));
        if complex {
            let name = match f {
                "add" => "complex.add",
                "sub" => "complex.sub",
                "mul" => "complex.mul",
                "div" => "complex.div",
                _ => return None,
            };
            let ty = a.1.clone();
            return Some(self.emit(name, &[&a, &b], Some(ty), Vec::new()));
        }
        let (fp, int) = (Self::float(&a.1) && Self::float(&b.1), Self::integer(&a.1) && Self::integer(&b.1));
        let boolean = int && a.1 == Type::I1 && b.1 == Type::I1;
        let name = match (f, fp, int) {
            ("add", true, _) => "arith.addf",
            ("add", _, true) => if boolean { "arith.ori" } else { "arith.addi" },
            ("sub", true, _) => "arith.subf",
            ("sub", _, true) if !boolean => "arith.subi",
            ("mul", true, _) => "arith.mulf",
            ("mul", _, true) => if boolean { "arith.andi" } else { "arith.muli" },
            ("div", true, _) => "arith.divf",
            ("div", _, true) if !boolean => "arith.divsi",
            ("div_unsigned", _, true) if !boolean => "arith.divui",
            ("max_signed", true, _) => "arith.maximumf",
            ("max_signed", _, true) => "arith.maxsi",
            ("min_signed", true, _) => "arith.minimumf",
            ("min_signed", _, true) => "arith.minsi",
            ("max_unsigned", _, true) if !boolean => "arith.maxui",
            ("min_unsigned", _, true) if !boolean => "arith.minui",
            ("powf", true, _) => "math.powf",
            _ => return None,
        };
        let ty = a.1.clone();
        Some(self.emit(name, &[&a, &b], Some(ty), Vec::new()))
    }

    fn unsigned(&self, c: &Cast<'_>) -> bool {
        match c {
            Cast::Signed => false,
            Cast::Unsigned => true,
            Cast::Attr(name) => {
                let set = self.attrs.iter().find(|a| a.name == *name).and_then(|a| a.value.as_ref()).map(|v| alloc::format!("{v}"));
                let default = self.fns.iter().find(|(n, _)| n == name).map(|(_, d)| *d);
                set.as_deref().map_or(default == Some("cast_unsigned"), |s| s.contains("cast_unsigned"))
            }
        }
    }

    fn eval(&mut self, e: &Scalar<'_>) -> Option<Typed<'a>> {
        Some(match e {
            Scalar::Arg(i) => self.args.get(*i)?.clone(),
            Scalar::Const(text) => {
                let value = Attribute::try_from(*text).ok()?.owned();
                let ty = match &value {
                    Attribute::Int { ty: Some(t), .. } | Attribute::Float { ty: Some(t), .. } => t.clone(),
                    _ => return None,
                };
                self.emit("arith.constant", &[], Some(ty), alloc::vec![NamedAttr { name: Str::Borrowed("value"), value: Some(value) }])
            }
            Scalar::Index(d) => {
                let dim = Attribute::Int { lit: Str::Owned(alloc::format!("{d}")), ty: Some(Type::int(64)) };
                self.emit("linalg.index", &[], Some(Type::Index), alloc::vec![NamedAttr { name: Str::Borrowed("dim"), value: Some(dim) }])
            }
            Scalar::Unary(f, a) => {
                let a = self.eval(a)?;
                self.unary(f, a)?
            }
            Scalar::Binary(f, a, b) => {
                let (a, b) = (self.eval(a)?, self.eval(b)?);
                self.binary(f, a, b)?
            }
            Scalar::Ternary(_, c, a, b) => {
                let (c, a, b) = (self.eval(c)?, self.eval(a)?, self.eval(b)?);
                let ty = a.1.clone();
                self.emit("arith.select", &[&c, &a, &b], Some(ty), Vec::new())
            }
            Scalar::Cast(c, ty, a) => {
                let to = match ty {
                    Ty::Arg(i) => self.args.get(*i)?.1.clone(),
                    Ty::Named(n) => Type::try_from(*n).ok()?.owned(),
                };
                let unsigned = self.unsigned(c);
                let a = self.eval(a)?;
                self.cast(a, &to, unsigned)
            }
        })
    }

    fn region(mut self, yields: &[Scalar<'_>]) -> Option<RegionId> {
        let mut values = Vec::new();
        for y in yields {
            values.push(self.eval(y)?);
        }
        self.emit("linalg.yield", &values.iter().collect::<Vec<_>>(), None, Vec::new());
        Some(self.finish())
    }
}

pub struct Named<'a> {
    pub inputs: Vec<ValueId>,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs: Vec<ValueId>,
    pub outputs_ty: Vec<Type<'a>>,
    pub attrs: Vec<NamedAttr<'a>>,
    pub results: Vec<Type<'a>>,
}

impl<'a> Named<'a> {
    pub fn print(p: &mut Printer<'_, '_>, props: &[(&str, Option<&Attribute<'_>>)], attrs: &[NamedAttr<'_>], inputs: (&[ValueId], &[Type<'_>]), outputs: (&[ValueId], &[Type<'_>]), results: &[Type<'_>], elide: &[&str]) -> fmt::Result {
        let mut all: Vec<NamedAttr<'_>> = props.iter().filter_map(|(n, v)| v.map(|v| NamedAttr { name: Str::Borrowed(n), value: Some(v.clone()) })).collect();
        all.extend(attrs.iter().cloned());
        all.sort_by(|x, y| x.name.cmp(&y.name));
        let mut skip = alloc::vec!["operandSegmentSizes", "linalg.memoized_indexing_maps"];
        skip.extend_from_slice(elide);
        p.attr_dict("", &all, &skip)?;
        if !inputs.0.is_empty() {
            operands(p, "ins", inputs.0, inputs.1)?;
        }
        if !outputs.0.is_empty() {
            operands(p, "outs", outputs.0, outputs.1)?;
        }
        match results {
            [] => Ok(()),
            [t] => write!(p, " -> {t}"),
            ts => write!(p, " -> ({})", Sep(ts, ", ")),
        }
    }

    pub fn parse(p: &mut Parser<'a, '_>) -> R<Self> {
        let mut attrs = p.opt_dict()?;
        let (inputs, inputs_ty) = if p.eat_kw("ins") { Generic::operands(p)? } else { (Vec::new(), Vec::new()) };
        let (outputs, outputs_ty) = if p.eat_kw("outs") { Generic::operands(p)? } else { (Vec::new(), Vec::new()) };
        attrs.extend(p.opt_dict()?);
        let results = if p.eat("->") { p.results_ty()? } else { Vec::new() };
        Ok(Named { inputs, inputs_ty, outputs, outputs_ty, attrs, results })
    }

    #[inline]
    pub fn take(&mut self, name: &str) -> Option<Attribute<'a>> {
        let at = self.attrs.iter().position(|a| a.name == name)?;
        self.attrs.remove(at).value
    }

    #[inline]
    pub fn region(&self, p: &mut Parser<'a, '_>, props: &[NamedAttr<'a>], fns: &[(&str, &str)], yields: &[Scalar<'_>]) -> Option<RegionId> {
        let types: Vec<Type<'a>> = self.inputs_ty.iter().chain(&self.outputs_ty).cloned().collect();
        RegionBuilder::new(p, props, fns, &types).region(yields)
    }
}

macro_rules! named_ops {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])? { $($attr:ident = $aname:literal),* } [$(($fname:literal, $fdefault:literal)),*] [$($yield:expr),*];)*) => {
        #[inline]
        pub fn named_templates() -> Vec<crate::Template> {
            alloc::vec![$($ty::template()),*]
        }
        $(
        #[doc = concat!("`", $name, "`（OpDSL）。")]
        #[mlir::op($name, custom, results(result_tensors) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(inputs_ty)]
            pub inputs: Vec<ValueId>,
            #[slot(outputs_ty)]
            pub outputs: Vec<ValueId>,
            $(#[attr(name = $aname)]
            pub $attr: Option<Attribute<'a>>,)*
            pub region: RegionId,
            pub inputs_ty: Vec<Type<'a>>,
            pub outputs_ty: Vec<Type<'a>>,
            pub result_tensors: Vec<Type<'a>>,
        }

        impl Print for $ty<'_> {
            #[inline]
            fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
                p.op_name(Self::spec().name)?;
                Named::print(p, &[$(($aname, self.$attr.as_ref())),*], &self.attrs, (&self.inputs, &self.inputs_ty), (&self.outputs, &self.outputs_ty), &self.result_tensors, &[])?;
                p.loc(&self.loc)
            }
        }

        impl Parse for $ty<'_> {
            fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
                #[allow(unused_mut, reason = "没有固有属性的 op 不从字典里拿")]
                let mut n = Named::parse(p)?;
                let all = n.attrs.clone();
                $(let $attr = n.take($aname);)*
                let Some(region) = n.region(p, &all, &[$(($fname, $fdefault)),*], &[$($yield),*]) else {
                    return p.err(concat!($name, ": the region builder cannot build a body for these types"));
                };
                let op = $ty { inputs: n.inputs, outputs: n.outputs, $($attr,)* region, inputs_ty: n.inputs_ty, outputs_ty: n.outputs_ty, result_tensors: n.results, attrs: n.attrs, loc: p.opt_loc()? };
                Self::owned(op, p)
            }
        }
    )*};
}

include!("linalg_named.gen.rs");

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Maps {
    Keyword,
    Always,
}

struct Contraction;

impl Contraction {
    #[inline]
    fn defaults(maps: &[&str]) -> Option<Attribute<'static>> {
        let text = alloc::format!("[{}]", maps.iter().map(|m| alloc::format!("affine_map<{m}>")).collect::<Vec<_>>().join(", "));
        Attribute::try_from(text.as_str()).ok().map(|a| a.owned())
    }

    fn is_default(p: &Printer<'_, '_>, maps: &Attribute<'_>, defaults: &[&str]) -> bool {
        let Attribute::Array(xs) = maps else { return false };
        let squash = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        let alias = |n: &str| p.alias(n).map(String::from);
        xs.len() == defaults.len() && xs.iter().zip(defaults).all(|(x, d)| super::affine_ops::map_body(x, &alias).is_some_and(|b| squash(&b) == squash(d)))
    }

    fn body(cast: bool) -> [Scalar<'static>; 1] {
        const A: Scalar<'static> = Scalar::Arg(0);
        const B: Scalar<'static> = Scalar::Arg(1);
        const OUT: Scalar<'static> = Scalar::Arg(2);
        if cast {
            [Scalar::Binary("add", &OUT, &Scalar::Binary("mul", &Scalar::Cast(Cast::Attr("cast"), Ty::Arg(2), &A), &Scalar::Cast(Cast::Attr("cast"), Ty::Arg(2), &B)))]
        } else {
            [Scalar::Binary("add", &OUT, &Scalar::Binary("mul", &Scalar::Cast(Cast::Signed, Ty::Arg(2), &A), &Scalar::Cast(Cast::Signed, Ty::Arg(2), &B)))]
        }
    }
}

macro_rules! contraction_ops {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])?, $style:ident, [$($map:literal),*], $cast:literal, [$($elide:literal),*];)*) => {
        #[inline]
        pub fn contraction_templates() -> Vec<crate::Template> {
            alloc::vec![$($ty::template()),*]
        }
        $(
        #[doc = concat!("`", $name, "`。")]
        #[mlir::op($name, custom, results(result_tensors) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(inputs_ty)]
            pub inputs: Vec<ValueId>,
            #[slot(outputs_ty)]
            pub outputs: Vec<ValueId>,
            pub indexing_maps: Option<Attribute<'a>>,
            pub cast: Option<Attribute<'a>>,
            pub region: RegionId,
            pub inputs_ty: Vec<Type<'a>>,
            pub outputs_ty: Vec<Type<'a>>,
            pub result_tensors: Vec<Type<'a>>,
        }

        impl Print for $ty<'_> {
            fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
                let Some(maps) = &self.indexing_maps else { return self.print_generic(p) };
                let shown = Maps::$style == Maps::Always || !Contraction::is_default(p, maps, &[$($map),*]);
                p.op_name(Self::spec().name)?;
                if shown {
                    write!(p, " indexing_maps = {maps}")?;
                }
                Named::print(p, &[("cast", self.cast.as_ref())], &self.attrs, (&self.inputs, &self.inputs_ty), (&self.outputs, &self.outputs_ty), &self.result_tensors, &[$($elide),*])?;
                p.loc(&self.loc)
            }
        }

        impl Parse for $ty<'_> {
            fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
                let given = if p.eat_kw("indexing_maps") {
                    p.expect("=")?;
                    Some(p.attr()?)
                } else {
                    None
                };
                let Some(indexing_maps) = given.or_else(|| Contraction::defaults(&[$($map),*])) else {
                    return p.err(concat!($name, ": expected 'indexing_maps' attribute"));
                };
                let mut n = Named::parse(p)?;
                let all = n.attrs.clone();
                let cast = n.take("cast");
                let Some(region) = n.region(p, &all, &[("cast", "cast_signed")], &Contraction::body($cast)) else {
                    return p.err(concat!($name, ": the region builder cannot build a body for these types"));
                };
                let op = $ty { inputs: n.inputs, outputs: n.outputs, indexing_maps: Some(indexing_maps), cast, region, inputs_ty: n.inputs_ty, outputs_ty: n.outputs_ty, result_tensors: n.results, attrs: n.attrs, loc: p.opt_loc()? };
                Self::owned(op, p)
            }
        }
    )*};
}

contraction_ops! {
    Matmul = "linalg.matmul" [traits(AttrSizedOperandSegments, ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock, SingleBlockImplicitTerminator = Yield), effects(custom)], Keyword, ["(d0, d1, d2) -> (d0, d2)", "(d0, d1, d2) -> (d2, d1)", "(d0, d1, d2) -> (d0, d1)"], true, ["indexing_maps"];
    BatchMatmul = "linalg.batch_matmul" [traits(AttrSizedOperandSegments, ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock, SingleBlockImplicitTerminator = Yield), effects(custom)], Keyword, ["(d0, d1, d2, d3) -> (d0, d1, d3)", "(d0, d1, d2, d3) -> (d0, d3, d2)", "(d0, d1, d2, d3) -> (d0, d1, d2)"], true, ["indexing_maps"];
    BatchReduceMatmul = "linalg.batch_reduce_matmul" [traits(AttrSizedOperandSegments, ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock, SingleBlockImplicitTerminator = Yield), effects(custom)], Keyword, ["(d0, d1, d2, d3) -> (d0, d1, d3)", "(d0, d1, d2, d3) -> (d0, d3, d2)", "(d0, d1, d2, d3) -> (d1, d2)"], false, ["indexing_maps"];
    Contract = "linalg.contract" [traits(AttrSizedOperandSegments, ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock, SingleBlockImplicitTerminator = Yield), effects(custom)], Always, [], true, ["indexing_maps"];
}

impl<'o, 'a> RegionBuilder<'o, 'a> {
    #[inline]
    fn identity(mut self) -> RegionId {
        let first = self.args.first().cloned();
        self.emit("linalg.yield", &first.iter().collect::<Vec<_>>(), None, Vec::new());
        self.finish()
    }

    fn payload(mut self, name: &str, attrs: Vec<NamedAttr<'a>>, init_first: bool, map_init: bool) -> RegionId {
        let n = self.args.len();
        let operands: Vec<Typed<'a>> = if init_first {
            let mut ops: Vec<Typed<'a>> = if map_init { self.args.last().cloned().into_iter().collect() } else { Vec::new() };
            ops.extend(self.args[..n.saturating_sub(1)].iter().cloned());
            ops
        } else {
            self.args[..n - usize::from(!map_init)].to_vec()
        };
        let ty = self.args.last().map(|a| a.1.clone());
        let v = self.emit(name, &operands.iter().collect::<Vec<_>>(), ty, attrs);
        self.emit("linalg.yield", &[&v], None, Vec::new());
        self.finish()
    }

    #[inline]
    fn finish(self) -> RegionId {
        let args = self.args.into_iter().map(|(value, ty)| crate::common::BlockArg { value, ty, loc: None }).collect();
        let r = self.ir.region(self.seg);
        let b = self.ir.block(r, crate::BlockNode { args, ops: self.ops });
        let head = self.ir.names.head(self.seg, "bb0");
        self.ir.names.label_as(b, head);
        r
    }
}

/// Writes ` ins(%a, %b : t, u)`
fn operands(p: &mut Printer<'_, '_>, kw: &str, vs: &[ValueId], tys: &[Type<'_>]) -> fmt::Result {
    write!(p, " {kw}(")?;
    p.values(vs, ", ")?;
    write!(p, " : {})", Sep(tys, ", "))
}

struct Dst;

impl Dst {
    fn print_dense(p: &mut Printer<'_, '_>, name: &str, a: &Attribute<'_>) -> fmt::Result {
        match a {
            Attribute::DenseArray { values, .. } => write!(p, " {name} = [{}] ", Sep(values, ", ")),
            _ => Err(fmt::Error),
        }
    }

    fn parse_dense<'a>(p: &mut Parser<'a, '_>, name: &str) -> R<Attribute<'a>> {
        if !p.eat_kw(name) {
            return p.err(alloc::format!("expected `{name}`"));
        }
        p.expect("=")?;
        p.expect("[")?;
        let values = p.list("]", |p| {
            let neg = p.eat("-");
            let n: u64 = p.number()?;
            Ok(Str::Owned(if neg { alloc::format!("-{n}") } else { alloc::format!("{n}") }))
        })?;
        Ok(Attribute::DenseArray { ty: Type::int(64), values: values.into() })
    }

    #[inline]
    fn results<'a>(outs: &[Type<'a>]) -> Vec<Type<'a>> {
        outs.iter().filter(|t| matches!(t, Type::Shaped(s) if s.kind == crate::common::ShapedKind::Tensor)).cloned().collect()
    }

    fn short<'d>(p: &Printer<'_, 'd>, r: RegionId, init_first: bool, map_init: bool) -> Option<Operation<'d>> {
        if init_first && !map_init {
            return None;
        }
        let [b] = p.blocks_of(r)[..] else { return None };
        let [payload, y] = <[Operation<'d>; 2]>::try_from(p.ops_of(b)).ok()?;
        let names: Vec<ValueId> = p.args_of(b).iter().map(|a| a.value).collect();
        let ops = &payload.operands;
        if ops.is_empty() || ops.len() + usize::from(!map_init) != names.len() {
            return None;
        }
        let fits = if init_first {
            ops.last() == names.first() && ops.iter().zip(&names[1..]).all(|(o, a)| o == a)
        } else {
            ops.iter().zip(&names[..names.len() - usize::from(!map_init)]).all(|(o, a)| o == a)
        };
        let yields = y.name == "linalg.yield" && y.operands.len() == 1 && payload.results.len() == 1 && y.operands[0] == payload.results[0];
        (fits && yields).then_some(payload)
    }

    fn print_short(p: &mut Printer<'_, '_>, payload: &Operation<'_>) -> fmt::Result {
        let mut all: Vec<NamedAttr<'_>> = match &payload.properties {
            Some(Attribute::Dict(xs)) => xs.clone(),
            _ => Vec::new(),
        };
        all.extend(payload.attributes.iter().cloned());
        all.sort_by(|x, y| x.name.cmp(&y.name));
        let none = all.iter().find(|a| a.value.as_ref().is_some_and(|v| alloc::format!("{v}") == "#arith.fastmath<none>")).map(|a| String::from(&*a.name));
        write!(p, " {{ {}", payload.name)?;
        p.attr_dict("", &all, &none.as_deref().into_iter().collect::<Vec<_>>())?;
        p.write_str(" }")
    }

    fn parse_short<'a>(p: &mut Parser<'a, '_>) -> R<Option<(String, Vec<NamedAttr<'a>>)>> {
        if !p.eat("{") {
            return Ok(None);
        }
        let name = String::from(p.ident()?);
        let attrs = p.opt_dict()?;
        p.expect("}")?;
        Ok(Some((name, attrs)))
    }

    fn print_long(p: &mut Printer<'_, '_>, r: RegionId) -> fmt::Result {
        let Some(&b) = p.blocks_of(r).first() else { return Ok(()) };
        let args = p.args_of(b);
        p.nested(|p| {
            p.nl()?;
            p.write_char('(')?;
            for (i, a) in args.iter().enumerate() {
                if i > 0 {
                    p.write_str(", ")?;
                }
                p.value(a.value)?;
                write!(p, ": {}", a.ty)?;
            }
            p.write_str(") ")?;
            p.region(r, false)
        })
    }

    fn parse_long<'a>(p: &mut Parser<'a, '_>) -> R<RegionId> {
        p.expect("(")?;
        let args = p.list(")", |p| {
            let name = p.sigil('%')?;
            p.expect(":")?;
            let ty = p.ty()?;
            Ok(p.new_arg(name, ty, None))
        })?;
        let region = p.region()?;
        p.set_entry_args(region, args);
        Ok(region)
    }
}

macro_rules! identity_ops {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])?, $attr:ident = $aname:literal;)*) => {$(
        #[doc = concat!("`", $name, "`。")]
        #[mlir::op($name, custom, results(result) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(input_ty)]
            pub input: ValueId,
            #[slot(init_ty)]
            pub init: ValueId,
            #[attr(name = $aname)]
            pub $attr: Attribute<'a>,
            pub region: RegionId,
            pub input_ty: Type<'a>,
            pub init_ty: Type<'a>,
            pub result: Vec<Type<'a>>,
        }

        impl Print for $ty<'_> {
            fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
                p.op_name(Self::spec().name)?;
                operands(p, "ins", &[self.input], core::slice::from_ref(&self.input_ty))?;
                operands(p, "outs", &[self.init], core::slice::from_ref(&self.init_ty))?;
                Dst::print_dense(p, $aname, &self.$attr)?;
                p.attr_dict("", &self.attrs, &[])?;
                p.loc(&self.loc)
            }
        }

        impl Parse for $ty<'_> {
            fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
                let (Some((ins, ins_ty)), Some((outs, outs_ty))) = (p.eat_kw("ins").then(|| Generic::operands(p)).transpose()?, p.eat_kw("outs").then(|| Generic::operands(p)).transpose()?) else {
                    return p.err(concat!($name, ": ins(..) outs(..)"));
                };
                let ([input], [input_ty], [init], [init_ty]) = (&ins[..], &ins_ty[..], &outs[..], &outs_ty[..]) else {
                    return p.err(concat!($name, ": one input, one init"));
                };
                let $attr = Dst::parse_dense(p, $aname)?;
                let attrs = p.opt_dict()?;
                let region = RegionBuilder::new(p, &[], &[], &[input_ty.clone(), init_ty.clone()]).identity();
                let op = $ty { input: input.clone(), init: init.clone(), $attr, region, input_ty: input_ty.clone(), init_ty: init_ty.clone(), result: Dst::results(&outs_ty), attrs, loc: p.opt_loc()? };
                Self::owned(op, p)
            }
        }
    )*};
}

identity_ops! {
    Transpose = "linalg.transpose" [traits(ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock, SingleBlockImplicitTerminator = Yield), effects(custom)], permutation = "permutation";
    Broadcast = "linalg.broadcast" [traits(ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock, SingleBlockImplicitTerminator = Yield), effects(custom)], dimensions = "dimensions";
}

#[mlir::op("linalg.map", custom, results(result), traits(ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock, SingleBlockImplicitTerminator = Yield), effects(custom))]
pub struct Map<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(init_ty)]
    pub init: ValueId,
    pub mapper: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub init_ty: Type<'a>,
    pub result: Vec<Type<'a>>,
}

impl Print for Map<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        let short = Dst::short(p, self.mapper, false, false);
        if let Some(payload) = &short {
            Dst::print_short(p, payload)?;
        }
        if !self.inputs.is_empty() {
            operands(p, "ins", &self.inputs, &self.inputs_ty)?;
        }
        operands(p, "outs", &[self.init], core::slice::from_ref(&self.init_ty))?;
        p.attr_dict("", &self.attrs, &[])?;
        if short.is_none() {
            Dst::print_long(p, self.mapper)?;
        }
        p.loc(&self.loc)
    }
}

impl Parse for Map<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let short = Dst::parse_short(p)?;
        let (inputs, inputs_ty) = if p.eat_kw("ins") { Generic::operands(p)? } else { (Vec::new(), Vec::new()) };
        let Some((outs, outs_ty)) = p.eat_kw("outs").then(|| Generic::operands(p)).transpose()? else { return p.err("linalg.map: outs(..)") };
        let ([init], [init_ty]) = (&outs[..], &outs_ty[..]) else { return p.err("linalg.map: one init") };
        let attrs = p.opt_dict()?;
        let mapper = match short {
            Some((name, given)) => {
                let types: Vec<Type<'_>> = inputs_ty.iter().chain([init_ty]).cloned().collect();
                RegionBuilder::new(p, &[], &[], &types).payload(&name, given, false, false)
            }
            None => Dst::parse_long(p)?,
        };
        let op = Map { inputs, init: init.clone(), mapper, inputs_ty, init_ty: init_ty.clone(), result: Dst::results(&outs_ty), attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

#[mlir::op("linalg.reduce", custom, results(result), traits(ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock, SingleBlockImplicitTerminator = Yield), effects(custom))]
pub struct Reduce<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub dimensions: Attribute<'a>,
    pub combiner: RegionId,
    pub operands_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

impl Print for Reduce<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let half = self.operands.len() / 2;
        p.op_name(Self::spec().name)?;
        let short = Dst::short(p, self.combiner, true, true);
        if let Some(payload) = &short {
            Dst::print_short(p, payload)?;
        }
        let (ins, outs) = self.operands.split_at(half);
        let (ins_ty, outs_ty) = self.operands_ty.split_at(half);
        operands(p, "ins", ins, ins_ty)?;
        operands(p, "outs", outs, outs_ty)?;
        Dst::print_dense(p, "dimensions", &self.dimensions)?;
        p.attr_dict("", &self.attrs, &[])?;
        if short.is_none() {
            Dst::print_long(p, self.combiner)?;
        }
        p.loc(&self.loc)
    }
}

impl Parse for Reduce<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let short = Dst::parse_short(p)?;
        let (Some((mut operands, mut operands_ty)), Some((inits, inits_ty))) = (p.eat_kw("ins").then(|| Generic::operands(p)).transpose()?, p.eat_kw("outs").then(|| Generic::operands(p)).transpose()?) else {
            return p.err("linalg.reduce: ins(..) outs(..)");
        };
        let dimensions = Dst::parse_dense(p, "dimensions")?;
        let attrs = p.opt_dict()?;
        let result = Dst::results(&inits_ty);
        operands.extend(inits);
        operands_ty.extend(inits_ty);
        let combiner = match short {
            Some((name, given)) => RegionBuilder::new(p, &[], &[], &operands_ty).payload(&name, given, true, true),
            None => Dst::parse_long(p)?,
        };
        let op = Reduce { operands, dimensions, combiner, operands_ty, result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

#[mlir::op("linalg.elementwise", custom, results(result_tensors), traits(AttrSizedOperandSegments, ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock, SingleBlockImplicitTerminator = Yield), effects(custom))]
pub struct Elementwise<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    pub kind: Attribute<'a>,
    pub indexing_maps: Option<Attribute<'a>>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub result_tensors: Vec<Type<'a>>,
}

impl Elementwise<'_> {
    fn arity(kind: &Attribute<'_>) -> Option<(String, usize)> {
        let Attribute::Extended { ext, .. } = kind else { return None };
        let Extended { name, body: Some(b), .. } = &**ext else { return None };
        let k = b.strip_prefix('<')?.strip_suffix('>')?.trim();
        let n = match k {
            "exp" | "log" | "abs" | "ceil" | "floor" | "negf" | "reciprocal" | "round" | "sqrt" | "rsqrt" | "square" | "tanh" | "erf" | "sin" | "cos" | "tan" | "acos"
            | "acosh" | "asin" | "asinh" | "atan" | "atanh" | "log10" | "log1p" | "log2" => 1,
            "add" | "sub" | "mul" | "div" | "div_unsigned" | "max_signed" | "min_signed" | "max_unsigned" | "min_unsigned" | "powf" => 2,
            "select" => 3,
            _ => return None,
        };
        (name == "linalg.elementwise_kind").then(|| (String::from(k), n))
    }

    #[inline]
    fn defaults(arity: usize, rank: usize) -> Vec<String> {
        let dims = (0..rank).map(|d| alloc::format!("d{d}")).collect::<Vec<_>>().join(", ");
        alloc::vec![alloc::format!("({dims}) -> ({dims})"); arity + 1]
    }
}

impl Print for Elementwise<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Some((_, arity)), Some(maps), Some(rank)) = (Self::arity(&self.kind), &self.indexing_maps, self.outputs_ty.last().and_then(|t| t.shape().map(|s| s.len()))) else {
            return self.print_generic(p);
        };
        p.op_name(Self::spec().name)?;
        write!(p, " kind={}", self.kind)?;
        let defaults = Self::defaults(arity, rank);
        if !Contraction::is_default(p, maps, &defaults.iter().map(String::as_str).collect::<Vec<_>>()) {
            write!(p, " indexing_maps = {maps}")?;
        }
        Named::print(p, &[], &self.attrs, (&self.inputs, &self.inputs_ty), (&self.outputs, &self.outputs_ty), &self.result_tensors, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for Elementwise<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        if !p.eat_kw("kind") {
            return p.err("linalg.elementwise: expected `kind`");
        }
        p.expect("=")?;
        let kind = p.attr()?;
        let Some((k, arity)) = Self::arity(&kind) else { return p.err("expected ElementwiseKind attribute") };
        let given = if p.eat_kw("indexing_maps") {
            p.expect("=")?;
            Some(p.attr()?)
        } else {
            None
        };
        let n = Named::parse(p)?;
        let rank = n.outputs_ty.last().and_then(|t| t.shape().map(|s| s.len())).unwrap_or(0);
        let defaults = Self::defaults(arity, rank);
        let Some(indexing_maps) = given.or_else(|| Contraction::defaults(&defaults.iter().map(String::as_str).collect::<Vec<_>>())) else {
            return p.err("linalg.elementwise: indexing maps");
        };
        let (a0, a1, a2) = (Scalar::Arg(0), Scalar::Arg(1), Scalar::Arg(2));
        let body = match arity {
            1 => Scalar::Unary(&k, &a0),
            2 => Scalar::Binary(&k, &a0, &a1),
            _ => Scalar::Ternary(&k, &a0, &a1, &a2),
        };
        let Some(region) = n.region(p, &[], &[], core::slice::from_ref(&body)) else {
            return p.err("linalg.elementwise: the region builder cannot build a body for these types");
        };
        let op = Elementwise { inputs: n.inputs, outputs: n.outputs, kind, indexing_maps: Some(indexing_maps), region, inputs_ty: n.inputs_ty, outputs_ty: n.outputs_ty, result_tensors: n.results, attrs: n.attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

#[inline]
pub fn dst_templates() -> Vec<crate::Template> {
    alloc::vec![Transpose::template(), Broadcast::template(), Map::template(), Reduce::template(), Elementwise::template()]
}
