//! The memref ops of a custom form of MLIR's C++

use crate::common::{Attribute, Op, Parse, Print, Type};
use crate::mlir;
use crate::parser::{Parser, R};
use crate::printer::{Printer, Sep};
use crate::{RegionId, ValueId};
use alloc::vec::Vec;
use core::fmt::{self, Write};

/// `memref.alloca_scope -> (types) { .. } {attrs}` (MemRefOps.cpp): the terminator left out
/// where nothing is returned
#[mlir::op("memref.alloca_scope", custom, results(results), traits(AutomaticAllocationScope, HasRecursiveMemoryEffects, NoRegionArguments, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::memref::AllocaScopeReturnOp))]
pub struct AllocaScopeOp<'a> {
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
    pub results: Vec<Type<'a>>,
}

impl Print for AllocaScopeOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        if !self.results.is_empty() {
            write!(p, " -> ({})", Sep(&self.results, ", "))?;
        }
        p.write_char(' ')?;
        if self.results.is_empty() {
            p.region_body(self.body_region, "memref.alloca_scope.return")?;
        } else {
            p.region(self.body_region, false)?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for AllocaScopeOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let results = if p.eat("->") { p.results_ty()? } else { Vec::new() };
        let body_region = p.region()?;
        p.close_region(body_region, "memref.alloca_scope.return");
        let op = AllocaScopeOp { body_region, results, attrs: p.opt_dict()?, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `memref.transpose %in (d0, d1) -> (d1, d0) {attrs} : t to u` (MemRefOps.cpp): the
/// permutation a bare affine map
#[mlir::op("memref.transpose", custom, results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TransposeOp<'a> {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    pub permutation: Attribute<'a>,
    pub in_ty: Type<'a>,
    pub result: Type<'a>,
}

impl Print for TransposeOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.in_)?;
        let map = super::hand::map_shown(p, &self.permutation).ok_or(fmt::Error)?;
        write!(p, " {map}")?;
        p.attr_dict("", &self.attrs, &["permutation"])?;
        write!(p, " : {} to {}", self.in_ty, self.result)?;
        p.loc(&self.loc)
    }
}

impl Parse for TransposeOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let in_ = p.value()?;
        p.ws();
        let dims = p.group()?;
        p.expect("->")?;
        p.ws();
        let results = p.group()?;
        let permutation = super::hand::map_attr(p, &alloc::format!("{dims} -> {results}"));
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let in_ty = p.ty()?;
        p.expect_lit("to")?;
        let result = p.ty()?;
        let op = TransposeOp { in_, permutation, in_ty, result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `memref.dma_start %src[..], %dst[..], %n, %tag[..][, %stride, %per] {attrs} : src, dst, tag`
/// (MemRefOps.cpp): one operand list, split by the ranks of the three memrefs
#[mlir::op("memref.dma_start", custom)]
pub struct DmaStartOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}

/// The rank of memref `t`
fn rank(t: &Type<'_>) -> Option<usize> {
    t.shape().map(<[_]>::len)
}

/// `%v[%i, %j]`
fn subscript(p: &mut Parser<'_, '_>) -> R<(ValueId, Vec<ValueId>)> {
    let v = p.value()?;
    p.expect("[")?;
    let idx = p.list("]", Parser::value)?;
    Ok((v, idx))
}

impl Print for DmaStartOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (vs, ts) = (&self.operands, &self.operands_ty);
        let split = || -> Option<_> {
            let src = rank(ts.first()?)?;
            let dst_at = 1 + src;
            let dst = rank(ts.get(dst_at)?)?;
            let n_at = dst_at + 1 + dst;
            let tag_at = n_at + 1;
            let tag = rank(ts.get(tag_at)?)?;
            let end = tag_at + 1 + tag;
            (vs.len() == end || vs.len() == end + 2).then_some([0, dst_at, n_at, tag_at, end])
        };
        let Some([_, dst_at, n_at, tag_at, end]) = split() else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        let sub = |p: &mut Printer<'_, '_>, at: usize, upto: usize| -> fmt::Result {
            p.value(vs[at])?;
            p.write_char('[')?;
            p.values(&vs[at + 1..upto], ", ")?;
            p.write_char(']')
        };
        sub(p, 0, dst_at)?;
        p.write_str(", ")?;
        sub(p, dst_at, n_at)?;
        p.write_str(", ")?;
        p.value(vs[n_at])?;
        p.write_str(", ")?;
        sub(p, tag_at, end)?;
        if vs.len() > end {
            p.write_str(", ")?;
            p.values(&vs[end..], ", ")?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}, {}, {}", ts[0], ts[dst_at], ts[tag_at])?;
        p.loc(&self.loc)
    }
}

impl Parse for DmaStartOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let src = subscript(p)?;
        p.expect(",")?;
        let dst = subscript(p)?;
        p.expect(",")?;
        let n = p.value()?;
        p.expect(",")?;
        let tag = subscript(p)?;
        let stride = if p.eat(",") { p.values()? } else { Vec::new() };
        if !stride.is_empty() && stride.len() != 2 {
            return p.err("expected two stride related operands");
        }
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let tys = p.types()?;
        let [src_ty, dst_ty, tag_ty]: [Type<'_>; 3] = match tys.try_into() {
            Ok(t) => t,
            Err(_) => return p.err("fewer/more types expected"),
        };
        let (mut operands, mut operands_ty) = (Vec::new(), Vec::new());
        for (i, ((v, idx), t)) in [(src, src_ty), (dst, dst_ty), (tag, tag_ty)].into_iter().enumerate() {
            if i == 2 {
                operands.push(n);
                operands_ty.push(Type::Index);
            }
            operands.push(v);
            operands_ty.push(t);
            operands_ty.extend(idx.iter().map(|_| Type::Index));
            operands.extend(idx);
        }
        operands_ty.extend(stride.iter().map(|_| Type::Index));
        operands.extend(stride);
        let op = DmaStartOp { operands, operands_ty, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `memref.prefetch %m[%i, ..], read|write, locality<3>, data|instr {attrs} : t` (MemRefOps.cpp)
#[mlir::op("memref.prefetch", custom, effects(write(operand = 0)))]
pub struct PrefetchOp<'a> {
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(name = "isWrite")]
    pub is_write: Attribute<'a>,
    #[attr(name = "localityHint", int = "i32")]
    pub locality_hint: Attribute<'a>,
    #[attr(name = "isDataCache")]
    pub is_data_cache: Attribute<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
}

impl Print for PrefetchOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Attribute::Bool(write), Attribute::Bool(data), Ok(hint)) = (&self.is_write, &self.is_data_cache, self.locality_hint.int()) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.memref)?;
        p.write_char('[')?;
        p.values(&self.indices, ", ")?;
        write!(p, "], {}, locality<{hint}>, {}", if *write { "write" } else { "read" }, if *data { "data" } else { "instr" })?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.memref_ty)
    }
}

impl Parse for PrefetchOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let (memref, indices) = subscript(p)?;
        p.expect(",")?;
        let is_write = match p.ident()? {
            "read" => false,
            "write" => true,
            _ => return p.err("rw specifier has to be 'read' or 'write'"),
        };
        p.expect(",")?;
        p.expect_lit("locality")?;
        p.expect("<")?;
        p.ws();
        let hint: i64 = p.number()?;
        p.expect(">")?;
        p.expect(",")?;
        let is_data_cache = match p.ident()? {
            "data" => true,
            "instr" => false,
            _ => return p.err("cache type has to be 'data' or 'instr'"),
        };
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        let op = PrefetchOp {
            memref,
            indices,
            is_write: Attribute::Bool(is_write),
            locality_hint: Attribute::of_int(hint.into(), Type::int(32)),
            is_data_cache: Attribute::Bool(is_data_cache),
            memref_ty,
            indices_ty: Type::Index,
            attrs,
            loc: p.opt_loc()?,
        };
        Self::owned(op, p)
    }
}

/// `memref.generic_atomic_rmw %m[%i] : t { ^bb0(%cur: e): .. } {attrs}` (MemRefOps.cpp): the
/// result the memref's element
#[mlir::op("memref.generic_atomic_rmw", custom, results(result), traits(SingleBlock, SingleBlockImplicitTerminator = crate::dialects::memref::AtomicYieldOp), effects(read(operand = 0), write(operand = 0)))]
pub struct GenericAtomicRMWOp<'a> {
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub atomic_body: RegionId,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub result: Type<'a>,
}

impl Print for GenericAtomicRMWOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.memref)?;
        p.write_char('[')?;
        p.values(&self.indices, ", ")?;
        write!(p, "] : {} ", self.memref_ty)?;
        p.region(self.atomic_body, true)?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for GenericAtomicRMWOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let (memref, indices) = subscript(p)?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        let atomic_body = p.region()?;
        let attrs = p.opt_dict()?;
        let Some(result) = memref_ty.shaped().map(|s| (*s.elem).clone()) else { return p.err("expected a memref") };
        let op = GenericAtomicRMWOp { memref, indices, atomic_body, memref_ty, indices_ty: Type::Index, result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
