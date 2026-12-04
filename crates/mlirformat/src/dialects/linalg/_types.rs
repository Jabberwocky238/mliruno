#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Read;
use super::*;
use crate::{AffineExpr, AffineMap};

// ---- from linalg.gen.rs ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum WinogradConv2DFmr {
    #[serde(rename = "F_2_3")]
    F23,
    #[serde(rename = "F_4_3")]
    F43,
    #[serde(rename = "F_2_5")]
    F25,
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

pub(super) type Typed<'a> = (ValueId, Type<'a>);

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) struct RegionBuilder<'o, 'a> {
    pub(super) opt: &'o crate::MlirOpt,
    pub(super) ir: &'o mut crate::Ir<'a>,
    pub(super) seg: u32,
    pub(super) attrs: &'o [NamedAttr<'a>],
    pub(super) fns: &'o [(&'o str, &'o str)],
    pub(super) args: Vec<Typed<'a>>,
    pub(super) ops: Vec<Operation<'a>>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'o, 'a> RegionBuilder<'o, 'a> {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn new<O: crate::Registry<'a>>(p: &'o mut Parser<'a, '_, O>, attrs: &'o [NamedAttr<'a>], fns: &'o [(&'o str, &'o str)], operands: &[Type<'a>]) -> Self {
        let opt = p.opt();
        let (ir, seg) = p.ir_mut();
        let elem = |t: &Type<'a>| match t {
            Type::Shaped(s) if matches!(s.kind, crate::ShapedKind::MemRef | crate::ShapedKind::Tensor) => (*s.elem).clone(),
            t => t.clone(),
        };
        let args = operands.iter().enumerate().map(|(i, t)| (Self::named(ir, seg, alloc::format!("__a{i}")), elem(t))).collect();
        RegionBuilder { opt, ir, seg, attrs, fns, args, ops: Vec::new() }
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// A new value named `name`
    pub(super) fn named(ir: &mut crate::Ir<'a>, seg: u32, name: String) -> ValueId {
        let v = ir.value(seg);
        let head = ir.names.head(seg, name);
        ir.names.name(v, Some(crate::Name { head, index: None }));
        v
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn emit(&mut self, name: &str, operands: &[&Typed<'a>], result: Option<Type<'a>>, given: Vec<NamedAttr<'a>>) -> Typed<'a> {
        let spec = self.opt.spec(name);
        let (props, mut attributes): (Vec<_>, Vec<_>) = given.into_iter().partition(|a| spec.is_some_and(|s| s.is_inherent(&a.name)));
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
            ty: crate::FunctionType { inputs: operands.iter().map(|o| o.1.clone()).collect(), results: result.iter().cloned().collect() },
            ..Operation::default()
        });
        (v, result.unwrap_or(Type::NoneType))
    }

    #[inline]
    pub(super) fn float(t: &Type<'_>) -> bool {
        matches!(t, Type::Float(_))
    }

    #[inline]
    pub(super) fn integer(t: &Type<'_>) -> bool {
        matches!(t, Type::Integer { .. })
    }

    pub(super) fn cast(&mut self, v: Typed<'a>, to: &Type<'a>, unsigned: bool) -> Typed<'a> {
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

    pub(super) fn to_complex(&mut self, v: Typed<'a>, te: &Type<'a>, unsigned: bool) -> Typed<'a> {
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

    pub(super) fn unary(&mut self, f: &str, a: Typed<'a>) -> Option<Typed<'a>> {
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

    pub(super) fn binary(&mut self, f: &str, a: Typed<'a>, b: Typed<'a>) -> Option<Typed<'a>> {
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

    pub(super) fn unsigned(&self, c: &Cast<'_>) -> bool {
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

    pub(super) fn eval(&mut self, e: &Scalar<'_>) -> Option<Typed<'a>> {
        Some(match e {
            Scalar::Arg(i) => self.args.get(*i)?.clone(),
            Scalar::Const(text) => {
                let value = Attribute::from_text(*text).ok()?.owned();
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
                    Ty::Named(n) => Type::from_text(*n).ok()?.owned(),
                };
                let unsigned = self.unsigned(c);
                let a = self.eval(a)?;
                self.cast(a, &to, unsigned)
            }
        })
    }

    pub(super) fn region(mut self, yields: &[Scalar<'_>]) -> Option<RegionId> {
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

#[cfg(any())] // phase 4 2c: gated
impl<'a> Named<'a> {
    pub fn print<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, props: &[(&str, Option<&Attribute<'_>>)], attrs: &[NamedAttr<'_>], inputs: (&[ValueId], &[Type<'_>]), outputs: (&[ValueId], &[Type<'_>]), results: &[Type<'_>], elide: &[&str]) -> fmt::Result {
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

    /// The op `name`'s indexing maps put in its attributes as MLIR's `getIndexingMaps` memoizes
    /// them (`linalg.memoized_indexing_maps`): its symbols bound to `strides` / `dilations` (1 where
    /// they are not given), each map simplified
    pub fn memoize(&mut self, name: &str) {
        const KEY: &str = "linalg.memoized_indexing_maps";
        let Some((_, maps, binds)) = super::_maps::MEMOIZED.iter().find(|(n, ..)| *n == name) else { return };
        if self.attrs.iter().any(|a| a.name == KEY) {
            return;
        }
        let value = |attr: &str, k: usize| -> i64 {
            let text = match self.attrs.iter().find(|a| a.name == attr).and_then(|a| a.value.as_ref()) {
                Some(v) => alloc::format!("{v}"),
                None => return 1,
            };
            let body = text.strip_prefix("dense<").and_then(|b| b.split_once('>')).map_or("", |(b, _)| b).trim();
            match body.strip_prefix('[').and_then(|b| b.strip_suffix(']')) {
                Some(list) => list.split(',').nth(k).and_then(|v| v.trim().parse().ok()).unwrap_or(1),
                None => body.parse().unwrap_or(1),
            }
        };
        let syms: Vec<AffineExpr> = binds.iter().enumerate().map(|(k, b)| b.map_or(AffineExpr::Sym(k as u32), |(a, i)| AffineExpr::Const(value(a, i)))).collect();
        let mut out = Vec::new();
        for m in maps.iter() {
            let Some(m) = AffineMap::parse(m) else { return };
            let results = m.results.iter().map(|e| e.replace(&[], &syms).simplify(m.dims, 0)).collect();
            out.push(Attribute::from(&AffineMap { dims: m.dims, syms: 0, results }));
        }
        self.attrs.push(NamedAttr { name: Str::Borrowed(KEY), value: Some(Attribute::Array(out)) });
    }

    pub fn parse<O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Self> {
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
    pub fn region<O: crate::Registry<'a>>(&self, p: &mut Parser<'a, '_, O>, props: &[NamedAttr<'a>], fns: &[(&str, &str)], yields: &[Scalar<'_>]) -> Option<RegionId> {
        // phase 4 2c: gated, the region builder still makes old Operations; until it builds on the
        // SSA a named op's body is not made (its custom form is not read)
        #[cfg(any())]
        {
            let types: Vec<Type<'a>> = self.inputs_ty.iter().chain(&self.outputs_ty).cloned().collect();
            return RegionBuilder::new(p, props, fns, &types).region(yields);
        }
        let _ = (p, props, fns, yields);
        None
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Maps {
    Keyword,
    Always,
}

pub(super) struct Contraction;

impl Contraction {
    #[inline]
    pub(super) fn defaults(maps: &[&str]) -> Option<Attribute<'static>> {
        let text = alloc::format!("[{}]", maps.iter().map(|m| alloc::format!("affine_map<{m}>")).collect::<Vec<_>>().join(", "));
        Attribute::from_text(text.as_str()).ok().map(|a| a.owned())
    }

    pub(super) fn is_default<'a, O: crate::Registry<'a>>(p: &Printer<'_, '_, 'a, O>, maps: &Attribute<'_>, defaults: &[&str]) -> bool {
        let Attribute::Array(xs) = maps else { return false };
        let squash = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        let alias = |n: &str| p.alias(n).map(String::from);
        xs.len() == defaults.len() && xs.iter().zip(defaults).all(|(x, d)| crate::dialects::affine::map_body(x, &alias).is_some_and(|b| squash(&b) == squash(d)))
    }

    pub(super) fn body(cast: bool) -> [Scalar<'static>; 1] {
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

#[cfg(any())] // phase 4 2c: gated
impl<'o, 'a> RegionBuilder<'o, 'a> {
    #[inline]
    pub(super) fn identity(mut self) -> RegionId {
        let first = self.args.first().cloned();
        self.emit("linalg.yield", &first.iter().collect::<Vec<_>>(), None, Vec::new());
        self.finish()
    }

    pub(super) fn payload(mut self, name: &str, attrs: Vec<NamedAttr<'a>>, init_first: bool, map_init: bool) -> RegionId {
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

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    #[inline]
    pub(super) fn finish(self) -> RegionId {
        let args = self.args.into_iter().map(|(value, ty)| crate::ir::BlockArg { value, ty, loc: None }).collect();
        let r = self.ir.region(self.seg);
        let b = self.ir.block(r, crate::BlockNode { args, ops: self.ops });
        let head = self.ir.names.head(self.seg, "bb0");
        self.ir.names.label_as(b, head);
        r
    }
}

pub(super) struct Dst;

#[cfg(any())] // phase 4 2c: gated
impl Dst {
    pub(super) fn print_dense<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, name: &str, a: &Attribute<'_>) -> fmt::Result {
        match a {
            Attribute::DenseArray { values, .. } => write!(p, " {name} = [{}] ", Sep(values, ", ")),
            _ => Err(fmt::Error),
        }
    }

    pub(super) fn parse_dense<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>, name: &str) -> R<Attribute<'a>> {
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
    pub(super) fn results<'a>(outs: &[Type<'a>]) -> Vec<Type<'a>> {
        outs.iter().filter(|t| matches!(t, Type::Shaped(s) if s.kind == crate::ShapedKind::Tensor)).cloned().collect()
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn short<'d>(p: &Printer<'_, 'd>, r: RegionId, init_first: bool, map_init: bool) -> Option<Operation<'d>> {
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

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn print_short<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, payload: &Operation<'_>) -> fmt::Result {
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

    pub(super) fn parse_short<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Option<(String, Vec<NamedAttr<'a>>)>> {
        if !p.eat("{") {
            return Ok(None);
        }
        let name = String::from(p.ident()?);
        let attrs = p.opt_dict()?;
        p.expect("}")?;
        Ok(Some((name, attrs)))
    }

    pub(super) fn print_long<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, r: RegionId) -> fmt::Result {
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

    pub(super) fn parse_long<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<RegionId> {
        p.expect("(")?;
        let args = p.list(")", |p| {
            let name = p.sigil('%')?;
            p.expect(":")?;
            let ty = p.ty()?;
            Ok((Str::from(name), ty, None))
        })?;
        p.region_with_entry(args)
    }
}
