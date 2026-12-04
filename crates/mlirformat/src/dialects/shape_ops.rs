//! The shape ops of a custom form of MLIR's C++

use crate::common::{Attribute, Op, Parse, Print, Str, Type};
use crate::mlir;
use crate::parser::{Parser, R};
use crate::printer::{Printer, Sep};
use crate::{RegionId, ValueId};
use alloc::vec::Vec;
use core::fmt::{self, Write};

/// `shape.assuming %w -> (types) { .. } {attrs}`: the terminator left out where nothing is yielded
#[mlir::op("shape.assuming", custom, results(results), traits(HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::shape::AssumingYieldOp))]
pub struct AssumingOp<'a> {
    #[slot(witness_ty)]
    pub witness: ValueId,
    #[region(name = "doRegion")]
    pub do_region: RegionId,
    #[dtype(is = "!shape.witness")]
    pub witness_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

impl Print for AssumingOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.witness)?;
        if !self.results.is_empty() {
            write!(p, " -> ({})", Sep(&self.results, ", "))?;
        }
        p.write_char(' ')?;
        if self.results.is_empty() {
            p.region_body(self.do_region, "shape.assuming_yield")?;
        } else {
            p.region(self.do_region, false)?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for AssumingOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let witness = p.value()?;
        let results = if p.eat("->") { p.results_ty()? } else { Vec::new() };
        let do_region = p.region()?;
        p.close_region(do_region, "shape.assuming_yield");
        let witness_ty = Type::try_from("!shape.witness").or_else(|e| p.err(e.msg))?;
        let op = AssumingOp { witness, do_region, witness_ty, results, attrs: p.opt_dict()?, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `shape.const_shape [1, 2] : tensor<2xindex>` (Shape.cpp): the extents of the `dense<..>` index
/// tensor the op holds
#[mlir::op("shape.const_shape", custom, results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct ConstShapeOp<'a> {
    pub shape: Attribute<'a>,
    pub result: Type<'a>,
}

impl ConstShapeOp<'_> {
    /// The extents of `dense<[1, 2]> : tensor<2xindex>`, of a splat `dense<1> : tensor<2xindex>`
    fn extents(&self) -> Option<Vec<i128>> {
        let Attribute::Builtin { name, body, ty: Some(Type::Shaped(s)) } = &self.shape else { return None };
        if name != "dense" {
            return None;
        }
        let Some([crate::common::Dim::Static(n)]) = s.shape.as_deref() else { return None };
        let n = usize::try_from(*n).ok()?;
        let inner = body.strip_prefix('<')?.strip_suffix('>')?.trim();
        if inner.is_empty() {
            return (n == 0).then(Vec::new);
        }
        match inner.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            Some(list) if list.trim().is_empty() => (n == 0).then(Vec::new),
            Some(list) => list.split(',').map(|x| x.trim().parse().ok()).collect::<Option<Vec<i128>>>().filter(|v| v.len() == n),
            None => Some(alloc::vec![inner.parse().ok()?; n]),
        }
    }
}

impl Print for ConstShapeOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Some(extents) = self.extents() else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.attr_dict("", &self.attrs, &["shape"])?;
        write!(p, "[{}] : {}", Sep(&extents, ", "), self.result)?;
        p.loc(&self.loc)
    }
}

impl Parse for ConstShapeOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let attrs = p.opt_dict()?;
        p.expect("[")?;
        let extents = p.list("]", |p| {
            let neg = p.eat("-");
            let n: i128 = p.number()?;
            Ok(if neg { -n } else { n })
        })?;
        p.expect(":")?;
        let result = p.ty()?;
        let n = i64::try_from(extents.len()).unwrap_or(i64::MAX);
        let ty = Type::Shaped(alloc::boxed::Box::new(crate::common::Shaped { kind: crate::common::ShapedKind::Tensor, shape: Some(alloc::vec![crate::common::Dim::Static(n)]), elem: alloc::boxed::Box::new(Type::Index), extras: Vec::new() }));
        let body = match extents.as_slice() {
            [] => alloc::string::String::from("<>"),
            [first, rest @ ..] if rest.iter().all(|v| v == first) => alloc::format!("<{first}>"),
            _ => alloc::format!("<[{}]>", Sep(&extents, ", ")),
        };
        let shape = Attribute::Builtin { name: Str::Borrowed("dense"), body: Str::Owned(body), ty: Some(ty) };
        let op = ConstShapeOp { shape, result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `shape.reduce(%shape, %a, %b) : t -> (u, v) { ^bb0(..): .. } {attrs}` (Shape.cpp): the init
/// values the result types, `, ` after the shape even with none
#[mlir::op("shape.reduce", custom, results(result), traits(SingleBlock, SingleBlockImplicitTerminator = crate::dialects::shape::YieldOp))]
pub struct ReduceOp<'a> {
    #[slot(shape_ty)]
    pub shape: ValueId,
    #[slot(init_vals_ty, name = "initVals")]
    pub init_vals: Vec<ValueId>,
    pub region: RegionId,
    pub shape_ty: Type<'a>,
    pub init_vals_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

impl Print for ReduceOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char('(')?;
        p.value(self.shape)?;
        p.write_str(", ")?;
        p.values(&self.init_vals, ", ")?;
        write!(p, ") : {}", self.shape_ty)?;
        if !self.result.is_empty() {
            p.write_str(" -> ")?;
            p.arrow_types(&self.result)?;
        }
        p.write_char(' ')?;
        p.region(self.region, true)?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for ReduceOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        p.expect("(")?;
        let shape = p.value()?;
        let mut init_vals = Vec::new();
        while p.eat(",") {
            if p.at(b')') {
                break;
            }
            init_vals.push(p.value()?);
        }
        p.expect(")")?;
        p.expect(":")?;
        let shape_ty = p.ty()?;
        let result = if p.eat("->") { p.arrow_types()? } else { Vec::new() };
        if result.len() != init_vals.len() {
            return p.err(alloc::format!("{} operands present, but expected {}", init_vals.len(), result.len()));
        }
        let region = p.region()?;
        let attrs = p.opt_dict()?;
        let op = ReduceOp { shape, init_vals, region, shape_ty, init_vals_ty: result.clone(), result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
