//! The IR's data: ids, names and strings, modules and operations, types and attributes, and
//! the verification of an IR

#[allow(unused_imports)]
#[allow(unused_imports)]
use crate::{AffineBin, AffineExpr, AffineMap, ApFloat, ApInt, Attribute, BlockId, Const, Dim, Error, Extended, FloatKind, FunctionType, Id, IntegerSet, IntoStatic, Loc, NamedAttr, OpId, Reborrow, RegionId, Scalar, Sep, Shaped, ShapedKind, Signature, Signedness, Str, StridedLayout, Type, UNKNOWN_LOC, Untyped, ValueId, WideFloat};
use crate::parse::{ParseAttr, ParseExtended};
use mlircontext::SSA;
use crate::op::*;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use crate::parse::Parser;
use alloc::borrow::Cow;
use core::marker::PhantomData;
use core::ptr::NonNull;
use core::hash;
use core::ops;
use alloc::collections::BTreeMap;
use core::ops::Range;
use alloc::string::ToString;

macro_rules! keywords {
    ($($(#[$m:meta])* $vis:vis enum $name:ident { $($var:ident = $s:literal),* $(,)? })*) => {$(
        $(#[$m])*
        #[repr(C)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, ::serde::Serialize, ::serde::Deserialize)]
        $vis enum $name { $($var),* }

        impl ::core::fmt::Display for $name {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str(match self { $(Self::$var => $s),* })
            }
        }

        impl TryFrom<&str> for $name {
            type Error = ();
            #[inline]
            fn try_from(s: &str) -> Result<Self, ()> {
                match s { $($s => Ok(Self::$var),)* _ => Err(()) }
            }
        }
    )*};
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{line}:{col}: {msg}")]
pub struct ParseError {
    pub offset: usize,
    pub line: usize,
    pub col: usize,
    pub msg: String,
}

impl ParseError {
    pub fn at(src: &str, offset: usize, msg: impl Into<String>) -> Self {
        let before = &src[..offset.min(src.len())];
        let line = before.matches('\n').count() + 1;
        let col = offset - before.rfind('\n').map_or(0, |i| i + 1) + 1;
        Self { offset, line, col, msg: msg.into() }
    }

    #[inline]
    pub fn unplaced(offset: usize, msg: impl Into<String>) -> Self {
        Self { offset, line: 0, col: 0, msg: msg.into() }
    }

    pub fn placed(self, src: &str) -> Self {
        match self.line {
            0 => Self::at(src, self.offset, self.msg),
            _ => self,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SymKind {
    Type,
    Attr,
}

impl SymKind {
    pub const fn sigil(self) -> char {
        match self {
            Self::Type => '!',
            Self::Attr => '#',
        }
    }
}

// ---- verifier.rs ----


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

/// Checks the IR of `ssa`: each op in order (its ODS constraints, its traits' rules, its own checks
/// before and after its regions'), its types and attributes by their dialects' checks
pub fn verify<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>) -> Result<(), Invalid> {
    let top: Vec<OpId> = ssa.block_ops(ssa.top()).collect();
    for op in top {
        verify_op(ssa, op)?;
    }
    Ok(())
}

fn verify_op<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Result<(), Invalid> {
    let cx = VerifyCx { ssa, op: Some(op) };
    let name = ssa.name(op);
    let spec = ssa.spec(op);
    let format = O::format_of(name);
    let bad = |why: String| Invalid::DialectOp { op: name.to_string(), why };
    // a value used inside an op isolated from above is defined inside it (`IsolatedFromAbove`: the
    // generic form reads its regions in the scope around it, the verifier refuses what crosses)
    if let Some(iso) = ssa.ancestors(op).find(|a| ssa.spec(*a).traits.set.is_isolated_from_above) {
        let within = |o: OpId| o == iso || ssa.ancestors(o).any(|a| a == iso);
        for v in ssa.operands(op) {
            let inside = match ssa.def(*v) {
                mlircontext::Def::Result(o, _) => o != iso && within(o),
                mlircontext::Def::Arg(b, _) => ssa.block_parent_op(b).is_some_and(within),
                mlircontext::Def::Forward => true,
            };
            if !inside {
                return Err(bad("using value defined outside the region".into()));
            }
        }
    }
    let ins: Vec<Type<'a>> = ssa.operands(op).iter().map(|v| ssa.value_type(*v).clone()).collect();
    let outs: Vec<Type<'a>> = ssa.results(op).iter().map(|v| ssa.value_type(*v).clone()).collect();
    // its types and attributes, by their dialects' checks
    for t in ins.iter().chain(&outs) {
        walk_type(&cx, t)?;
    }
    let props: Vec<NamedAttr<'a>> = format.map_or_else(Vec::new, |f| f.inherent().filter_map(|k| ssa.op(op).prop(k).map(|a| NamedAttr::of(k, a))).collect());
    for a in props.iter().chain(ssa.attrs(op)) {
        if let Some(v) = &a.value {
            walk_attr(&cx, v)?;
        }
    }
    if let Some(f) = format {
        // each property against its ODS constraint
        for (key, c) in f.ods {
            let a = props.iter().find(|a| a.name == *key).or_else(|| ssa.attrs(op).iter().find(|a| a.name == *key));
            let unset = |a: &&NamedAttr<'_>| matches!((c, &a.value), (crate::op::C::Unit, Some(Attribute::Bool(false))));
            if let Some(a) = a.filter(|a| !unset(a))
                && !c.admits(a.value.as_ref())
            {
                return Err(Invalid::AttrConstraint { op: name.to_string(), attr: (*key).into() });
            }
        }
        // the kinds of the operands' and results' types
        for (what, ks, tys) in [("operand", f.operand_kinds, &ins), ("result", f.result_kinds, &outs)] {
            if let Some(ks) = ks.filter(|ks| ks.len() == tys.len())
                && let Some((index, t)) = tys.iter().enumerate().find(|(i, t)| !ks[*i].admits(t))
            {
                return Err(Invalid::TypeKind { op: name.to_string(), what, index, ty: t.to_string() });
            }
        }
        // each group against its ODS type constraint, then the ODS traits relating their types:
        // a group's types are those of its values in the SSA
        let group = |key: &str| -> Option<Vec<Type<'a>>> {
            let field = f.fields.iter().find(|x| x.name == key)?;
            let k = |pick: fn(&crate::op::Role) -> bool| f.fields.iter().filter(|x| pick(&x.role)).position(|x| x.name == key);
            let values = match field.role {
                crate::op::Role::Operand { .. } => ssa.operand_group(op, k(|r| matches!(r, crate::op::Role::Operand { .. }))?),
                crate::op::Role::Type { result: Some(i), .. } => ssa.result_group(op, i),
                _ => return None,
            };
            Some(values.iter().map(|v| ssa.value_type(*v).clone()).collect())
        };
        for (key, c) in f.types {
            let Some(field) = f.fields.iter().find(|x| x.name == *key) else { continue };
            let what = match field.role {
                crate::op::Role::Operand { .. } => "operand",
                crate::op::Role::Type { result: Some(_), .. } => "result",
                // a `TypeAttrOf<..>`: its type
                crate::op::Role::Prop { .. } => {
                    if let Some(NamedAttr { value: Some(Attribute::Type(t)), .. }) = props.iter().find(|a| a.name == *key)
                        && c.admits(t) == Some(false)
                    {
                        return Err(Invalid::AttrConstraint { op: name.to_string(), attr: (*key).into() });
                    }
                    continue;
                }
                _ => continue,
            };
            let index = f.fields.iter().filter(|g| core::mem::discriminant(&g.role) == core::mem::discriminant(&field.role)).position(|g| g.name == field.name).unwrap_or(0);
            if let Some(t) = group(key).unwrap_or_default().iter().find(|t| c.admits(t) == Some(false)) {
                return Err(Invalid::TypeKind { op: name.to_string(), what, index, ty: t.to_string() });
            }
        }
        let one = |key: &str| group(key).filter(|g| g.len() == 1).and_then(|g| g.into_iter().next());
        for (summary, m) in f.matches {
            let holds = match m {
                crate::op::Match::Same(what, names) => {
                    let parts: Vec<Vec<String>> = names.iter().filter_map(|n| group(n)).filter_map(|g| g.iter().map(|t| what.of(t)).collect()).collect();
                    parts.windows(2).all(|w| w[0] == w[1])
                }
                crate::op::Match::With(lhs, rhs, xf) => match (one(lhs), one(rhs)) {
                    (Some(l), Some(r)) => xf.of(&l).is_none_or(|want| want == r.to_string()),
                    _ => true,
                },
            };
            if !holds {
                return Err(bad(format!("failed to verify that {summary}")));
            }
        }
    }
    // MLIR's structural traits on its types
    trait_rules(&spec.traits.set, &ins, &outs).map_err(|why| bad(why.into()))?;
    // the op's own checks
    ssa.op(op).verify(&cx, op)?;
    for &r in ssa.regions(op) {
        for &b in ssa.blocks(r) {
            for &v in ssa.args(b) {
                walk_type(&cx, ssa.value_type(v))?;
            }
            let ops: Vec<OpId> = ssa.block_ops(b).collect();
            for &child in &ops {
                check_parent(ssa, child, spec)?;
            }
            // a terminator ends its block
            if let Some(t) = ops.iter().rev().skip(1).find(|o| ssa.spec(**o).traits.set.is_terminator) {
                return Err(Invalid::DialectOp { op: ssa.name(*t).to_string(), why: "must be the last operation in the parent block".into() });
            }
            // MLIR's `verifyBlock`: unless the op is `NoTerminator`, each block ends with a terminator
            if !spec.traits.set.no_terminator {
                match ops.last() {
                    None => return Err(bad("empty block: expect at least a terminator".into())),
                    Some(last) if !ssa.spec(*last).traits.set.is_terminator => return Err(bad(format!("block with no terminator, has `{}`", ssa.name(*last)))),
                    Some(_) => {}
                }
            }
            for child in ops {
                verify_op(ssa, child)?;
            }
        }
    }
    ssa.op(op).verify_regions(&cx, op)
}

/// `HasParent`: an op that asks for a parent among some ops is in one of them
fn check_parent<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, child: OpId, parent: &mlircontext::OpSpec) -> Result<(), Invalid> {
    let parents = ssa.spec(child).traits.parents;
    if parents.is_empty() || parents.iter().any(|p| p().name == parent.name) {
        return Ok(());
    }
    let names: Vec<&str> = parents.iter().map(|p| p().name).collect();
    Err(Invalid::DialectOp { op: ssa.name(child).to_string(), why: format!("expects parent op {}'{}'", if names.len() > 1 { "to be one of " } else { "" }, names.join("', '")) })
}

fn walk_type<'a, O: crate::Registry<'a>>(cx: &VerifyCx<'_, 'a, O>, t: &Type<'_>) -> Result<(), Invalid> {
    match O::verify_type(cx, t) {
        Some(r) => r?,
        None if !matches!(t, Type::Extended(_)) => Builtin::verify_type(cx, t)?,
        None => {}
    }
    match t {
        Type::Complex(t) => walk_type(cx, t),
        Type::Tuple(ts) => ts.iter().try_for_each(|t| walk_type(cx, t)),
        Type::Function(f) => f.inputs.iter().chain(&f.results).try_for_each(|t| walk_type(cx, t)),
        Type::Shaped(s) => {
            walk_type(cx, &s.elem)?;
            s.extras.iter().try_for_each(|a| walk_attr(cx, a))
        }
        Type::Extended(e) => e.params.iter().try_for_each(|a| walk_attr(cx, a)),
        Type::Integer { .. } | Type::Float(_) | Type::Index | Type::NoneType | Type::Token => Ok(()),
    }
}

fn walk_attr<'a, O: crate::Registry<'a>>(cx: &VerifyCx<'_, 'a, O>, a: &Attribute<'_>) -> Result<(), Invalid> {
    match O::verify_attr(cx, a) {
        Some(r) => r?,
        None if !matches!(a, Attribute::Extended { .. }) => Builtin::verify_attr(cx, a)?,
        None => {}
    }
    match a {
        Attribute::Builtin { ty, .. } | Attribute::Int { ty, .. } | Attribute::Float { ty, .. } | Attribute::Str { ty, .. } => ty.as_ref().map_or(Ok(()), |t| walk_type(cx, t)),
        Attribute::Type(t) => walk_type(cx, t),
        Attribute::Array(xs) => xs.iter().try_for_each(|x| walk_attr(cx, x)),
        Attribute::Dict(xs) => xs.iter().filter_map(|x| x.value.as_ref()).try_for_each(|x| walk_attr(cx, x)),
        Attribute::DenseArray { ty, .. } => walk_type(cx, ty),
        Attribute::Extended { ext, ty } => {
            ext.params.iter().try_for_each(|x| walk_attr(cx, x))?;
            ty.as_ref().map_or(Ok(()), |t| walk_type(cx, t))
        }
        Attribute::Unit | Attribute::Bool(_) | Attribute::SymbolRef(_) => Ok(()),
    }
}

/// What the checks of an op, a type or an attribute see of the IR around it: the SSA, the op
/// checked, the ops holding it, the symbols in scope
pub struct VerifyCx<'v, 'a, O> {
    ssa: &'v SSA<'a, O>,
    op: Option<OpId>,
}

impl<'v, 'a, O: crate::Registry<'a>> VerifyCx<'v, 'a, O> {
    /// The IR checked
    #[inline]
    pub fn ssa(&self) -> &'v SSA<'a, O> {
        self.ssa
    }

    /// The op checked (`None`: a type or attribute checked outside an op)
    #[inline]
    pub fn op(&self) -> Option<OpId> {
        self.op
    }

    /// The ops whose regions hold the op checked, the innermost first
    pub fn parents(&self) -> Vec<OpId> {
        self.op.map_or_else(Vec::new, |op| self.ssa.ancestors(op).collect())
    }

    /// MLIR's `getDefiningOp`: `None` of a block's argument
    #[inline]
    pub fn producer(&self, v: ValueId) -> Option<OpId> {
        self.ssa.defining_op(v)
    }

    /// MLIR's `lookupNearestSymbolFrom`: the op named `name` (its `sym_name`) in the nearest symbol
    /// table around the op checked
    pub fn nearest_symbol(&self, name: &str) -> Option<OpId> {
        let ssa = self.ssa;
        let named = |o: &OpId| matches!(ssa.op(*o).prop("sym_name"), Some(Attribute::Str { lit, .. }) if lit == name);
        match self.parents().into_iter().find(|p| ssa.spec(*p).traits.set.symbol_table) {
            Some(table) => ssa.regions(table).iter().flat_map(|r| ssa.blocks(*r)).flat_map(|b| ssa.block_ops(*b)).find(named),
            // the ops of the text are in the implicit module, the top block: a symbol table too
            None => ssa.block_ops(ssa.top()).find(named),
        }
    }

    /// The checks `why` of the op checked, a failure an [`Invalid::DialectOp`]
    pub fn check(&self, why: impl FnOnce(&Self, OpId) -> Result<(), String>) -> Result<(), Invalid> {
        let Some(op) = self.op else { return Ok(()) };
        why(self, op).map_err(|why| Invalid::DialectOp { op: self.ssa.name(op).to_string(), why })
    }
}

/// An op's own checks (MLIR's `hasVerifier` / `hasRegionVerifier`): those its declaration, its
/// traits and its interfaces do not make. `#[mlir::op(.., verifier)]` calls them
pub trait VerifyOp<'a> {
    /// Before its regions are checked (MLIR's `verify()`)
    #[inline]
    fn verify<O: crate::Registry<'a>>(&self, cx: &VerifyCx<'_, 'a, O>, op: OpId) -> Result<(), Invalid> {
        let _ = (cx, op);
        Ok(())
    }

    /// After the ops of its regions are checked (MLIR's `verifyRegions()`)
    #[inline]
    fn verify_regions<O: crate::Registry<'a>>(&self, cx: &VerifyCx<'_, 'a, O>, op: OpId) -> Result<(), Invalid> {
        let _ = (cx, op);
        Ok(())
    }
}

/// A dialect's checks of its own types and attributes (`#[mlir::dialect(.., verifier)]` writes its
/// own; without, they check nothing)
pub trait VerifyDialect {
    #[inline]
    fn verify_type<'a, O: crate::Registry<'a>>(cx: &VerifyCx<'_, 'a, O>, t: &Type<'_>) -> Result<(), Invalid> {
        let _ = (cx, t);
        Ok(())
    }

    #[inline]
    fn verify_attr<'a, O: crate::Registry<'a>>(cx: &VerifyCx<'_, 'a, O>, a: &Attribute<'_>) -> Result<(), Invalid> {
        let _ = (cx, a);
        Ok(())
    }

    /// Whether `a` is an element of a `dense<..>` of element type `elem`, a type of this dialect
    /// (`None`: not told)
    #[inline]
    fn dense_element(elem: &Type<'_>, a: &Attribute<'_>) -> Option<bool> {
        let _ = (elem, a);
        None
    }
}

/// A type's shape as MLIR's shape checks see it: `None` of a scalar
#[derive(PartialEq)]
enum Shape {
    Scalar,
    Unranked,
    /// Each dim, `None` dynamic; whether a dim is scalable
    Ranked(Vec<Option<i64>>, bool),
}

impl Shape {
    /// `None`: a dialect's type, which may be shaped
    fn of(t: &Type<'_>) -> Option<Self> {
        match t {
            Type::Extended(_) => None,
            Type::Shaped(s) => Some(match &s.shape {
                None => Shape::Unranked,
                Some(ds) => Shape::Ranked(
                    ds.iter().map(|d| match d {
                        Dim::Static(k) | Dim::Scalable(k) => Some(*k),
                        Dim::Dynamic => None,
                    }).collect(),
                    ds.iter().any(|d| matches!(d, Dim::Scalable(_))),
                ),
            }),
            _ => Some(Shape::Scalar),
        }
    }

    /// MLIR's `verifyCompatibleShapes` of a list (`None`: not known)
    fn compatible(tys: &[&Type<'_>]) -> Option<bool> {
        let shapes: Vec<Shape> = tys.iter().map(|t| Shape::of(t)).collect::<Option<_>>()?;
        let scalars = shapes.iter().filter(|s| **s == Shape::Scalar).count();
        if scalars == shapes.len() {
            return Some(true);
        }
        if scalars > 0 {
            return Some(false);
        }
        // scalable vectors with others
        let scalable = tys.iter().filter(|t| matches!(Shape::of(t), Some(Shape::Ranked(_, true)))).count();
        if scalable > 0 && scalable < tys.len() {
            return Some(false);
        }
        let ranked: Vec<&Vec<Option<i64>>> = shapes.iter().filter_map(|s| if let Shape::Ranked(d, _) = s { Some(d) } else { None }).collect();
        let Some(first) = ranked.first() else { return Some(true) };
        if ranked.iter().any(|d| d.len() != first.len()) {
            return Some(false);
        }
        Some((0..first.len()).all(|i| {
            let mut fixed = ranked.iter().filter_map(|d| d[i]);
            let one = fixed.next();
            fixed.all(|k| Some(k) == one)
        }))
    }

    /// MLIR's `verifyCompatibleShape` of two
    fn compatible_pair(a: &Type<'_>, b: &Type<'_>) -> Option<bool> {
        Some(match (Shape::of(a)?, Shape::of(b)?) {
            (Shape::Scalar, Shape::Scalar) => true,
            (Shape::Scalar, _) | (_, Shape::Scalar) => false,
            (Shape::Unranked, _) | (_, Shape::Unranked) => true,
            (Shape::Ranked(x, _), Shape::Ranked(y, _)) => x.len() == y.len() && x.iter().zip(&y).all(|(p, q)| p.is_none() || q.is_none() || p == q),
        })
    }
}

/// MLIR's `verifyCompatibleShape` of two types (`None`: not known, as of a dialect's type)
#[inline]
pub(crate) fn compatible_shape(a: &Type<'_>, b: &Type<'_>) -> Option<bool> {
    Shape::compatible_pair(a, b)
}

/// `getElementTypeOrSelf`, as text (`None`: a dialect's type, which may be shaped)
fn element_of(t: &Type<'_>) -> Option<String> {
    match t {
        Type::Extended(_) => None,
        t => Some(t.element_type().to_string()),
    }
}

/// The checks of MLIR's structural op traits (`OpTrait::impl::verifySame..`) on an op's operand
/// and result types
fn trait_rules(t: &crate::TraitSet, ins: &[Type<'_>], outs: &[Type<'_>]) -> Result<(), &'static str> {
    // (`verifyAtLeastNOperands(op, 1)` / `verifyAtLeastNResults(op, 1)` first)
    let one_in = t.same_operands_shape || t.same_operands_and_result_shape || t.same_operands_element_type || t.same_operands_and_result_element_type || t.same_operands_and_result_type || t.same_operands_and_result_rank;
    let one_out = t.same_operands_and_result_shape || t.same_operands_and_result_element_type || t.same_operands_and_result_type;
    if one_in && ins.is_empty() {
        return Err("expected 1 or more operands, but found 0");
    }
    if one_out && outs.is_empty() {
        return Err("expected 1 or more results, but found 0");
    }
    let all: Vec<&Type<'_>> = ins.iter().chain(outs).collect();
    let fail = |c: Option<bool>| c == Some(false);
    if t.same_type_operands && ins.windows(2).any(|w| w[0] != w[1]) {
        return Err("requires all operands to have the same type");
    }
    if t.same_operands_shape && !ins.is_empty() && fail(Shape::compatible(&ins.iter().collect::<Vec<_>>())) {
        return Err("requires the same shape for all operands");
    }
    if t.same_operands_and_result_shape && !ins.is_empty() && !outs.is_empty() && fail(Shape::compatible(&all)) {
        return Err("requires the same shape for all operands and results");
    }
    // the element types, where each is known
    let elems = |tys: &[&Type<'_>]| -> Option<Vec<String>> { tys.iter().map(|t| element_of(t)).collect() };
    if t.same_operands_element_type && !ins.is_empty()
        && let Some(es) = elems(&ins.iter().collect::<Vec<_>>())
        && es.windows(2).any(|w| w[0] != w[1])
    {
        return Err("requires the same element type for all operands");
    }
    if t.same_operands_and_result_element_type && !ins.is_empty() && !outs.is_empty()
        && let Some(es) = elems(&all)
        && es.windows(2).any(|w| w[0] != w[1])
    {
        return Err("requires the same element type for all operands and results");
    }
    if t.same_operands_and_result_type && !ins.is_empty() && !outs.is_empty() {
        let first = &outs[0];
        for other in outs[1..].iter().chain(ins) {
            let same_elem = match (element_of(first), element_of(other)) {
                (Some(a), Some(b)) => a == b,
                _ => true,
            };
            if !same_elem || fail(Shape::compatible_pair(other, first)) {
                return Err("requires the same type for all operands and results");
            }
        }
    }
    if t.same_operands_and_result_rank {
        let rank = |ty: &Type<'_>| match Shape::of(ty) {
            Some(Shape::Ranked(d, _)) => Some(d.len()),
            _ => None,
        };
        let (ri, ro): (Vec<usize>, Vec<usize>) = (ins.iter().filter_map(rank).collect(), outs.iter().filter_map(rank).collect());
        if let Some(r) = ri.first().or(ro.first()) {
            if ri.iter().any(|x| x != r) {
                return Err("operands don't have matching ranks");
            }
            if ro.iter().any(|x| x != r) {
                return Err("result type has different rank than operands");
            }
        }
    }
    if t.results_are_float_like && outs.iter().any(|o| {
        let e = match o {
            Type::Shaped(s) if s.kind != ShapedKind::MemRef => &*s.elem,
            o => o,
        };
        !matches!(e, Type::Float(_) | Type::Extended(_))
    }) {
        return Err("requires a floating point type");
    }
    Ok(())
}

/// `HasParent`: `child` in an op named `parent` where its traits ask for one of some ops
// ---- verifier/builtin.rs ----

pub(super) struct Builtin;

#[derive(Clone, Copy, Default)]
struct Literals {
    float: bool,
    int: bool,
    bool: bool,
}

impl core::ops::BitOr for Literals {
    type Output = Self;
    #[inline]
    fn bitor(self, o: Self) -> Self {
        Self { float: self.float | o.float, int: self.int | o.int, bool: self.bool | o.bool }
    }
}

keywords! {
    enum Keyword {
        AffineMap = "affine_map",
        AffineSet = "affine_set",
        Dense = "dense",
    }
}

impl Keyword {
    fn dense_hex(hex: &str, ty: Option<&Type<'_>>) -> bool {
        let Some(digits) = hex.strip_prefix("0x").filter(|d| !d.is_empty() && d.len() % 2 == 0 && d.bytes().all(|c| c.is_ascii_hexdigit())) else { return false };
        let bytes = match ty.map(Type::element_type) {
            Some(Type::Complex(t)) => t.bit_width().map(|w| 2 * w.div_ceil(8)),
            Some(t) => t.bit_width().filter(|w| *w > 1).map(|w| w.div_ceil(8)),
            None => None,
        };
        match (bytes, ty.and_then(Type::element_count)) {
            (Some(b), Some(n)) => [b as usize, b as usize * n].contains(&(digits.len() / 2)),
            _ => true,
        }
    }

    fn literal(text: &str) -> Result<(Option<Vec<usize>>, Literals), ()> {
        let text = text.trim();
        let Some(inner) = text.strip_prefix('[').and_then(|t| t.strip_suffix(']')) else {
            if let Some(pair) = text.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
                return Ok((None, pair.split(',').try_fold(Literals::default(), |acc, x| Self::literal(x).map(|(_, l)| acc | l))?));
            }
            let digits = text.strip_prefix('-').unwrap_or(text);
            let number = digits.starts_with(|c: char| c.is_ascii_digit()) && !digits.starts_with("0x");
            let float = number && digits.contains(['.', 'e', 'E']);
            return Ok((None, Literals { float, int: number && !float, bool: matches!(text, "true" | "false") }));
        };
        let mut items = Vec::new();
        let (mut depth, mut start, mut quoted) = (0i32, 0, false);
        for (i, c) in inner.char_indices() {
            match c {
                '"' => quoted = !quoted,
                _ if quoted => {}
                '[' | '(' => depth += 1,
                ']' | ')' => depth -= 1,
                ',' if depth == 0 => {
                    items.push(&inner[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        if !inner.trim().is_empty() {
            items.push(&inner[start..]);
        }
        let mut shape: Option<Option<Vec<usize>>> = None;
        let mut kinds = Literals::default();
        for item in &items {
            let (s, l) = Self::literal(item)?;
            kinds = kinds | l;
            match &shape {
                Some(prev) if *prev != s => return Err(()),
                Some(_) => {}
                None => shape = Some(s),
            }
        }
        let mut out = alloc::vec![items.len()];
        out.extend(shape.flatten().unwrap_or_default());
        Ok((Some(out), kinds))
    }

    fn dense_literal(body: &str, ty: Option<&Type<'_>>) -> bool {
        let body: String = body.lines().map(|l| l.split_once("//").map_or(l, |(code, _)| code)).collect::<Vec<_>>().join("\n");
        let Ok((shape, kinds)) = Self::literal(&body) else { return false };
        let elem = match ty {
            Some(Type::Extended(e)) => e.shaped_elem(),
            Some(t) => Some(t.element_type().owned()),
            None => None,
        };
        let float_elem = match &elem {
            Some(Type::Complex(t)) => matches!(**t, Type::Float(_)),
            Some(t) => matches!(t, Type::Float(_)),
            None => false,
        };
        if float_elem && (kinds.int || kinds.bool) || kinds.float && matches!(elem, Some(Type::Integer { .. } | Type::Index)) {
            return false;
        }
        let Some(Type::Shaped(s)) = ty else { return true };
        let Some(dims) = s.shape.as_ref().and_then(|d| d.iter().map(|d| if let crate::Dim::Static(n) = d { usize::try_from(*n).ok() } else { None }).collect::<Option<Vec<usize>>>()) else { return true };
        shape.is_none_or(|sh| sh == dims || (dims.is_empty() && sh.is_empty()))
    }

    fn numeric(ty: Option<&Type<'_>>) -> bool {
        let elem = match ty {
            Some(Type::Extended(e)) if e.name.contains('.') => e.shaped_elem(),
            Some(t) => Some(t.element_type().owned()),
            None => None,
        };
        matches!(elem, Some(Type::Integer { .. } | Type::Float(_) | Type::Index | Type::Complex(_)))
    }

    fn dense_typed(inner: &str) -> Option<bool> {
        let mut p = Parser::<crate::parse::NoOps>::new(inner);
        p.ws();
        if p.rest().starts_with('(') {
            return None;
        }
        let save = p.pos();
        let Ok(ty) = p.ty() else {
            p.seek(save);
            return None;
        };
        let Type::Shaped(s) = &ty else { return Some(false) };
        let Some(dims) = s.shape.as_ref().and_then(|d| d.iter().map(|d| if let crate::Dim::Static(n) = d { Some(*n) } else { None }).collect::<Option<Vec<i64>>>()) else {
            return Some(false);
        };
        let ok = (|| {
            p.expect(":")?;
            let mut elems = Vec::new();
            p.ws();
            if p.rest().starts_with('[') && !dims.is_empty() {
                Self::dense_elements(&mut p, &dims, &mut elems)?;
            } else {
                elems.push(p.attr()?);
            }
            p.ws();
            if p.rest().is_empty() { Ok(elems) } else { p.err("expected '>' to close dense attribute") }
        })();
        let Ok(elems) = ok else { return Some(false) };
        elems.iter().map(|a| Self::converts(&s.elem, a)).collect::<Option<Vec<bool>>>().map(|ok| ok.into_iter().all(|x| x))
    }

    fn dense_elements<'a>(p: &mut Parser<'a, '_>, dims: &[i64], out: &mut Vec<Attribute<'a>>) -> crate::R<()> {
        let Some((&n, inner)) = dims.split_first() else {
            out.push(p.attr()?);
            return Ok(());
        };
        p.expect("[")?;
        let mut count = 0;
        if !p.eat("]") {
            loop {
                Self::dense_elements(p, inner, out)?;
                count += 1;
                if !p.eat(",") {
                    break;
                }
            }
            p.expect("]")?;
        }
        if count != n {
            return p.err(alloc::format!("expected {n} elements in dimension, got {count}"));
        }
        Ok(())
    }

    fn converts(elem: &Type<'_>, a: &Attribute<'_>) -> Option<bool> {
        Some(match elem {
            Type::Integer { .. } | Type::Index => matches!(a, Attribute::Int { ty: Some(t), .. } if t == elem),
            Type::Float(_) => matches!(a, Attribute::Float { ty: Some(t), .. } if t == elem),
            Type::Complex(e) => match a {
                Attribute::Array(xs) if xs.len() == 2 => xs.iter().all(|x| Self::converts(e, x) == Some(true)),
                _ => false,
            },
            // a dialect's own element type: its rules tell
            // (a dialect's `VerifyDialect::dense_element`, once registries offer it)
            Type::Extended(_) => return None,
            _ => return None,
        })
    }

    fn verify(self, body: &str, ty: Option<&Type<'_>>) -> Result<(), Invalid> {
        let inner = body.trim().strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body);
        match self {
            Keyword::AffineMap => AffineMap::parse(inner).map(drop).ok_or_else(|| Invalid::AffineMap(body.into())),
            Keyword::AffineSet => IntegerSet::parse(inner).map(drop).ok_or_else(|| Invalid::AffineSet(body.into())),
            Keyword::Dense => match inner.trim().strip_prefix('"').and_then(|h| h.strip_suffix('"')) {
                Some(hex) if ty.map(Type::element_type).is_some_and(|t| matches!(t, Type::Integer { .. } | Type::Float(_) | Type::Index | Type::Complex(_))) && !Self::dense_hex(hex, ty) => Err(Invalid::DenseHex(body.into())),
                Some(_) => Ok(()),
                None if Self::dense_typed(inner) == Some(false) => Err(Invalid::DenseLiteral(body.into())),
                None if !inner.trim().is_empty() && Self::numeric(ty) && !Self::dense_literal(inner, ty) => Err(Invalid::DenseLiteral(body.into())),
                None => Ok(()),
            },
        }
    }
}

impl Builtin {
    fn fits(lit: &str, s: crate::Signedness, width: u32) -> bool {
        let (neg, digits) = lit.strip_prefix('-').map_or((false, lit), |d| (true, d));
        let Some(v) = (match digits.strip_prefix("0x") {
            Some(h) => u128::from_str_radix(h, 16).ok(),
            None => digits.parse::<u128>().ok(),
        }) else {
            return width >= 128;
        };
        if width >= 127 {
            return true;
        }
        let (umax, smax) = ((1u128 << width) - 1, if width == 0 { 0 } else { (1u128 << (width - 1)) - 1 });
        let smin = if width == 0 { 0 } else { 1u128 << (width - 1) };
        match (s, neg) {
            (crate::Signedness::Unsigned, true) => v == 0,
            (crate::Signedness::Unsigned, false) => v <= umax,
            (crate::Signedness::Signed, true) => v <= smin,
            (crate::Signedness::Signed, false) => v <= smax,
            (crate::Signedness::Signless, true) => v <= smin,
            (crate::Signedness::Signless, false) => v <= umax,
        }
    }

    fn float_bits(lit: &str, width: u32) -> bool {
        let Some(hex) = lit.strip_prefix("0x") else { return false };
        let digits = hex.trim_start_matches('0');
        let top = digits.chars().next().and_then(|c| c.to_digit(16)).map_or(0, |d| 32 - d.leading_zeros());
        (digits.len() as u32).saturating_sub(1) * 4 + top <= width
    }

    pub(super) fn same(a: &Type<'_>, b: &Type<'_>) -> bool {
        a == b || Self::canonical(a) == Self::canonical(b)
    }

    fn canonical(t: &Type<'_>) -> String {
        let text = match t {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => {
                let identity = |a: &Attribute<'_>| AffineMap::try_from(a).is_ok_and(|m| m.syms == 0 && m.is_identity());
                let mut extras: Vec<String> = s.extras.iter().filter(|a| !identity(a)).map(|a| match a {
                    Attribute::Int { lit, ty: None | Some(Type::Integer { width: 64, .. }) } => lit.to_string(),
                    a => a.to_string(),
                }).collect();
                if extras.last().is_some_and(|m| m == "0") {
                    extras.pop();
                }
                let shaped = Type::Shaped(alloc::boxed::Box::new(crate::Shaped { extras: Vec::new(), ..*s.clone() })).to_string();
                let head = shaped.strip_suffix('>').unwrap_or(&shaped);
                alloc::format!("{head}{}>", extras.iter().map(|e| alloc::format!(",{e}")).collect::<String>())
            }
            t => t.to_string(),
        };
        let text = text.chars().filter(|c| !c.is_whitespace()).collect::<String>().replace(",offset:0>", ">");
        #[cfg(feature = "dialect.quant")]
        return crate::dialects::quant::Quant::canonical(&text);
        #[cfg(not(feature = "dialect.quant"))]
        text
    }
}

impl Builtin {
    fn verify_type<'a, O: crate::Registry<'a>>(_: &VerifyCx<'_, 'a, O>, t: &Type<'_>) -> Result<(), Invalid> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::Vector && matches!(*s.elem, Type::Shaped(_) | Type::Function(_) | Type::Tuple(_) | Type::NoneType | Type::Token | Type::Complex(_)) => Err(Invalid::VectorElement(s.elem.to_string())),
            _ => Ok(()),
        }
    }

    fn verify_attr<'a, O: crate::Registry<'a>>(_: &VerifyCx<'_, 'a, O>, a: &Attribute<'_>) -> Result<(), Invalid> {
        match a {
            Attribute::Builtin { name, body, ty } => Keyword::try_from(&**name).map_or(Ok(()), |k| k.verify(body, ty.as_ref())),
            Attribute::Int { lit, ty: Some(t @ Type::Float(_)) } if !Self::float_bits(lit, t.bit_width().unwrap_or(128)) => Err(Invalid::FloatLiteral(a.to_string())),
            Attribute::Float { ty: Some(t), .. } if !matches!(t, Type::Float(_)) && !matches!(t, Type::Extended(e) if !e.name.contains('.')) => Err(Invalid::FloatType(a.to_string())),
            Attribute::Int { lit, ty: Some(Type::Integer { signedness, width }) } if !Self::fits(lit, *signedness, *width) => Err(Invalid::IntRange(a.to_string())),
            Attribute::DenseArray { ty, .. } if !matches!(ty, Type::Integer { .. } | Type::Float(_)) => Err(Invalid::DenseArrayType(ty.to_string())),
            Attribute::DenseArray { ty, .. } if ty.bit_width().is_some_and(|w| w > 1 && w % 8 != 0) => Err(Invalid::DenseArrayWidth(ty.to_string())),
            _ => Ok(()),
        }
    }
}
