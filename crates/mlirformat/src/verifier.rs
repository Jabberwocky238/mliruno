use alloc::string::{String, ToString};
use alloc::vec::Vec;

mod acc;

mod arm_sve;

mod builtin;

mod llvm;

mod ods;
pub use ods::{Elem as OdsElem, Order as OdsOrder, Pick as OdsPick, Sign as OdsSign, TypeOf as OdsTypeOf, C as OdsAttr, K as OdsKind};

mod ptr;

mod quant;

mod rocdl;

mod spirv;


mod tosa;

mod xegpu;

use alloc::borrow::Cow;

use crate::{Attribute, BlockArg, BlockId, Extended, FunctionType, Ir, Item, MlirOpt, Module, NamedAttr, Operation, RegionId, Shaped, Type, ValueId};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Invalid {
    #[error("invalid affine map `{0}`")]
    AffineMap(String),
    #[error("invalid integer set `{0}`")]
    AffineSet(String),
    #[error("redefinition of attribute alias id `{0}`")]
    AttrAliasRedefined(String),
    #[error("redefinition of type alias id `{0}`")]
    TypeAliasRedefined(String),
    #[error("`{0}`: custom form does not match the op's syntax")]
    CustomForm(String),
    #[error("invalid hex elements `{0}`")]
    DenseHex(String),
    #[error("invalid dense literal `{0}`")]
    DenseLiteral(String),
    #[error("unexpected decimal integer literal for a floating point value `{0}`")]
    FloatLiteral(String),
    #[error("floating point value not valid for specified type `{0}`")]
    FloatType(String),
    #[error("integer constant out of range for attribute `{0}`")]
    IntRange(String),
    #[error("element type bitwidth must be a multiple of 8: `{0}`")]
    DenseArrayWidth(String),
    #[error("expected integer or float type, got: `{0}`")]
    DenseArrayType(String),
    #[error("invalid vector element type `{0}`")]
    VectorElement(String),
    #[error("expected location instance")]
    EmptyLocation,
    #[error("location alias `#{0}` was never defined")]
    LocationAlias(String),
    #[error("`#{0}` is not a location")]
    NotLocation(String),
    #[error("invalid type `{ty}`: {why}")]
    DialectType { ty: String, why: String },
    #[error("`{op}`: {why}")]
    DialectOp { op: String, why: String },
    #[error("invalid attribute `{attr}`: {why}")]
    DialectAttr { attr: String, why: String },
    #[error("`{op}`: attribute `{attr}` fails its ODS constraint")]
    AttrConstraint { op: String, attr: String },
    #[error("`{op}`: {what} #{index} has type `{ty}`, not one its ODS constraint admits")]
    TypeKind { op: String, what: &'static str, index: usize, ty: String },
    #[error("use of undeclared SSA value name `%{0}`")]
    UndeclaredValue(String),
    #[error("use of value `%{0}` expects different type than prior uses: `{1}`")]
    ValueType(String, String),
    #[error("region entry argument `%{0}` is already in use")]
    RegionArgInUse(String),
    #[error("redefinition of SSA value `%{0}`")]
    RedefinedValue(String),
}

impl From<Invalid> for crate::Error {
    #[inline]
    fn from(e: Invalid) -> Self {
        Self(e.to_string())
    }
}

pub struct Verifier<'x> {
    pub opt: &'x MlirOpt,
    /// The IR the ops verified point at: their regions, the names of their values
    ir: Option<&'x Ir<'x>>,
    attr_aliases: Vec<(&'x str, &'x Attribute<'x>)>,
    type_aliases: Vec<&'x str>,
    loc_aliases: Vec<&'x str>,
    scopes: Vec<Vec<(&'x str, Vec<Option<Cow<'x, Type<'x>>>>)>>,
    floor: usize,
    forward: Vec<Vec<(&'x str, Vec<(u32, &'x Type<'x>)>)>>,
    opaque: usize,
}

impl<'x> Verifier<'x> {
    #[inline]
    pub fn new(opt: &'x MlirOpt) -> Self {
        Self { opt, ir: None, attr_aliases: Vec::new(), type_aliases: Vec::new(), loc_aliases: Vec::new(), scopes: alloc::vec![Vec::new()], floor: 0, forward: alloc::vec![Vec::new()], opaque: 0 }
    }

    #[inline]
    fn visible(&self, name: &str) -> Option<&[Option<Cow<'x, Type<'x>>>]> {
        self.scopes[self.floor..].iter().rev().find_map(|s| s.iter().find(|(n, _)| *n == name)).map(|(_, t)| t.as_slice())
    }

    #[inline]
    fn same(a: &Type<'_>, b: &Type<'_>) -> bool {
        builtin::Builtin::same(a, b)
    }

    fn define(&mut self, name: &'x str, tys: Vec<Option<Cow<'x, Type<'x>>>>) -> Result<(), Invalid> {
        if self.visible(name).is_some() {
            return Err(Invalid::RedefinedValue(name.into()));
        }
        if let Some(f) = self.forward.last_mut()
            && let Some(i) = f.iter().position(|(n, _)| *n == name)
        {
            let (_, used) = f.remove(i);
            if let Some((_, t)) = used.iter().find(|(k, t)| tys.get(*k as usize).and_then(Option::as_deref).is_some_and(|d| !Self::same(d, t))) {
                return Err(Invalid::ValueType(name.into(), t.to_string()));
            }
        }
        if let Some(s) = self.scopes.last_mut() {
            s.push((name, tys));
        }
        Ok(())
    }

    /// The name `v` is written with and its index in its pack
    fn spelled(&self, v: ValueId) -> Option<(&'x str, Option<u32>)> {
        self.ir?.names.spelling(v)
    }

    /// The blocks of `r`
    fn blocks(&self, r: RegionId) -> &'x [BlockId] {
        self.ir.map_or(&[], |ir| ir.blocks(r))
    }

    fn use_value(&mut self, value: ValueId, ty: Option<&'x Type<'x>>) -> Result<(), Invalid> {
        if self.opaque > 0 {
            return Ok(());
        }
        let Some((name, index)) = self.spelled(value) else { return Ok(()) };
        let k = index.unwrap_or(0);
        if let Some(tys) = self.visible(name) {
            return match (tys.get(k as usize).and_then(Option::as_deref), ty) {
                (Some(d), Some(t)) if !Self::same(d, t) => Err(Invalid::ValueType(name.into(), t.to_string())),
                _ => Ok(()),
            };
        }
        let Some(f) = self.forward.last_mut() else { return Ok(()) };
        let used = match f.iter_mut().find(|(n, _)| *n == name) {
            Some((_, used)) => used,
            None => {
                f.push((name, Vec::new()));
                &mut f.last_mut().expect("just pushed").1
            }
        };
        if let Some(t) = ty {
            match used.iter().find(|(i, _)| *i == k) {
                Some((_, u)) if !Self::same(u, t) => return Err(Invalid::ValueType(name.into(), t.to_string())),
                Some(_) => {}
                None => used.push((k, t)),
            }
        }
        Ok(())
    }

    fn close(&mut self) -> Result<(), Invalid> {
        match self.forward.last_mut().and_then(|f| f.first()) {
            Some((name, _)) => Err(Invalid::UndeclaredValue((*name).into())),
            None => Ok(()),
        }
    }

    fn regions(&mut self, regions: impl Iterator<Item = RegionId>, isolated: bool, opaque: bool) -> Result<(), Invalid> {
        let floor = self.floor;
        if isolated {
            self.floor = self.scopes.len();
            self.forward.push(Vec::new());
        }
        self.opaque += usize::from(opaque);
        let mut r = regions.into_iter().try_for_each(|region| {
            self.scopes.push(Vec::new());
            let r = self.blocks(region).iter().try_for_each(|b| self.block(*b));
            self.scopes.pop();
            r
        });
        if isolated {
            r = r.and_then(|()| self.close());
            self.forward.pop();
        }
        self.opaque -= usize::from(opaque);
        self.floor = floor;
        r
    }

    fn raw_text(&mut self, text: &str) -> Result<(), Invalid> {
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let sigil = bytes[i];
            let name = text[i + 1..].bytes().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.')).count();
            let word_start = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || matches!(bytes[i - 1], b'_' | b'.' | b'$' | b'%' | b'#' | b'!' | b'@'));
            if word_start && ["dense<", "affine_map<", "affine_set<", "array<"].iter().any(|k| text[i..].starts_with(k)) {
                if let Some((len, r)) = Self::check_raw(crate::Parser::new(&text[i..], self.opt), false, self.opt) {
                    r?;
                    i += len.max(1);
                    continue;
                }
            }
            let word = &text[i + 1..i + 1 + name];
            if matches!(sigil, b'!' | b'#') && (word.contains('.') || (sigil == b'#' && text[i + 1 + name..].starts_with('<') && of_dialect(self.opt, word).is_some())) {
                let rest = &text[i..];
                let opt = self.opt;
                let read = crate::Parser::new(rest, opt);
                let r = Self::check_raw(read, sigil == b'!', opt);
                if let Some((len, r)) = r {
                    r?;
                    i += len.max(1);
                    continue;
                }
            }
            i += 1;
        }
        Ok(())
    }

    fn check_raw(mut p: crate::Parser<'_, '_>, ty: bool, opt: &MlirOpt) -> Option<(usize, Result<(), Invalid>)> {
        let v = Verifier::new(opt);
        let r = if ty {
            let t = p.ty().ok()?;
            match &t {
                Type::Extended(e) => rules(opt, &e.name).map_or(Ok(()), |d| d.ty(&v, &t)),
                _ => Ok(()),
            }
        } else {
            let a = p.attr().ok()?;
            match &a {
                Attribute::Extended { ext, .. } => owner(opt, ext).map_or(Ok(()), |d| d.attr(&v, &a)).and_then(|()| match &ext.body {
                    Some(b) => Verifier::new(opt).raw_text(b.get(1..).unwrap_or("")),
                    None => Ok(()),
                }),
                a => builtin::Builtin.attr(&v, a),
            }
        };
        Some((p.pos(), r))
    }

    fn loc(&mut self, loc: &'x Option<crate::Str<'x>>) -> Result<(), Invalid> {
        match loc.as_deref().map(str::trim) {
            Some("") => Err(Invalid::EmptyLocation),
            Some(l) if let Some(name) = l.strip_prefix('#').filter(|n| n.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'.' | b'-'))) => {
                self.loc_aliases.push(name);
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

pub trait Verify<'x> {
    fn verify(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid>;
}

macro_rules! verify_each {
    ($($(#[$m:meta])* $ty:ty => |$x:ident| $iter:expr;)*) => {$(
        $(#[$m])*
        impl<'x, T: Verify<'x>> Verify<'x> for $ty {
            #[inline]
            fn verify(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
                let $x = self;
                $iter.try_for_each(|t| t.verify(v))
            }
        }
    )*};
}

verify_each! {
    [T] => |xs| xs.iter();
    Vec<T> => |xs| xs.iter();
    Option<T> => |x| x.iter();
    alloc::boxed::Box<T> => |x| core::iter::once(&**x);
}

impl<'x> Verify<'x> for Module<'x> {
    fn verify(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        v.ir = Some(&self.ir);
        self.items.verify(v)?;
        v.close()?;
        for name in core::mem::take(&mut v.loc_aliases) {
            match v.attr_aliases.iter().find(|(n, _)| *n == name) {
                None => return Err(Invalid::LocationAlias(name.into())),
                Some((_, Attribute::Builtin { name: kind, .. })) if kind == "loc" => {}
                Some(_) => return Err(Invalid::NotLocation(name.into())),
            }
        }
        Ok(())
    }
}

impl<'x> Verify<'x> for Item<'x> {
    fn verify(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        match self {
            Item::AttrAlias { name, value } => {
                if v.attr_aliases.iter().any(|(n, _)| n == name) {
                    return Err(Invalid::AttrAliasRedefined(name.to_string()));
                }
                v.attr_aliases.push((name, value));
                value.verify(v)
            }
            Item::TypeAlias { name, ty } => {
                if v.type_aliases.contains(&&**name) {
                    return Err(Invalid::TypeAliasRedefined(name.to_string()));
                }
                v.type_aliases.push(name);
                ty.verify(v)
            }
            Item::Metadata { .. } => Ok(()),
            Item::Op(op) => op.verify(v),
        }
    }
}

impl<'x> Verify<'x> for Operation<'x> {
    fn verify(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        v.loc(&self.loc)?;
        if let Some(ir) = v.ir {
            let entry_names = || self.regions.iter().filter(|r| !ir.shadows(**r)).filter_map(|r| ir.blocks(*r).first()).flat_map(|b| &ir.node(*b).args).filter_map(|a| v.spelled(a.value)).map(|(n, _)| n);
            if let Some((name, _)) = self.operands.iter().filter_map(|u| v.spelled(*u)).find(|(n, _)| entry_names().any(|a| a == *n)) {
                return Err(Invalid::RegionArgInUse(name.into()));
            }
        }
        let typed = self.ty.inputs.len() == self.operands.len();
        for (i, u) in self.operands.iter().enumerate() {
            v.use_value(*u, typed.then(|| &self.ty.inputs[i]))?;
        }
        let dialect = rules(v.opt, &self.name);
        dialect.map_or(Ok(()), |d| d.op(v, self))?;
        let props = match &self.properties {
            Some(Attribute::Dict(xs)) => xs.as_slice(),
            _ => &[],
        };
        let spec = v.opt.spec(&self.name);
        let mut constraints: &[(&str, ods::C<'_>)] = spec.map_or(&[], |s| s.ods);
        if constraints.is_empty()
            && let Some(d) = dialect
        {
            constraints = d.attr_constraints(&self.name);
        }
        for (name, c) in constraints {
            // a unit property unset is `false` in the dictionary of properties
            let unset = |a: &NamedAttr<'_>| matches!((c, &a.value), (ods::C::Unit, Some(Attribute::Bool(false))));
            if let Some(a) = props.iter().find(|a| a.name == *name).filter(|a| !unset(a)).or_else(|| self.attributes.iter().find(|a| a.name == *name))
                && !c.admits(a.value.as_ref())
            {
                return Err(Invalid::AttrConstraint { op: self.name.to_string(), attr: (*name).into() });
            }
        }
        let (ins, outs) = match spec.map_or((None, None), |s| (s.operand_kinds, s.result_kinds)) {
            (None, None) => dialect.map_or((None, None), |d| d.value_kinds(&self.name)),
            ks => ks,
        };
        for (what, ks, tys) in [("operand", ins, &self.ty.inputs), ("result", outs, &self.ty.results)] {
            if let Some(ks) = ks.filter(|ks| ks.len() == tys.len())
                && let Some((index, t)) = tys.iter().enumerate().find(|(i, t)| !ks[*i].admits(t))
            {
                return Err(Invalid::TypeKind { op: self.name.to_string(), what, index, ty: t.to_string() });
            }
        }
        self.properties.verify(v)?;
        self.attributes.verify(v)?;
        self.ty.verify(v)?;
        let isolated = v.opt.traits(&self.name).is_some_and(|t| t.set.is_isolated_from_above);
        v.regions(self.regions.iter().copied(), isolated, false)?;
        let counts = self.results.len();
        let given: Vec<Cow<'x, Type<'x>>> = self.ty.results.iter().map(Cow::Borrowed).collect();
        let typed = counts == given.len();
        let mut tys = given.into_iter().map(Some).chain(core::iter::repeat(None)).map(|t| t.filter(|_| typed));
        let Some(ir) = v.ir else { return Ok(()) };
        let Some(&first) = self.results.first() else { return Ok(()) };
        let starts = ir.names.packs_of(first);
        for (k, s) in starts.iter().enumerate() {
            let end = starts.get(k + 1).map_or(counts, |e| *e as usize);
            let pack: Vec<_> = tys.by_ref().take(end - *s as usize).collect();
            if let Some((name, _)) = v.spelled(self.results[*s as usize]) {
                v.define(name, pack)?;
            }
        }
        Ok(())
    }
}

impl<'x> Verifier<'x> {
    fn block(&mut self, b: BlockId) -> Result<(), Invalid> {
        let Some(ir) = self.ir else { return Ok(()) };
        let node = ir.node(b);
        node.args.verify(self)?;
        for a in &node.args {
            if let Some((name, _)) = self.spelled(a.value) {
                self.define(name, alloc::vec![Some(Cow::Borrowed(&a.ty))])?;
            }
        }
        node.ops.verify(self)
    }
}

impl<'x> Verify<'x> for BlockArg<'x> {
    #[inline]
    fn verify(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        v.loc(&self.loc)?;
        self.ty.verify(v)
    }
}

impl<'x> Verify<'x> for NamedAttr<'x> {
    #[inline]
    fn verify(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        self.value.verify(v)
    }
}

impl<'x> Verify<'x> for FunctionType<'x> {
    #[inline]
    fn verify(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        self.inputs.verify(v)?;
        self.results.verify(v)
    }
}

impl<'x> Verify<'x> for Type<'x> {
    fn verify(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        match self {
            Type::Extended(e) => rules(v.opt, &e.name).map_or(Ok(()), |d| d.ty(v, self))?,
            _ => builtin::Builtin.ty(v, self)?,
        }
        match self {
            Type::Complex(t) => t.verify(v),
            Type::Tuple(ts) => ts.verify(v),
            Type::Function(f) => f.verify(v),
            Type::Shaped(s) => s.verify(v),
            Type::Extended(e) => e.verify(v),
            Type::Integer { .. } | Type::Float(_) | Type::Index | Type::NoneType | Type::Token => Ok(()),
        }
    }
}

impl<'x> Verify<'x> for Shaped<'x> {
    fn verify(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        self.elem.verify(v)?;
        self.extras.verify(v)
    }
}

impl<'x> Verify<'x> for Extended<'x> {
    #[inline]
    fn verify(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        self.params.verify(v)
    }
}

impl<'x> Verify<'x> for Attribute<'x> {
    fn verify(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        match self {
            Attribute::Extended { ext, .. } => owner(v.opt, ext).map_or(Ok(()), |d| d.attr(v, self))?,
            _ => builtin::Builtin.attr(v, self)?,
        }
        match self {
            Attribute::Builtin { ty, .. } | Attribute::Int { ty, .. } | Attribute::Float { ty, .. } | Attribute::Str { ty, .. } => ty.verify(v),
            Attribute::Type(t) => t.verify(v),
            Attribute::Array(xs) => xs.verify(v),
            Attribute::Dict(xs) => xs.verify(v),
            Attribute::DenseArray { ty, .. } => ty.verify(v),
            Attribute::Extended { ext, ty } => {
                if let Some(b) = &ext.body {
                    v.raw_text(b.get(1..).unwrap_or(""))?;
                }
                ext.verify(v)?;
                ty.verify(v)
            }
            Attribute::Unit | Attribute::Bool(_) | Attribute::SymbolRef(_) => Ok(()),
        }
    }
}

/// What a dialect's types, attributes and ops are checked by besides their ODS constraints:
/// MLIR's own dialects' here, a plugin's registered with [`MlirOpt::rules`]
pub trait DialectRules: Send + Sync {
    fn namespace(&self) -> &str;

    #[inline]
    fn ty(&self, _v: &Verifier<'_>, _t: &Type<'_>) -> Result<(), Invalid> {
        Ok(())
    }

    #[inline]
    fn attr(&self, _v: &Verifier<'_>, _a: &Attribute<'_>) -> Result<(), Invalid> {
        Ok(())
    }

    #[inline]
    fn op(&self, _v: &Verifier<'_>, _op: &Operation<'_>) -> Result<(), Invalid> {
        Ok(())
    }

    /// Whether `a` is an element of a `dense<..>` of element type `elem`, a type of this dialect
    /// (`None`: not told)
    #[inline]
    fn dense_element(&self, _elem: &Type<'_>, _a: &Attribute<'_>) -> Option<bool> {
        None
    }

    /// The ODS constraints of op `name`'s inherent attributes, for an op ODS of MLIR's own does
    /// not have (a plugin's)
    #[inline]
    fn attr_constraints(&self, _name: &str) -> &[(&str, ods::C<'_>)] {
        &[]
    }

    /// The kinds of op `name`'s operands and results (`None`: not checked), for an op ODS of
    /// MLIR's own does not have (a plugin's)
    #[inline]
    fn value_kinds(&self, _name: &str) -> (Option<&[ods::K]>, Option<&[ods::K]>) {
        (None, None)
    }
}

const DIALECTS: &[&dyn DialectRules] = &[&acc::Acc, &arm_sve::ArmSve, &builtin::Builtin, &llvm::Llvm, &ptr::Ptr, &quant::Quant, &rocdl::Rocdl, &spirv::Spirv, &tosa::Tosa, &xegpu::XeGpu];

/// The rules of dialect `ns`: MLIR's own, or a plugin's
fn of_dialect<'o>(opt: &'o MlirOpt, ns: &str) -> Option<&'o dyn DialectRules> {
    DIALECTS.iter().copied().find(|d| d.namespace() == ns).or_else(|| opt.dialect_rules(ns))
}

#[inline]
fn rules<'o>(opt: &'o MlirOpt, name: &str) -> Option<&'o dyn DialectRules> {
    of_dialect(opt, name.split_once('.')?.0)
}

fn owner<'o>(opt: &'o MlirOpt, ext: &Extended<'_>) -> Option<&'o dyn DialectRules> {
    rules(opt, &ext.name).or_else(|| ext.body.as_ref().and_then(|_| of_dialect(opt, &ext.name)))
}

impl Extended<'_> {
    /// The name without the dialect's namespace (`complex` of `!test.complex`)
    #[inline]
    pub fn mnemonic(&self) -> &str {
        self.name.split_once('.').map_or(&*self.name, |(_, m)| m)
    }
}

impl MlirOpt {
    #[inline]
    pub fn verify<'x>(&'x self, m: &'x Module<'x>) -> Result<(), Invalid> {
        m.verify(&mut Verifier::new(self))
    }
}

/// Whether attribute `a` meets the ODS constraint of attribute `name` of op `op` (true where MLIR's
/// ODS has none), for a parser deciding whether an optional attribute is there
pub(crate) fn admits_attr(opt: &MlirOpt, op: &str, name: &str, a: &Attribute<'_>) -> bool {
    opt.spec(op).map_or(&[][..], |s| s.ods).iter().find(|(n, _)| *n == name).is_none_or(|(_, c)| c.admits(Some(a)))
}
