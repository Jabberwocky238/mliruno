//! What affine's folds and canonicalization patterns share (upstream `AffineOps.cpp`): maps and
//! sets canonicalized and composed with their producers, simplified by operand bounds, the fold of
//! each op, the min / max and linearize / delinearize helpers

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{AffineExpr, AffineMap, Attribute, Const, Contains, Def, IntegerSet, OpId, OperationState, RegionId, Type, ValueId, SSA};
use mlirformat::{affine, arith, memref, tensor};

use crate::analysis::memref_cast_foldable;
use crate::rewrite::{FoldResult, Folded, Rewriter};

/// What affine's folds and patterns ask of a registry: mlirformat's (properties by name) and the
/// ops they look at or make
pub(super) trait AffineRegistry<'a>:
    mlirformat::Registry<'a>
    + Contains<affine::Apply<'a>>
    + Contains<affine::AffineDelinearizeIndexOp<'a>>
    + Contains<affine::AffineLinearizeIndexOp<'a>>
    + Contains<affine::AffinePrefetchOp<'a>>
    + Contains<affine::AffineVectorLoadOp<'a>>
    + Contains<affine::AffineVectorStoreOp<'a>>
    + Contains<affine::AffineYieldOp<'a>>
    + Contains<affine::For<'a>>
    + Contains<affine::If<'a>>
    + Contains<affine::Load<'a>>
    + Contains<affine::Max<'a>>
    + Contains<affine::Min<'a>>
    + Contains<affine::Parallel<'a>>
    + Contains<affine::Store<'a>>
    + Contains<arith::Constant<'a>>
    + Contains<memref::AllocOp<'a>>
    + Contains<memref::CastOp<'a>>
    + Contains<memref::DimOp<'a>>
    + Contains<memref::GetGlobalOp<'a>>
    + Contains<memref::GlobalOp<'a>>
    + Contains<memref::SubViewOp<'a>>
    + Contains<memref::ViewOp<'a>>
    + Contains<tensor::DimOp<'a>>
{
}

impl<'a, O> AffineRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + Contains<affine::Apply<'a>>
        + Contains<affine::AffineDelinearizeIndexOp<'a>>
        + Contains<affine::AffineLinearizeIndexOp<'a>>
        + Contains<affine::AffinePrefetchOp<'a>>
        + Contains<affine::AffineVectorLoadOp<'a>>
        + Contains<affine::AffineVectorStoreOp<'a>>
        + Contains<affine::AffineYieldOp<'a>>
        + Contains<affine::For<'a>>
        + Contains<affine::If<'a>>
        + Contains<affine::Load<'a>>
        + Contains<affine::Max<'a>>
        + Contains<affine::Min<'a>>
        + Contains<affine::Parallel<'a>>
        + Contains<affine::Store<'a>>
        + Contains<arith::Constant<'a>>
        + Contains<memref::AllocOp<'a>>
        + Contains<memref::CastOp<'a>>
        + Contains<memref::DimOp<'a>>
        + Contains<memref::GetGlobalOp<'a>>
        + Contains<memref::GlobalOp<'a>>
        + Contains<memref::SubViewOp<'a>>
        + Contains<memref::ViewOp<'a>>
        + Contains<tensor::DimOp<'a>>
{
}

/// The property `name` of op `op`
pub(super) fn prop<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<Attribute<'a>> {
    mlirformat::Registry::prop(ssa.op(op), name)
}

/// The region `op` is in
fn op_region<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId) -> Option<RegionId> {
    ssa.parent_block(op).and_then(|b| ssa.block_parent(b))
}

/// The map attribute of affine op `op` by its ODS name (`map`, `lowerBoundMap`, ...)
fn map_attr<'a, O: AffineRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<Attribute<'a>> {
    if let Some(f) = ssa.get::<affine::For<'a>>(op) {
        return match name {
            "lowerBoundMap" => Some(f.lower_bound_map.clone()),
            "upperBoundMap" => Some(f.upper_bound_map.clone()),
            _ => None,
        };
    }
    if let Some(p) = ssa.get::<affine::Parallel<'a>>(op) {
        return match name {
            "lowerBoundsMap" => Some(p.lower_bounds_map.clone()),
            "upperBoundsMap" => Some(p.upper_bounds_map.clone()),
            _ => None,
        };
    }
    if let Some(i) = ssa.get::<affine::If<'a>>(op) {
        return (name == "condition").then(|| i.condition.clone());
    }
    if name != "map" {
        return None;
    }
    let m = if let Some(x) = ssa.get::<affine::Apply<'a>>(op) {
        &x.map
    } else if let Some(x) = ssa.get::<affine::Min<'a>>(op) {
        &x.map
    } else if let Some(x) = ssa.get::<affine::Max<'a>>(op) {
        &x.map
    } else if let Some(x) = ssa.get::<affine::Load<'a>>(op) {
        &x.map
    } else if let Some(x) = ssa.get::<affine::Store<'a>>(op) {
        &x.map
    } else if let Some(x) = ssa.get::<affine::AffineVectorLoadOp<'a>>(op) {
        &x.map
    } else if let Some(x) = ssa.get::<affine::AffineVectorStoreOp<'a>>(op) {
        &x.map
    } else if let Some(x) = ssa.get::<affine::AffinePrefetchOp<'a>>(op) {
        &x.map
    } else {
        return None;
    };
    Some(m.clone())
}

/// `op`'s map attribute (an affine.min / max / apply) set to `map`
pub(super) fn set_map<'a, O: AffineRegistry<'a>>(ssa: &mut SSA<'a, O>, op: OpId, map: Attribute<'a>) {
    if let Some(x) = ssa.get_mut::<affine::Min<'a>>(op) {
        x.map = map;
    } else if let Some(x) = ssa.get_mut::<affine::Max<'a>>(op) {
        x.map = map;
    } else if let Some(x) = ssa.get_mut::<affine::Apply<'a>>(op) {
        x.map = map;
    } else if let Some(x) = ssa.get_mut::<affine::Load<'a>>(op) {
        x.map = map;
    } else if let Some(x) = ssa.get_mut::<affine::Store<'a>>(op) {
        x.map = map;
    } else if let Some(x) = ssa.get_mut::<affine::AffineVectorLoadOp<'a>>(op) {
        x.map = map;
    } else if let Some(x) = ssa.get_mut::<affine::AffineVectorStoreOp<'a>>(op) {
        x.map = map;
    } else if let Some(x) = ssa.get_mut::<affine::AffinePrefetchOp<'a>>(op) {
        x.map = map;
    }
}

/// The integer value of an `arith.constant` defining `v`
pub(super) fn const_int<'a, O: AffineRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<mlircontext::ApInt> {
    let c = ssa.get::<arith::Constant<'a>>(ssa.defining_op(v)?)?;
    match &c.value {
        Attribute::Bool(b) => Some(mlircontext::ApInt::new(1, i128::from(*b))),
        a => Const::try_from(a).ok()?.splat_value()?.int(),
    }
}

/// The operands of `op` defined by a foldable `memref.cast` replaced by its source; whether any was
fn fold_memref_cast<'a, O: AffineRegistry<'a>>(ssa: &mut SSA<'a, O>, op: OpId) -> bool {
    let mut changed = false;
    for i in 0..ssa.operands(op).len() {
        let v = ssa.operand(op, i);
        let Some(c) = ssa.def_of::<memref::CastOp<'a>>(v) else { continue };
        let src = ssa.operand(c, 0);
        if memref_cast_foldable(ssa.value_type(src), ssa.value_type(v)) {
            ssa.set_operand(op, i, src);
            changed = true;
        }
    }
    changed
}

/// The initial value of the constant `memref.global` read by the `memref.get_global` defining `v`
fn constant_global<'a, O: AffineRegistry<'a>>(b: &SSA<'a, O>, v: ValueId) -> Option<Const<'a>> {
    let get = b.def_of::<memref::GetGlobalOp<'a>>(v)?;
    let Attribute::SymbolRef(path) = &b.get::<memref::GetGlobalOp<'a>>(get)?.name else { return None };
    let [name] = &path[..] else { return None };
    let mut table = b.parent_op(get)?;
    while !b.spec(table).traits.set.symbol_table {
        table = b.parent_op(table)?;
    }
    let global = b.regions(table).iter().flat_map(|r| b.blocks(*r)).flat_map(|k| b.block_ops(*k)).find_map(|o| {
        let g = b.get::<memref::GlobalOp<'a>>(o)?;
        matches!(&g.sym_name, Attribute::Str { lit, .. } if lit.as_ref() == name.as_ref()).then_some(g)
    })?;
    if !global.constant {
        return None;
    }
    Const::try_from(global.initial_value.as_ref()?).ok().filter(|c| c.elements)
}

pub(super) trait MapOrSet: Clone {
    fn dims(&self) -> u32;
    fn syms(&self) -> u32;
    fn exprs(&self) -> Vec<&AffineExpr>;
    fn replace(&self, dims: &[AffineExpr], syms: &[AffineExpr], nd: u32, ns: u32) -> Self;
}

impl MapOrSet for AffineMap {
    fn dims(&self) -> u32 {
        self.dims
    }

    fn syms(&self) -> u32 {
        self.syms
    }

    fn exprs(&self) -> Vec<&AffineExpr> {
        self.results.iter().collect()
    }

    fn replace(&self, dims: &[AffineExpr], syms: &[AffineExpr], nd: u32, ns: u32) -> Self {
        AffineMap::replace(self, dims, syms, nd, ns)
    }
}

impl MapOrSet for IntegerSet {
    fn dims(&self) -> u32 {
        self.dims
    }

    fn syms(&self) -> u32 {
        self.syms
    }

    fn exprs(&self) -> Vec<&AffineExpr> {
        self.constraints.iter().map(|c| &c.0).collect()
    }

    fn replace(&self, dims: &[AffineExpr], syms: &[AffineExpr], nd: u32, ns: u32) -> Self {
        IntegerSet { dims: nd, syms: ns, constraints: self.constraints.iter().map(|(e, eq)| (e.replace(dims, syms), *eq)).collect() }
    }
}


/// What affine's folds and patterns read of the IR (the legacy Body helpers)
pub(super) trait AffineIr<'a, O> {
    fn def_of<T>(&self, v: ValueId) -> Option<OpId>
    where
        O: Contains<T>;
    fn const_index(&self, v: ValueId) -> Option<i64>;
    fn dense_i64(&self, op: OpId, name: &str) -> Vec<i64>;
    fn affine_map(&self, op: OpId, name: &str) -> Option<AffineMap>;
    fn integer_set(&self, op: OpId, name: &str) -> Option<IntegerSet>;
    fn parent_region_of(&self, v: ValueId) -> Option<RegionId>;
    fn is_top_level_value(&self, v: ValueId) -> bool;
    fn affine_scope(&self, op: OpId) -> Option<RegionId>;
    fn is_index(&self, v: ValueId) -> bool;
    fn affine_iv_owner(&self, v: ValueId) -> Option<OpId>;
    fn affine_for_iv_owner(&self, v: ValueId) -> Option<OpId>;
    fn is_valid_dim(&self, v: ValueId) -> bool;
    fn is_valid_dim_in(&self, v: ValueId, region: Option<RegionId>) -> bool;
    fn is_valid_symbol(&self, v: ValueId) -> bool;
    fn top_level_or_above(&self, v: ValueId, region: RegionId) -> bool;
    fn is_valid_symbol_in(&self, v: ValueId, region: Option<RegionId>) -> bool;
    fn dim_op_valid_symbol(&self, d: OpId, region: Option<RegionId>) -> bool;
    fn promote_symbols<M: MapOrSet>(&self, m: &mut M, ops: &mut Vec<ValueId>);
    fn demote_dims<M: MapOrSet>(&self, m: &mut M, ops: &mut Vec<ValueId>);
    fn canonicalize_map_or_set<M: MapOrSet>(&self, m: &mut M, ops: &mut Vec<ValueId>);
    fn const_index_attr(&self, v: ValueId) -> Option<i64>;
    fn replace_dim_or_sym(&self, map: &mut AffineMap, pos: usize, dims: &mut Vec<Option<ValueId>>, syms: &mut Vec<Option<ValueId>>) -> bool;
    fn replace_delinearize_inverse(&self, d: OpId, v: ValueId, map: &mut AffineMap, dims: &mut Vec<Option<ValueId>>, syms: &mut Vec<Option<ValueId>>) -> bool;
    fn compose_map(&self, map: &mut AffineMap, ops: &mut Vec<ValueId>);
    fn for_constant_bound(&self, f: OpId, lower: bool) -> Option<i64>;
    fn for_step(&self, f: OpId) -> i64;
    fn iv_lower_bound(&self, iv: ValueId) -> Option<i64>;
    fn iv_upper_bound(&self, iv: ValueId) -> Option<i64>;
    fn operand_bounds(&self, ops: &[ValueId]) -> (Vec<Option<i64>>, Vec<Option<i64>>);
    fn expr_largest_divisor(&self, e: &AffineExpr, ops: &[ValueId]) -> i64;
    fn non_negative_bounded_by(&self, e: &AffineExpr, ops: &[ValueId], k: i64) -> bool;
    fn simplify_expr_with(&self, expr: &AffineExpr, nd: u32, ns: u32, ops: &[ValueId]) -> AffineExpr;
    fn simplify_map_with(&self, map: &AffineMap, ops: &[ValueId]) -> AffineMap;
    fn simplify_min_max_with(&self, map: &AffineMap, ops: &[ValueId], is_max: bool) -> AffineMap;
    fn for_operands(&self, f: OpId) -> (Vec<ValueId>, Vec<ValueId>, Vec<ValueId>);
    fn set_for_bound(&mut self, f: OpId, lower: bool, ops: Vec<ValueId>, map: &AffineMap);
    fn for_constant_bounds(&self, f: OpId) -> Option<(i64, i64)>;
    fn trivial_trip_count(&self, f: OpId) -> Option<u64>;
    fn dynamic_basis(&self, op: OpId) -> Vec<ValueId>;
    fn multi_index(&self, op: OpId) -> Vec<ValueId>;
    fn mixed_basis(&self, op: OpId) -> Vec<Ofr>;
    fn disjoint(&self, op: OpId) -> bool;
    fn has_outer_bound(&self, op: OpId) -> bool;
    fn padded_basis(&self, op: OpId) -> Vec<Ofr>;
    fn ofr_const(&self, o: Ofr) -> Option<i64>;
    fn fold_constant_basis(&mut self, op: OpId) -> bool;
}

impl<'a, O: AffineRegistry<'a>> AffineIr<'a, O> for SSA<'a, O> {
    fn def_of<T>(&self, v: ValueId) -> Option<OpId>
    where
        O: Contains<T>,
    {
        self.defining_op(v).filter(|d| self.is::<T>(*d))
    }

    fn const_index(&self, v: ValueId) -> Option<i64> {
        const_int(self, v).map(|i| i.signed() as i64)
    }

    fn dense_i64(&self, op: OpId, name: &str) -> Vec<i64> {
        prop(self, op, name).as_ref().and_then(Attribute::dense_values).unwrap_or_default()
    }

    fn affine_map(&self, op: OpId, name: &str) -> Option<AffineMap> {
        AffineMap::try_from(&map_attr(self, op, name)?).ok()
    }

    fn integer_set(&self, op: OpId, name: &str) -> Option<IntegerSet> {
        IntegerSet::try_from(&map_attr(self, op, name)?).ok()
    }

    fn parent_region_of(&self, v: ValueId) -> Option<RegionId> {
        match self.def(v) {
            Def::Result(o, _) => op_region(self, o),
            Def::Arg(b, _) => self.block_parent(b),
            Def::Forward => None,
        }
    }

    fn is_top_level_value(&self, v: ValueId) -> bool {
        let owner = match self.def(v) {
            Def::Arg(b, _) => self.block_parent_op(b),
            Def::Result(o, _) => self.parent_op(o),
            Def::Forward => None,
        };
        owner.is_some_and(|p| self.spec(p).traits.set.affine_scope)
    }

    fn affine_scope(&self, op: OpId) -> Option<RegionId> {
        let mut cur = op;
        while let Some(p) = self.parent_op(cur) {
            if self.spec(p).traits.set.affine_scope {
                return op_region(self, cur);
            }
            cur = p;
        }
        None
    }

    fn is_index(&self, v: ValueId) -> bool {
        matches!(self.value_type(v), Type::Index)
    }

    fn affine_iv_owner(&self, v: ValueId) -> Option<OpId> {
        let Def::Arg(b, _) = self.def(v) else { return None };
        let o = self.block_parent_op(b)?;
        (self.is::<affine::For<'a>>(o) || self.is::<affine::Parallel<'a>>(o)).then_some(o)
    }

    fn affine_for_iv_owner(&self, v: ValueId) -> Option<OpId> {
        self.affine_iv_owner(v).filter(|o| self.is::<affine::For<'a>>(*o))
    }

    fn is_valid_dim(&self, v: ValueId) -> bool {
        if !self.is_index(v) {
            return false;
        }
        if let Def::Result(o, _) = self.def(v) {
            return self.is_valid_dim_in(v, self.affine_scope(o));
        }
        if self.affine_iv_owner(v).is_some() {
            return true;
        }
        let Def::Arg(b, _) = self.def(v) else { unreachable!() };
        self.block_parent_op(b).is_some_and(|p| self.spec(p).traits.set.affine_scope)
    }

    fn is_valid_dim_in(&self, v: ValueId, region: Option<RegionId>) -> bool {
        if !self.is_index(v) {
            return false;
        }
        if self.is_valid_symbol_in(v, region) {
            return true;
        }
        let Def::Result(op, _) = self.def(v) else { return self.affine_iv_owner(v).is_some() };
        if self.is::<affine::Apply<'a>>(op) || self.is::<affine::AffineDelinearizeIndexOp<'a>>(op) || self.is::<affine::AffineLinearizeIndexOp<'a>>(op) { self.operands(op).to_vec().iter().all(|o| self.is_valid_dim_in(*o, region)) } else if self.is::<memref::DimOp<'a>>(op) || self.is::<tensor::DimOp<'a>>(op) { self.is_top_level_value(self.operand(op, 0)) } else { false }
    }

    fn is_valid_symbol(&self, v: ValueId) -> bool {
        if !self.is_index(v) {
            return false;
        }
        if self.is_top_level_value(v) {
            return true;
        }
        match self.def(v) {
            Def::Result(o, _) => self.is_valid_symbol_in(v, self.affine_scope(o)),
            Def::Arg(..) | Def::Forward => false,
        }
    }

    fn top_level_or_above(&self, v: ValueId, region: RegionId) -> bool {
        let pr = self.parent_region_of(v);
        let mut r = Some(region);
        while let Some(reg) = r {
            if pr == Some(reg) {
                return true;
            }
            let Some(op) = self.region_parent(reg) else { break };
            if self.spec(op).traits.set.is_isolated_from_above {
                break;
            }
            r = op_region(self, op);
        }
        false
    }

    fn is_valid_symbol_in(&self, v: ValueId, region: Option<RegionId>) -> bool {
        if !self.is_index(v) {
            return false;
        }
        if let Some(r) = region
            && self.top_level_or_above(v, r)
        {
            return true;
        }
        let Def::Result(d, _) = self.def(v) else { return false };
        if self.spec(d).traits.set.constant_like {
            return true;
        }
        if crate::analysis::has_no_effect(self, d) && self.operands(d).to_vec().iter().all(|o| self.is_valid_symbol_in(*o, region)) {
            return true;
        }
        if self.is::<memref::DimOp<'a>>(d) || self.is::<tensor::DimOp<'a>>(d) {
            return self.dim_op_valid_symbol(d, region);
        }
        false
    }

    fn dim_op_valid_symbol(&self, d: OpId, region: Option<RegionId>) -> bool {
        let shaped = self.operand(d, 0);
        if self.is_top_level_value(shaped) {
            return true;
        }
        let Def::Result(mut op, _) = self.def(shaped) else { return false };
        let Some(index) = self.const_index(self.operand(d, 1)) else { return false };
        while self.is::<memref::CastOp<'a>>(op) {
            let s = self.operand(op, 0);
            if self.value_type(s).shape().is_none() {
                return false;
            }
            let Def::Result(o, _) = self.def(s) else { return false };
            op = o;
        }
        if !(self.is::<memref::ViewOp<'a>>(op) || self.is::<memref::SubViewOp<'a>>(op) || self.is::<memref::AllocOp<'a>>(op)) {
            return false;
        }
        let rt = &self.value_type(self.result(op, 0));
        let Some(shape) = rt.shape() else { return false };
        let Some(dim) = shape.get(index as usize) else { return false };
        if matches!(dim, mlircontext::Dim::Static(_)) {
            return true;
        }
        let pos = shape[..index as usize].iter().filter(|d| !matches!(d, mlircontext::Dim::Static(_))).count();
        let sizes: &[ValueId] = if self.is::<memref::AllocOp<'a>>(op) {
            memref::AllocOp::dynamic_sizes(self, op)
        } else if self.is::<memref::ViewOp<'a>>(op) {
            memref::ViewOp::sizes(self, op)
        } else if self.is::<memref::SubViewOp<'a>>(op) {
            memref::SubViewOp::sizes(self, op)
        } else {
            return false;
        };
        sizes.get(pos).is_some_and(|s| self.is_valid_symbol_in(*s, region))
    }

    fn promote_symbols<M: MapOrSet>(&self, m: &mut M, ops: &mut Vec<ValueId>) {
        if ops.is_empty() {
            return;
        }
        let (nd, ns) = (m.dims(), m.syms());
        let mut result = Vec::new();
        let mut promoted = Vec::new();
        let mut remap = Vec::new();
        let mut next_dim = 0;
        for (i, v) in ops.iter().enumerate() {
            if (i as u32) < nd {
                if self.is_valid_symbol(*v) {
                    remap.push(AffineExpr::Sym(ns + promoted.len() as u32));
                    promoted.push(*v);
                } else {
                    remap.push(AffineExpr::Dim(next_dim));
                    next_dim += 1;
                    result.push(*v);
                }
            } else {
                result.push(*v);
            }
        }
        let n = promoted.len() as u32;
        result.extend(promoted);
        *ops = result.into();
        *m = m.replace(&remap, &[], next_dim, ns + n);
    }

    fn demote_dims<M: MapOrSet>(&self, m: &mut M, ops: &mut Vec<ValueId>) {
        if ops.is_empty() {
            return;
        }
        let nd = m.dims();
        let mut result: Vec<ValueId> = ops[..nd as usize].to_vec();
        let mut dims = Vec::new();
        let mut syms = Vec::new();
        let mut remap = Vec::new();
        for v in &ops[nd as usize..] {
            if self.is_valid_dim(*v) && !self.is_valid_symbol(*v) {
                remap.push(AffineExpr::Dim(nd + dims.len() as u32));
                dims.push(*v);
            } else {
                remap.push(AffineExpr::Sym(syms.len() as u32));
                syms.push(*v);
            }
        }
        let (a, b) = (dims.len() as u32, syms.len() as u32);
        result.extend(dims);
        result.extend(syms);
        *ops = result.into();
        *m = m.replace(&[], &remap, nd + a, b);
    }

    fn canonicalize_map_or_set<M: MapOrSet>(&self, m: &mut M, ops: &mut Vec<ValueId>) {
        if ops.is_empty() {
            return;
        }
        self.promote_symbols(m, ops);
        self.demote_dims(m, ops);
        let (nd, ns) = (m.dims(), m.syms());
        let mut used_dims = vec![false; nd as usize];
        let mut used_syms = vec![false; ns as usize];
        for e in m.exprs() {
            e.walk(&mut |x| match x {
                AffineExpr::Dim(d) => used_dims[*d as usize] = true,
                AffineExpr::Sym(s) => used_syms[*s as usize] = true,
                _ => {}
            });
        }
        let mut result = Vec::new();
        let mut seen: BTreeMap<ValueId, AffineExpr> = BTreeMap::new();
        let mut dim_remap = vec![AffineExpr::Const(0); nd as usize];
        let mut next = 0;
        for i in 0..nd as usize {
            if !used_dims[i] {
                continue;
            }
            match seen.get(&ops[i]) {
                Some(e) => dim_remap[i] = e.clone(),
                None => {
                    dim_remap[i] = AffineExpr::Dim(next);
                    next += 1;
                    result.push(ops[i]);
                    seen.insert(ops[i], dim_remap[i].clone());
                }
            }
        }
        let mut seen_syms: BTreeMap<ValueId, AffineExpr> = BTreeMap::new();
        let mut sym_remap = vec![AffineExpr::Const(0); ns as usize];
        let mut next_sym = 0;
        for i in 0..ns as usize {
            if !used_syms[i] {
                continue;
            }
            let v = ops[i + nd as usize];
            if let Some(c) = self.const_index_attr(v) {
                sym_remap[i] = AffineExpr::Const(c);
                continue;
            }
            match seen_syms.get(&v) {
                Some(e) => sym_remap[i] = e.clone(),
                None => {
                    sym_remap[i] = AffineExpr::Sym(next_sym);
                    next_sym += 1;
                    result.push(v);
                    seen_syms.insert(v, sym_remap[i].clone());
                }
            }
        }
        *m = m.replace(&dim_remap, &sym_remap, next, next_sym);
        *ops = result.into();
    }

    fn const_index_attr(&self, v: ValueId) -> Option<i64> {
        let d = self.defining_op(v)?;
        if !self.spec(d).traits.set.constant_like {
            return None;
        }
        self.const_index(v)
    }

    fn replace_dim_or_sym(&self, map: &mut AffineMap, pos: usize, dims: &mut Vec<Option<ValueId>>, syms: &mut Vec<Option<ValueId>>) -> bool {
        let is_dim = pos < dims.len();
        let p = if is_dim { pos } else { pos - dims.len() };
        let Some(v) = (if is_dim { dims[p] } else { syms[p] }) else { return false };
        if let Some(d) = self.def_of::<affine::AffineDelinearizeIndexOp<'a>>(v) {
            return self.replace_delinearize_inverse(d, v, map, dims, syms);
        }
        let Some(apply) = self.def_of::<affine::Apply<'a>>(v) else { return false };
        if is_dim {
            dims[p] = None;
        } else {
            syms[p] = None;
        }
        let Some(mut cm) = self.affine_map(apply, "map") else { return false };
        let mut cops = self.operands(apply).to_vec();
        self.canonicalize_map_or_set(&mut cm, &mut cops);
        let repl = cm.shifted(dims.len() as u32, syms.len() as u32).results[0].clone();
        let to_replace = if is_dim { AffineExpr::Dim(p as u32) } else { AffineExpr::Sym(p as u32) };
        dims.extend(cops[..cm.dims as usize].iter().map(|v| Some(*v)));
        syms.extend(cops[cm.dims as usize..].iter().map(|v| Some(*v)));
        *map = map.replace_expr(&to_replace, &repl, dims.len() as u32, syms.len() as u32);
        true
    }

    fn replace_delinearize_inverse(&self, d: OpId, v: ValueId, map: &mut AffineMap, dims: &mut Vec<Option<ValueId>>, syms: &mut Vec<Option<ValueId>>) -> bool {
        if !self.dynamic_basis(d).is_empty() || self.results(d).last() != Some(&v) {
            return false;
        }
        let n = self.results(d).len();
        let mut res: Vec<Option<AffineExpr>> = vec![None; n];
        for (pos, x) in dims.iter().enumerate() {
            if let Some(x) = x
                && let Def::Result(o, r) = self.def(*x)
                && o == d
            {
                res[r as usize] = Some(AffineExpr::Dim(pos as u32));
            }
        }
        for (pos, x) in syms.iter().enumerate() {
            if let Some(x) = x
                && let Def::Result(o, r) = self.def(*x)
                && o == d
            {
                res[r as usize] = Some(AffineExpr::Sym(pos as u32));
            }
        }
        let Some(res) = res.into_iter().collect::<Option<Vec<AffineExpr>>>() else { return false };
        let is_dim = res.iter().all(|e| matches!(e, AffineExpr::Dim(_)));
        let basis = self.dense_i64(d, "static_basis");
        let mut stride = 1i64;
        let mut expected = Vec::new();
        for (bnd, size) in res.iter().rev().zip(basis.iter().rev()) {
            expected.push(bnd.clone().mul_const(stride));
            stride *= size;
        }
        if res.len() != basis.len() {
            expected.push(res[0].clone().mul_const(stride));
        }
        let input = if is_dim { AffineExpr::Dim(dims.len() as u32) } else { AffineExpr::Sym(syms.len() as u32) };
        let mut repl: Vec<(AffineExpr, AffineExpr)> = Vec::new();
        for e in &map.results {
            shorten_add_chains(e, &expected, &input, &mut repl);
        }
        if repl.is_empty() {
            return false;
        }
        if is_dim {
            dims.push(Some(self.operand(d, 0)));
        } else {
            syms.push(Some(self.operand(d, 0)));
        }
        *map = AffineMap { dims: dims.len() as u32, syms: syms.len() as u32, results: map.results.iter().map(|r| r.replace_all(&repl)).collect() };
        for e in &res {
            match e {
                AffineExpr::Dim(p) if !map.uses_dim(*p) => dims[*p as usize] = None,
                AffineExpr::Sym(p) if !map.uses_sym(*p) => syms[*p as usize] = None,
                _ => {}
            }
        }
        true
    }

    fn compose_map(&self, map: &mut AffineMap, ops: &mut Vec<ValueId>) {
        if map.results.is_empty() {
            self.canonicalize_map_or_set(map, ops);
            *map = map.simplified();
            return;
        }
        let mut dims: Vec<Option<ValueId>> = ops[..map.dims as usize].iter().map(|v| Some(*v)).collect();
        let mut syms: Vec<Option<ValueId>> = ops[map.dims as usize..].iter().map(|v| Some(*v)).collect();
        loop {
            let mut changed = false;
            let mut pos = 0;
            while pos != dims.len() + syms.len() {
                if self.replace_dim_or_sym(map, pos, &mut dims, &mut syms) {
                    changed = true;
                    break;
                }
                pos += 1;
            }
            if !changed {
                break;
            }
        }
        ops.clear();
        let (mut nd, mut ns) = (0, 0);
        let mut dr = Vec::new();
        for v in &dims {
            match v {
                Some(v) => {
                    dr.push(AffineExpr::Dim(nd));
                    nd += 1;
                    ops.push(*v);
                }
                None => dr.push(AffineExpr::Const(0)),
            }
        }
        let mut sr = Vec::new();
        for v in &syms {
            match v {
                Some(v) => {
                    sr.push(AffineExpr::Sym(ns));
                    ns += 1;
                    ops.push(*v);
                }
                None => sr.push(AffineExpr::Const(0)),
            }
        }
        *map = map.replace(&dr, &sr, nd, ns);
        self.canonicalize_map_or_set(map, ops);
        *map = map.simplified();
    }


    fn for_constant_bound(&self, f: OpId, lower: bool) -> Option<i64> {
        self.affine_map(f, if lower { "lowerBoundMap" } else { "upperBoundMap" })?.single_constant().filter(|_| {
            let m = self.affine_map(f, if lower { "lowerBoundMap" } else { "upperBoundMap" }).expect("map");
            m.dims == 0 && m.syms == 0
        })
    }

    fn for_step(&self, f: OpId) -> i64 {
        match prop(self, f, "step") {
            Some(Attribute::Int { lit, .. }) => lit.parse().unwrap_or(1),
            _ => 1,
        }
    }

    fn iv_lower_bound(&self, iv: ValueId) -> Option<i64> {
        self.affine_for_iv_owner(iv).and_then(|f| self.for_constant_bound(f, true))
    }

    fn iv_upper_bound(&self, iv: ValueId) -> Option<i64> {
        let f = self.affine_for_iv_owner(iv)?;
        let ub = self.for_constant_bound(f, false)?;
        Some(match self.for_constant_bound(f, true) {
            Some(lb) => ub - 1 - (ub - lb - 1).rem_euclid(self.for_step(f)),
            None => ub - 1,
        })
    }

    fn operand_bounds(&self, ops: &[ValueId]) -> (Vec<Option<i64>>, Vec<Option<i64>>) {
        (ops.iter().map(|v| self.iv_lower_bound(*v)).collect(), ops.iter().map(|v| self.iv_upper_bound(*v)).collect())
    }

    fn expr_largest_divisor(&self, e: &AffineExpr, ops: &[ValueId]) -> i64 {
        let div = e.largest_known_divisor();
        let AffineExpr::Dim(d) = e else { return div };
        let Some(f) = self.affine_for_iv_owner(ops[*d as usize]) else { return 1 };
        let step = self.for_step(f);
        if self.for_constant_bound(f, true) == Some(0) {
            return step;
        }
        let lb = self.affine_map(f, "lowerBoundMap").map_or(1, |m| m.results.iter().fold(0u64, |g, r| AffineExpr::gcd(g, r.largest_known_divisor().unsigned_abs())));
        AffineExpr::gcd(lb, step.unsigned_abs()) as i64
    }

    fn non_negative_bounded_by(&self, e: &AffineExpr, ops: &[ValueId], k: i64) -> bool {
        if let AffineExpr::Const(c) = e {
            return *c >= 0 && *c < k;
        }
        let AffineExpr::Dim(d) = e else { return false };
        let Some(f) = self.affine_for_iv_owner(ops[*d as usize]) else { return false };
        self.for_constant_bound(f, true).is_some_and(|lb| lb >= 0) && self.for_constant_bound(f, false).is_some_and(|ub| ub <= k)
    }

    fn simplify_expr_with(&self, expr: &AffineExpr, nd: u32, ns: u32, ops: &[ValueId]) -> AffineExpr {
        use mlircontext::AffineBin as B;
        let AffineExpr::Bin(k, l, r) = expr else { return expr.clone() };
        let e = AffineExpr::binary(*k, self.simplify_expr_with(l, nd, ns, ops), self.simplify_expr_with(r, nd, ns, ops));
        let AffineExpr::Bin(k @ (B::FloorDiv | B::CeilDiv | B::Mod), l, r) = &e else { return e };
        let Some(c) = r.as_const().filter(|c| *c > 0) else { return e };
        let (lbs, ubs) = self.operand_bounds(ops);
        let bound = |upper: bool| if let Some(v) = l.as_const() { Some(v) } else { l.bound(nd, ns, &lbs, &ubs, upper) };
        if let (Some(lb), Some(ub)) = (bound(false), bound(true)) {
            let fd = |a: i64| a.div_euclid(c);
            let cd = |a: i64| -((-a).div_euclid(c));
            match k {
                B::FloorDiv if fd(lb) == fd(ub) => return AffineExpr::Const(fd(lb)),
                B::CeilDiv if cd(lb) == cd(ub) => return AffineExpr::Const(cd(lb)),
                B::Mod if lb >= 0 && lb < c && ub < c => return (**l).clone(),
                _ => {}
            }
        }
        if let AffineExpr::Bin(B::Add, ll, lr) = &**l {
            let mut found = None;
            let div = self.expr_largest_divisor(ll, ops);
            if self.non_negative_bounded_by(lr, ops, div) {
                found = Some((div, (**ll).clone(), (**lr).clone()));
            } else {
                let div = self.expr_largest_divisor(lr, ops);
                if self.non_negative_bounded_by(ll, ops, div) {
                    found = Some((div, (**lr).clone(), (**ll).clone()));
                }
            }
            if let Some((div, q, rem)) = found {
                if c % div == 0 && *k == B::FloorDiv {
                    return q.floor_div(AffineExpr::Const(c));
                }
                if div % c == 0 && *k == B::Mod {
                    return rem.modulo(AffineExpr::Const(c));
                }
                return e;
            }
        }
        if (self.non_negative_bounded_by(l, ops, c) && *k == B::FloorDiv) || (self.expr_largest_divisor(l, ops) % c == 0 && *k == B::Mod) {
            return AffineExpr::Const(0);
        }
        e
    }

    fn simplify_map_with(&self, map: &AffineMap, ops: &[ValueId]) -> AffineMap {
        AffineMap { results: map.results.iter().map(|r| self.simplify_expr_with(r, map.dims, map.syms, ops)).collect(), ..map.clone() }
    }

    fn simplify_min_max_with(&self, map: &AffineMap, ops: &[ValueId], is_max: bool) -> AffineMap {
        if ops.is_empty() {
            return map.clone();
        }
        let (lbs, ubs) = self.operand_bounds(ops);
        let (mut lower, mut upper) = (Vec::new(), Vec::new());
        for e in &map.results {
            match e.as_const() {
                Some(c) => {
                    lower.push(Some(c));
                    upper.push(Some(c));
                }
                None => {
                    lower.push(e.bound(map.dims, map.syms, &lbs, &ubs, false));
                    upper.push(e.bound(map.dims, map.syms, &lbs, &ubs, true));
                }
            }
        }
        let mut kept = Vec::new();
        for (i, e) in map.results.iter().enumerate() {
            let e = match (lower[i], upper[i]) {
                (Some(l), Some(u)) if l == u => AffineExpr::Const(l),
                _ => e.clone(),
            };
            let redundant = if is_max {
                let Some(ui) = upper[i] else {
                    kept.push(e);
                    continue;
                };
                lower.iter().enumerate().any(|(pos, other)| {
                    let Some(o) = *other else { return false };
                    if pos == i {
                        return false;
                    }
                    if o > ui {
                        return true;
                    }
                    if o < ui {
                        return false;
                    }
                    !(upper[pos].is_some() && lower[i].is_some() && lower[i] == upper[i] && Some(o) == upper[pos] && i < pos)
                })
            } else {
                let Some(li) = lower[i] else {
                    kept.push(e);
                    continue;
                };
                upper.iter().enumerate().any(|(pos, other)| {
                    let Some(o) = *other else { return false };
                    if pos == i {
                        return false;
                    }
                    if o < li {
                        return true;
                    }
                    if o > li {
                        return false;
                    }
                    !(lower[pos].is_some() && upper[i].is_some() && lower[i] == upper[i] && Some(o) == lower[pos] && i < pos)
                })
            };
            if !redundant {
                kept.push(e);
            }
        }
        AffineMap { results: kept, ..map.clone() }
    }

    /// The lower bound operands, upper bound operands and inits of `affine.for` `f`
    fn for_operands(&self, f: OpId) -> (Vec<ValueId>, Vec<ValueId>, Vec<ValueId>) {
        (affine::For::lower_bound_operands(self, f).to_vec(), affine::For::upper_bound_operands(self, f).to_vec(), affine::For::inits(self, f).to_vec())
    }

    /// Gives `affine.for` `f` the lower (or upper) bound `map` of operands `ops`
    fn set_for_bound(&mut self, f: OpId, lower: bool, ops: Vec<ValueId>, map: &AffineMap) {
        // the operand groups of affine.for: lower bound (0), upper bound (1), inits (2)
        self.set_operand_group(f, usize::from(!lower), &ops);
        let map = Attribute::from(map);
        if let Some(x) = self.get_mut::<affine::For<'a>>(f) {
            if lower {
                x.lower_bound_map = map;
            } else {
                x.upper_bound_map = map;
            }
        }
    }

    fn for_constant_bounds(&self, f: OpId) -> Option<(i64, i64)> {
        Some((self.for_constant_bound(f, true)?, self.for_constant_bound(f, false)?))
    }

    fn trivial_trip_count(&self, f: OpId) -> Option<u64> {
        let step = self.for_step(f);
        let (lb, ub) = self.for_constant_bounds(f)?;
        if step <= 0 {
            return None;
        }
        Some(if ub - lb <= 0 { 0 } else { ((ub - lb + step - 1) / step) as u64 })
    }

    fn dynamic_basis(&self, op: OpId) -> Vec<ValueId> {
        if self.is::<affine::AffineDelinearizeIndexOp<'a>>(op) {
            return affine::AffineDelinearizeIndexOp::dynamic_basis(self, op).to_vec();
        }
        if self.is::<affine::AffineLinearizeIndexOp<'a>>(op) {
            return affine::AffineLinearizeIndexOp::dynamic_basis(self, op).to_vec();
        }
        Vec::new()
    }

    fn multi_index(&self, op: OpId) -> Vec<ValueId> {
        if self.is::<affine::AffineLinearizeIndexOp<'a>>(op) { affine::AffineLinearizeIndexOp::multi_index(self, op).to_vec() } else { Vec::new() }
    }

    fn mixed_basis(&self, op: OpId) -> Vec<Ofr> {
        let mut d = self.dynamic_basis(op).into_iter();
        self.dense_i64(op, "static_basis").into_iter().map(|b| if b == i64::MIN { Ofr::V(d.next().expect("dynamic basis")) } else { Ofr::C(b) }).collect()
    }

    fn disjoint(&self, op: OpId) -> bool {
        self.get::<affine::AffineLinearizeIndexOp<'a>>(op).is_some_and(|l| l.disjoint)
    }

    fn has_outer_bound(&self, op: OpId) -> bool {
        let n = if self.is::<affine::AffineDelinearizeIndexOp<'a>>(op) { self.results(op).len() } else { self.multi_index(op).len() };
        n == self.dense_i64(op, "static_basis").len()
    }

    fn padded_basis(&self, op: OpId) -> Vec<Ofr> {
        let mut b = self.mixed_basis(op);
        if !self.has_outer_bound(op) {
            b.insert(0, Ofr::None);
        }
        b
    }

    fn ofr_const(&self, o: Ofr) -> Option<i64> {
        match o {
            Ofr::C(c) => Some(c),
            Ofr::V(v) => const_int(self, v).map(|i| i.signed() as i64),
            Ofr::None => None,
        }
    }

    fn fold_constant_basis(&mut self, op: OpId) -> bool {
        let dynamic = self.dynamic_basis(op);
        if !dynamic.iter().any(|v| self.const_index(*v).is_some()) {
            return false;
        }
        let mixed = self.mixed_basis(op);
        let statics: Vec<i64> = mixed.iter().map(|o| self.ofr_const(*o).unwrap_or(i64::MIN)).collect();
        let keep: Vec<ValueId> = dynamic.iter().filter(|v| self.const_index(**v).is_none()).copied().collect();
        let delin = self.is::<affine::AffineDelinearizeIndexOp<'a>>(op);
        // the dynamic basis is the second operand group of both ops
        self.set_operand_group(op, 1, &keep);
        let basis = Attribute::dense_i64(&statics);
        if delin {
            if let Some(d) = self.get_mut::<affine::AffineDelinearizeIndexOp<'a>>(op) {
                d.static_basis = basis;
            }
        } else if let Some(l) = self.get_mut::<affine::AffineLinearizeIndexOp<'a>>(op) {
            l.static_basis = basis;
        }
        true
    }
}

pub(super) fn shorten_add_chains(e: &AffineExpr, expected: &[AffineExpr], new: &AffineExpr, repl: &mut Vec<(AffineExpr, AffineExpr)>) {
    use mlircontext::AffineBin as B;
    let AffineExpr::Bin(k, l, r) = e else { return };
    if *k != B::Add {
        shorten_add_chains(l, expected, new, repl);
        shorten_add_chains(r, expected, new, repl);
        return;
    }
    let mut keep = Vec::new();
    let mut tracker: Vec<AffineExpr> = expected.to_vec();
    let mut this: Option<&AffineExpr> = Some(r);
    let mut next: Option<&AffineExpr> = Some(l);
    while let Some(t) = this {
        if let Some(i) = tracker.iter().position(|x| x == t) {
            tracker.remove(i);
        } else {
            keep.push(t.clone());
            shorten_add_chains(t, expected, new, repl);
        }
        match next {
            Some(AffineExpr::Bin(B::Add, nl, nr)) => {
                this = Some(nr);
                next = Some(nl);
            }
            other => {
                this = other;
                next = None;
            }
        }
    }
    if !tracker.is_empty() {
        return;
    }
    let mut n = new.clone();
    for k in keep.into_iter().rev() {
        n = n.add(k);
    }
    if !repl.iter().any(|(f, _)| f == e) {
        repl.push((e.clone(), n));
    }
}

pub(super) fn fold_apply<'a, O: AffineRegistry<'a>>(b: &mut SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    let Some(map) = b.affine_map(op, "map") else { return FoldResult::Failed };
    let Some(e) = map.results.first() else { return FoldResult::Failed };
    match e {
        AffineExpr::Dim(d) => return Folded::Value(b.operand(op, *d as usize)).into(),
        AffineExpr::Sym(s) => return Folded::Value(b.operand(op, (map.dims + s) as usize)).into(),
        _ => {}
    }
    let consts: Vec<Option<i64>> = b.operands(op).to_vec().iter().map(|v| b.const_index(*v)).collect();
    match map.constant_fold(&consts) {
        Err(()) => Folded::Attr(Attribute::dialect("ub.poison", "")).into(),
        Ok(Some(r)) => Folded::Attr(Attribute::index(r[0])).into(),
        Ok(None) => FoldResult::Failed,
    }
}

pub(super) fn fold_min_max<'a, O: AffineRegistry<'a>>(b: &mut SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    let Some(map) = b.affine_map(op, "map") else { return FoldResult::Failed };
    let consts: Vec<Option<i64>> = b.operands(op).to_vec().iter().map(|v| b.const_index(*v)).collect();
    let mut folded = map.clone();
    let mut results = Some(Vec::new());
    for r in &mut folded.results {
        match r.const_eval(map.dims, &consts).ok().flatten() {
            Some(c) => {
                *r = AffineExpr::Const(c);
                if let Some(v) = &mut results {
                    v.push(c);
                }
            }
            None => results = None,
        }
    }
    if folded.syms == 1 && folded.results == [AffineExpr::Sym(0)] {
        return Folded::Value(b.operand(op, 0)).into();
    }
    let Some(results) = results.filter(|r| !r.is_empty()) else {
        if folded == map {
            return FoldResult::Failed;
        }
        set_map(b, op, Attribute::from(&folded));
        return FoldResult::InPlace;
    };
    let v = if b.is::<affine::Min<'a>>(op) { results.iter().min() } else { results.iter().max() };
    Folded::Attr(Attribute::index(*v.expect("non-empty"))).into()
}


pub(super) fn dedup_consecutive(m: AffineMap) -> AffineMap {
    let mut r: Vec<AffineExpr> = Vec::new();
    for e in m.results {
        if r.last() != Some(&e) {
            r.push(e);
        }
    }
    AffineMap { results: r, ..m }
}

pub(super) fn fold_for<'a, O: AffineRegistry<'a>>(b: &mut SSA<'a, O>, f: OpId) -> FoldResult<'a> {
    let mut folded = false;
    for lower in [true, false] {
        if b.for_constant_bound(f, lower).is_some() {
            continue;
        }
        let (lb, ub, _) = b.for_operands(f);
        let ops = if lower { lb } else { ub };
        let consts: Vec<Option<i64>> = ops.iter().map(|v| b.const_index_attr(*v)).collect();
        let Some(map) = b.affine_map(f, if lower { "lowerBoundMap" } else { "upperBoundMap" }) else { continue };
        let Ok(Some(r)) = map.constant_fold(&consts) else { continue };
        let v = if lower { r.iter().max() } else { r.iter().min() };
        b.set_for_bound(f, lower, Vec::new(), &AffineMap::constant(*v.expect("a bound")));
        folded = true;
    }
    let (mut lbo, mut ubo, _) = b.for_operands(f);
    if let (Some(mut lbm), Some(mut ubm)) = (b.affine_map(f, "lowerBoundMap"), b.affine_map(f, "upperBoundMap")) {
        let (plb, pub_) = (lbm.clone(), ubm.clone());
        b.compose_map(&mut lbm, &mut lbo);
        b.canonicalize_map_or_set(&mut lbm, &mut lbo);
        lbm = b.simplify_min_max_with(&lbm, &lbo, true);
        ubm = b.simplify_min_max_with(&ubm, &ubo, false);
        lbm = dedup_consecutive(lbm);
        b.compose_map(&mut ubm, &mut ubo);
        b.canonicalize_map_or_set(&mut ubm, &mut ubo);
        ubm = dedup_consecutive(ubm);
        if lbm != plb {
            b.set_for_bound(f, true, lbo.to_vec(), &lbm);
            folded = true;
        }
        if ubm != pub_ {
            b.set_for_bound(f, false, ubo.to_vec(), &ubm);
            folded = true;
        }
    }
    let (_, _, inits) = b.for_operands(f);
    let mut results: Option<Vec<ValueId>> = None;
    if b.trivial_trip_count(f) == Some(0) && !b.results(f).is_empty() {
        results = Some(inits.clone().to_vec());
    }
    if let Some(r) = empty_loop_folder(b, f) {
        results = Some(r);
    }
    match results {
        Some(r) => FoldResult::Results(r.into_iter().map(Folded::Value).collect()),
        None if folded => FoldResult::InPlace,
        None => FoldResult::Failed,
    }
}

pub(super) fn empty_loop_folder<'a, O: AffineRegistry<'a>>(b: &SSA<'a, O>, f: OpId) -> Option<Vec<ValueId>> {
    let body = b.blocks(b.region(f, 0))[0];
    if b.block_len(body) != 1 || b.results(f).is_empty() {
        return None;
    }
    let (_, _, inits) = b.for_operands(f);
    let trip = b.trivial_trip_count(f);
    if trip == Some(0) {
        return Some(inits.to_vec());
    }
    let y = b.first_op(body).expect("an op in the block");
    let iter_args = &b.args(body)[1..];
    let iv = b.args(body)[0];
    let (mut outside, mut unordered) = (false, false);
    let mut repl = Vec::new();
    for (i, v) in b.operands(y).to_vec().iter().enumerate() {
        if *v == iv {
            return None;
        }
        match iter_args.iter().position(|a| a == v) {
            None => {
                outside = true;
                repl.push(*v);
            }
            Some(pos) => {
                if pos != i {
                    unordered = true;
                }
                repl.push(inits[pos]);
            }
        }
    }
    if trip.is_none() && (outside || unordered) {
        return None;
    }
    if trip.is_some_and(|t| t >= 2) && unordered {
        return None;
    }
    Some(repl)
}

pub(super) fn fold_load<'a, O: AffineRegistry<'a>>(b: &mut SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    if fold_memref_cast(b, op) {
        return FoldResult::InPlace;
    }
    let Some(c) = constant_global(b, b.operand(op, 0)) else { return FoldResult::Failed };
    let elem = c.ty.element_type().clone();
    if c.is_splat() {
        return Folded::Attr(mlircontext::Const::scalar(c.values[0], elem).into()).into();
    }
    let Some(map) = b.affine_map(op, "map") else { return FoldResult::Failed };
    let Some(indices) = map.results.iter().map(AffineExpr::as_const).collect::<Option<Vec<i64>>>() else { return FoldResult::Failed };
    let Some(shape) = c.ty.shape().map(|s| s.iter().map(|d| if let mlircontext::Dim::Static(n) = d { *n } else { 1 }).collect::<Vec<i64>>()) else { return FoldResult::Failed };
    let at = indices.iter().zip(&shape).fold(0i64, |acc, (i, d)| acc * d + i);
    Folded::Attr(mlircontext::Const::scalar(c.at(at as usize), elem).into()).into()
}

pub(super) fn fold_parallel<'a, O: AffineRegistry<'a>>(b: &mut SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    let (Some(lbm), Some(ubm)) = (b.affine_map(op, "lowerBoundsMap"), b.affine_map(op, "upperBoundsMap")) else { return FoldResult::Failed };
    let n = (lbm.dims + lbm.syms) as usize;
    let all = b.operands(op).to_vec();
    let (lbo, ubo) = all.split_at(n.min(all.len()));
    let mut changed = false;
    let mut bounds = Vec::new();
    for (map, ops) in [(lbm, lbo), (ubm, ubo)] {
        let (mut m, mut o): (AffineMap, Vec<ValueId>) = (map.clone(), ops.to_vec().into());
        b.compose_map(&mut m, &mut o);
        changed |= m != map || o[..] != ops[..];
        bounds.push((m, o));
    }
    if !changed {
        return FoldResult::Failed;
    }
    let [(lm, lo), (um, uo)] = <[_; 2]>::try_from(bounds).ok().expect("two bounds");
    let mut ops = lo.to_vec();
    ops.extend(uo.iter().copied());
    b.set_operand_group(op, 0, &ops);
    if let Some(p) = b.get_mut::<affine::Parallel<'a>>(op) {
        p.lower_bounds_map = Attribute::from(&lm);
        p.upper_bounds_map = Attribute::from(&um);
    }
    FoldResult::InPlace
}

pub(super) fn fold_if<'a, O: AffineRegistry<'a>>(b: &mut SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    let Some(old) = b.integer_set(op, "condition") else { return FoldResult::Failed };
    let old_ops = b.operands(op).to_vec();
    let mut set = old.clone();
    let mut ops = old_ops.clone();
    if ops.iter().any(|v| b.def_of::<affine::Apply<'a>>(*v).is_some()) {
        let mut map = AffineMap { dims: set.dims, syms: set.syms, results: set.constraints.iter().map(|c| c.0.clone()).collect() };
        b.compose_map(&mut map, &mut ops);
        set = IntegerSet { dims: map.dims, syms: map.syms, constraints: map.results.into_iter().zip(set.constraints.iter().map(|c| c.1)).collect() };
    }
    b.canonicalize_map_or_set(&mut set, &mut ops);
    if set == old && ops == old_ops {
        return FoldResult::Failed;
    }
    b.set_operand_group(op, 0, &ops);
    if let Some(i) = b.get_mut::<affine::If<'a>>(op) {
        i.condition = Attribute::from(&set);
    }
    FoldResult::InPlace
}

pub(super) fn sort_min_max_terms(map: &AffineMap) -> Option<AffineMap> {
    let mut flat = Vec::new();
    for r in &map.results {
        if !r.is_pure_affine() {
            return None;
        }
        let (f, locals) = r.flatten(map.dims, map.syms)?;
        if locals != 0 {
            return None;
        }
        flat.push(f);
    }
    if flat.windows(2).all(|w| w[0] <= w[1]) {
        return None;
    }
    let mut perm: Vec<usize> = (0..map.results.len()).collect();
    perm.sort_by(|a, b| flat[*a].cmp(&flat[*b]));
    Some(AffineMap { results: perm.into_iter().map(|i| map.results[i].clone()).collect(), ..map.clone() })
}

/// An `affine.min` or an `affine.max`
#[derive(Clone, Copy)]
pub(super) enum MinMax {
    Min,
    Max,
}

impl MinMax {
    /// The op of this kind that defines `v`
    fn def<'a, O: AffineRegistry<'a>>(self, b: &SSA<'a, O>, v: ValueId) -> Option<OpId> {
        match self {
            MinMax::Min => b.def_of::<affine::Min<'a>>(v),
            MinMax::Max => b.def_of::<affine::Max<'a>>(v),
        }
    }
}

pub(super) fn replace_min_max<'a, O: AffineRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, kind: MinMax, map: &AffineMap, operands: &[ValueId]) -> bool {
    let (map_operands, map) = (operands.to_vec(), Attribute::from(map));
    match kind {
        MinMax::Min => rw.replace_with(op, affine::Min { map }, affine::Min::state(affine::MinParts { map_operands, operands_ty: Type::Index, result: Type::Index }, Vec::new(), None)),
        MinMax::Max => rw.replace_with(op, affine::Max { map }, affine::Max::state(affine::MaxParts { map_operands, operands_ty: Type::Index, result: Type::Index }, Vec::new(), None)),
    };
    true
}

pub(super) fn merge_min_max<'a, O: AffineRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, kind: MinMax) -> bool {
    let b = rw.ssa();
    let Some(old) = b.affine_map(op, "map") else { return false };
    let ops = b.operands(op);
    let (dims, syms) = (&ops[..old.dims as usize], &ops[old.dims as usize..]);
    let (mut nd, mut ns) = (dims.to_vec(), syms.to_vec());
    let mut exprs = Vec::new();
    let mut producers = Vec::new();
    for e in &old.results {
        let v = match e {
            AffineExpr::Sym(p) => Some(syms[*p as usize]),
            AffineExpr::Dim(p) => Some(dims[*p as usize]),
            _ => None,
        };
        if let Some(p) = v.and_then(|v| kind.def(b, v)) {
            producers.push(p);
            continue;
        }
        exprs.push(e.clone());
    }
    if producers.is_empty() {
        return false;
    }
    let (mut used_d, mut used_s) = (old.dims, old.syms);
    for p in producers {
        let Some(pm) = b.affine_map(p, "map") else { return false };
        let pops = b.operands(p);
        nd.extend(&pops[..pm.dims as usize]);
        ns.extend(&pops[pm.dims as usize..]);
        let dr: Vec<AffineExpr> = (0..pm.dims).map(|d| AffineExpr::Dim(d + used_d)).collect();
        let sr: Vec<AffineExpr> = (0..pm.syms).map(|s| AffineExpr::Sym(s + used_s)).collect();
        exprs.extend(pm.results.iter().map(|r| r.replace(&dr, &sr)));
        used_d += pm.dims;
        used_s += pm.syms;
    }
    let map = AffineMap { dims: used_d, syms: used_s, results: exprs };
    nd.extend(ns);
    replace_min_max(rw, op, kind, &map, &nd)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ofr {
    C(i64),
    V(ValueId),
    None,
}


pub(super) fn fold_delinearize<'a, O: AffineRegistry<'a>>(b: &mut SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    if b.fold_constant_basis(op) {
        return FoldResult::InPlace;
    }
    if b.results(op).len() == 1 {
        return Folded::Value(b.operand(op, 0)).into();
    }
    let Some(mut high) = b.const_index(b.operand(op, 0)) else { return FoldResult::Failed };
    if !b.dynamic_basis(op).is_empty() {
        return FoldResult::Failed;
    }
    let mut basis = b.dense_i64(op, "static_basis");
    if b.has_outer_bound(op) {
        basis.remove(0);
    }
    let ty = b.value_type(b.operand(op, 0)).clone();
    let attr = |v: i64| Attribute::Int { lit: format!("{v}").into(), ty: Some(ty.clone()) };
    let mut out = Vec::new();
    for m in basis.iter().rev() {
        out.push(Folded::Attr(attr(high.rem_euclid(*m))));
        high = high.div_euclid(*m);
    }
    out.push(Folded::Attr(attr(high)));
    out.reverse();
    FoldResult::Results(out)
}

pub(super) fn fold_linearize<'a, O: AffineRegistry<'a>>(b: &mut SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    if b.fold_constant_basis(op) {
        return FoldResult::InPlace;
    }
    let multi = b.multi_index(op);
    let ty = b.value_type(b.result(op, 0)).clone();
    if multi.is_empty() {
        return Folded::Attr(Attribute::Int { lit: "0".into(), ty: Some(ty) }).into();
    }
    if multi.len() == 1 {
        return Folded::Value(multi[0]).into();
    }
    let Some(idx) = multi.iter().map(|v| b.const_index(*v)).collect::<Option<Vec<i64>>>() else { return FoldResult::Failed };
    if !b.dynamic_basis(op).is_empty() {
        return FoldResult::Failed;
    }
    let basis = b.dense_i64(op, "static_basis");
    let (mut result, mut stride) = (0i64, 1i64);
    for (len, i) in basis.iter().rev().zip(idx.iter().rev()) {
        result += i * stride;
        stride *= len;
    }
    if !b.has_outer_bound(op) {
        result += idx[0] * stride;
    }
    Folded::Attr(Attribute::Int { lit: format!("{result}").into(), ty: Some(ty) }).into()
}



/// The map of affine op `op` and its map operands (the operand group from `start` on, one operand
/// per group before it) simplified in place; whether they changed
/// An `affine.apply` of `map` to `map_operands`, at the insertion point
pub(super) fn replace_by<'a, O: mlircontext::Registry + Contains<T>, T>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, new: (T, OperationState<'a>)) -> OpId {
    rw.replace_with(op, new.0, new.1)
}


pub(super) fn put_apply<'a, O: AffineRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, map: Attribute<'a>, map_operands: Vec<ValueId>) -> ValueId {
    rw.put(affine::Apply { map }, affine::Apply::state(affine::ApplyParts { map_operands, operands_ty: Type::Index, result: Type::Index }, Vec::new(), None))
}

pub(super) fn simplify_in_place<'a, O: AffineRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, start: usize) -> bool {
    let b = rw.ssa();
    let Some(map) = map_attr(b, op, "map") else { return false };
    let Some((map, ops)) = simplify_affine_op(b, op, &map, start) else { return false };
    rw.modify(op, |s| {
        s.set_operand_group(op, start, &ops);
        set_map(s, op, map);
    });
    true
}

/// The simplified map and operands of an affine op whose map is `map` and whose map operands start at `start`
pub(super) fn simplify_affine_op<'a, O: AffineRegistry<'a>>(b: &SSA<'a, O>, op: OpId, map: &Attribute<'a>, start: usize) -> Option<(Attribute<'a>, Vec<ValueId>)> {
    let old = AffineMap::try_from(map).ok()?;
    let old_ops = b.operands(op)[start..].to_vec();
    let mut map = old.clone();
    let mut ops: Vec<ValueId> = old_ops[..].into();
    b.compose_map(&mut map, &mut ops);
    b.canonicalize_map_or_set(&mut map, &mut ops);
    let map = b.simplify_map_with(&map, &ops);
    if map == old && ops[..] == old_ops[..] {
        return None;
    }
    Some((Attribute::from(&map), ops.to_vec()))
}

pub(super) fn single_result_min_max<'a, O: AffineRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let Some(map) = b.affine_map(op, "map").filter(|m| m.results.len() == 1) else { return false };
    let ops = b.operands(op).to_vec();
    replace_by(rw, op, (affine::Apply { map: Attribute::from(&map) }, affine::Apply::state(affine::ApplyParts { map_operands: ops.to_vec(), operands_ty: Type::Index, result: Type::Index }, Vec::new(), None)));
    true
}

pub(super) fn dedup_min_max<'a, O: AffineRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, kind: MinMax) -> bool {
    let b = rw.ssa();
    let Some(map) = b.affine_map(op, "map") else { return false };
    let mut exprs: Vec<AffineExpr> = Vec::new();
    for e in &map.results {
        if !exprs.contains(e) {
            exprs.push(e.clone());
        }
    }
    if exprs.len() == map.results.len() {
        return false;
    }
    let ops = b.operands(op).to_vec();
    replace_min_max(rw, op, kind, &AffineMap { results: exprs, ..map }, &ops)
}

pub(super) fn order_min_max<'a, O: AffineRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, kind: MinMax) -> bool {
    let b = rw.ssa();
    let Some(map) = b.affine_map(op, "map").and_then(|m| sort_min_max_terms(&m)) else { return false };
    let ops = b.operands(op).to_vec();
    replace_min_max(rw, op, kind, &map, &ops)
}


// ---- what the rewriter made (legacy Rewriter methods, now free functions) ----

pub(super) fn delinearize<'a, O: AffineRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, index: ValueId, basis: &[Ofr], outer: bool) -> Vec<ValueId> {
    let (basis, outer) = if outer && basis.first() == Some(&Ofr::None) { (&basis[1..], false) } else { (basis, outer) };
    let mut dynamic = Vec::new();
    let statics: Vec<i64> = basis
        .iter()
        .map(|o| match o {
            Ofr::C(c) => *c,
            Ofr::V(v) => {
                dynamic.push(*v);
                i64::MIN
            }
            Ofr::None => i64::MIN,
        })
        .collect();
    let n = if outer { statics.len() } else { statics.len() + 1 };
    let ty = rw.ssa().value_type(index).clone();
    let parts = affine::AffineDelinearizeIndexOpParts { linear_index: index, dynamic_basis: dynamic, linear_index_ty: ty.clone(), dynamic_basis_ty: Type::Index, multi_index: vec![ty; n] };
    let o = rw.create(affine::AffineDelinearizeIndexOp { static_basis: Attribute::dense_i64(&statics) }, affine::AffineDelinearizeIndexOp::state(parts, Vec::new(), None));
    rw.ssa().results(o).to_vec()
}

pub(super) fn linearize_op<'a>(multi: &[ValueId], basis: &[Ofr], disjoint: bool, ty: Type<'a>) -> (affine::AffineLinearizeIndexOp<'a>, OperationState<'a>) {
    let basis = if basis.first() == Some(&Ofr::None) { &basis[1..] } else { basis };
    let mut dynamic = Vec::new();
    let statics: Vec<i64> = basis
        .iter()
        .map(|o| match o {
            Ofr::C(c) => *c,
            Ofr::V(v) => {
                dynamic.push(*v);
                i64::MIN
            }
            Ofr::None => i64::MIN,
        })
        .collect();
    let parts = affine::AffineLinearizeIndexOpParts { multi_index: multi.to_vec(), dynamic_basis: dynamic, dynamic_basis_ty: Type::Index, linear_index: ty };
    (affine::AffineLinearizeIndexOp { static_basis: Attribute::dense_i64(&statics), disjoint }, affine::AffineLinearizeIndexOp::state(parts, Vec::new(), None))
}

pub(super) fn linearize<'a, O: AffineRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, multi: &[ValueId], basis: &[Ofr], disjoint: bool) -> ValueId {
    let ty = multi.first().map_or(Type::Index, |v| rw.ssa().value_type(*v).clone());
    let new = linearize_op(multi, basis, disjoint, ty);
    rw.put(new.0, new.1)
}

pub(super) fn zero_of<'a, O: AffineRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, ty: &Type<'a>) -> ValueId {
    let value = match ty {
        Type::Index => Attribute::index(0),
        t => mlircontext::Const::splat(mlircontext::Scalar::Int(mlircontext::ApInt::zero(64)), t.clone()).into(),
    };
    rw.put(arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result: ty.clone() }, Vec::new(), None))
}

pub(super) fn product<'a, O: AffineRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, terms: &[Ofr]) -> Ofr {
    let mut e = AffineExpr::Const(1);
    let mut dynamic = Vec::new();
    for t in terms {
        match rw.ssa().ofr_const(*t) {
            _ if *t == Ofr::None => return Ofr::None,
            Some(c) => e = e.mul(AffineExpr::Const(c)),
            None => {
                let Ofr::V(v) = t else { unreachable!() };
                e = e.mul(AffineExpr::Sym(dynamic.len() as u32));
                dynamic.push(*v);
            }
        }
    }
    if let Some(c) = e.as_const() {
        return Ofr::C(c);
    }
    let mut syms = 0;
    e.walk(&mut |x| {
        if let AffineExpr::Sym(s) = x {
            syms = syms.max(s + 1);
        }
    });
    let map = AffineMap { dims: 0, syms, results: vec![e] };
    Ofr::V(put_apply(rw, Attribute::from(&map), dynamic))
}
