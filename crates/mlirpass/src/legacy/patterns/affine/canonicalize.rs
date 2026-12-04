use alloc::collections::BTreeMap;
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{arith, Attribute, Type};

use crate::{Body, Def, Fold, Folded, OpId, RegionId, ValueId};
use mlirformat::{affine, affine_ops, memref, AffineExpr, AffineMap, IntegerSet, Trait};
use mlirformat::tensor;

pub trait MapOrSet: Clone {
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

impl<'a> Body<'a> {
    pub fn affine_map(&self, op: OpId, name: &str) -> Option<AffineMap> {
        AffineMap::try_from(&self[op].get(name)?).ok()
    }

    pub fn integer_set(&self, op: OpId, name: &str) -> Option<IntegerSet> {
        IntegerSet::try_from(&self[op].get(name)?).ok()
    }

    fn parent_region_of(&self, v: ValueId) -> Option<RegionId> {
        match self[v].def {
            Def::Result(o, _) => self[o].parent.and_then(|b| self[b].parent),
            Def::Arg(b, _) => self[b].parent,
        }
    }

    pub fn is_top_level_value(&self, v: ValueId) -> bool {
        let owner = match self[v].def {
            Def::Arg(b, _) => self.block_owner(b),
            Def::Result(o, _) => self.parent_op(o),
        };
        owner.is_some_and(|p| self.has(p, Trait::AffineScope))
    }

    pub fn affine_scope(&self, op: OpId) -> Option<RegionId> {
        let mut cur = op;
        while let Some(p) = self.parent_op(cur) {
            if self.has(p, Trait::AffineScope) {
                return self[cur].parent.and_then(|b| self[b].parent);
            }
            cur = p;
        }
        None
    }

    fn is_index(&self, v: ValueId) -> bool {
        matches!(self[v].ty, Type::Index)
    }

    pub fn affine_iv_owner(&self, v: ValueId) -> Option<OpId> {
        let Def::Arg(b, _) = self[v].def else { return None };
        let o = self.block_owner(b)?;
        (self[o].is::<affine_ops::For>() || self[o].is::<affine_ops::Parallel>()).then_some(o)
    }

    pub fn affine_for_iv_owner(&self, v: ValueId) -> Option<OpId> {
        self.affine_iv_owner(v).filter(|o| self[*o].is::<affine_ops::For>())
    }

    pub fn is_valid_dim(&self, v: ValueId) -> bool {
        if !self.is_index(v) {
            return false;
        }
        if let Def::Result(o, _) = self[v].def {
            return self.is_valid_dim_in(v, self.affine_scope(o));
        }
        if self.affine_iv_owner(v).is_some() {
            return true;
        }
        let Def::Arg(b, _) = self[v].def else { unreachable!() };
        self.block_owner(b).is_some_and(|p| self.has(p, Trait::AffineScope))
    }

    pub fn is_valid_dim_in(&self, v: ValueId, region: Option<RegionId>) -> bool {
        if !self.is_index(v) {
            return false;
        }
        if self.is_valid_symbol_in(v, region) {
            return true;
        }
        let Def::Result(op, _) = self[v].def else { return self.affine_iv_owner(v).is_some() };
        if self[op].is::<affine_ops::Apply>() || self[op].is::<affine::AffineDelinearizeIndexOp>() || self[op].is::<affine::AffineLinearizeIndexOp>() { self[op].operands().iter().all(|o| self.is_valid_dim_in(*o, region)) } else if self[op].is::<memref::DimOp>() || self[op].is::<tensor::DimOp>() { self.is_top_level_value(self[op].operands()[0]) } else { false }
    }

    pub fn is_valid_symbol(&self, v: ValueId) -> bool {
        if !self.is_index(v) {
            return false;
        }
        if self.is_top_level_value(v) {
            return true;
        }
        match self[v].def {
            Def::Result(o, _) => self.is_valid_symbol_in(v, self.affine_scope(o)),
            Def::Arg(..) => false,
        }
    }

    fn top_level_or_above(&self, v: ValueId, region: RegionId) -> bool {
        let pr = self.parent_region_of(v);
        let mut r = Some(region);
        while let Some(reg) = r {
            if pr == Some(reg) {
                return true;
            }
            let op = self[reg].parent;
            if self.has(op, Trait::IsIsolatedFromAbove) {
                break;
            }
            r = self[op].parent.and_then(|b| self[b].parent);
        }
        false
    }

    pub fn is_valid_symbol_in(&self, v: ValueId, region: Option<RegionId>) -> bool {
        if !self.is_index(v) {
            return false;
        }
        if let Some(r) = region
            && self.top_level_or_above(v, r)
        {
            return true;
        }
        let Def::Result(d, _) = self[v].def else { return false };
        if self.has(d, Trait::ConstantLike) {
            return true;
        }
        if self.is_pure(d) && self[d].operands().iter().all(|o| self.is_valid_symbol_in(*o, region)) {
            return true;
        }
        if self[d].is::<memref::DimOp>() || self[d].is::<tensor::DimOp>() {
            return self.dim_op_valid_symbol(d, region);
        }
        false
    }

    fn dim_op_valid_symbol(&self, d: OpId, region: Option<RegionId>) -> bool {
        let shaped = self[d].operands()[0];
        if self.is_top_level_value(shaped) {
            return true;
        }
        let Def::Result(mut op, _) = self[shaped].def else { return false };
        let Some(index) = self.const_index(self[d].operands()[1]) else { return false };
        while self[op].is::<memref::CastOp>() {
            let s = self[op].operands()[0];
            if self[s].ty.shape().is_none() {
                return false;
            }
            let Def::Result(o, _) = self[s].def else { return false };
            op = o;
        }
        if !(self[op].is::<memref::ViewOp>() || self[op].is::<memref::SubViewOp>() || self[op].is::<memref::AllocOp>()) {
            return false;
        }
        let rt = &self[self[op].results[0]].ty;
        let Some(shape) = rt.shape() else { return false };
        let Some(dim) = shape.get(index as usize) else { return false };
        if matches!(dim, mlirformat::Dim::Static(_)) {
            return true;
        }
        let pos = shape[..index as usize].iter().filter(|d| !matches!(d, mlirformat::Dim::Static(_))).count();
        let sizes: &[ValueId] = if let Some(a) = self[op].typed::<memref::AllocOp>() {
            &a.dynamic_sizes
        } else if let Some(v) = self[op].typed::<memref::ViewOp>() {
            &v.sizes
        } else if let Some(s) = self[op].typed::<memref::SubViewOp>() {
            &s.sizes
        } else {
            return false;
        };
        sizes.get(pos).is_some_and(|s| self.is_valid_symbol_in(*s, region))
    }

    fn promote_symbols<M: MapOrSet>(&self, m: &mut M, ops: &mut crate::Ids<ValueId>) {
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

    fn demote_dims<M: MapOrSet>(&self, m: &mut M, ops: &mut crate::Ids<ValueId>) {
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

    pub fn canonicalize_map_or_set<M: MapOrSet>(&self, m: &mut M, ops: &mut crate::Ids<ValueId>) {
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
        let d = self.def_op(v)?;
        if !self.has(d, Trait::ConstantLike) {
            return None;
        }
        self.const_index(v)
    }

    fn replace_dim_or_sym(&self, map: &mut AffineMap, pos: usize, dims: &mut Vec<Option<ValueId>>, syms: &mut Vec<Option<ValueId>>) -> bool {
        let is_dim = pos < dims.len();
        let p = if is_dim { pos } else { pos - dims.len() };
        let Some(v) = (if is_dim { dims[p] } else { syms[p] }) else { return false };
        if let Some(d) = self.def_of::<affine::AffineDelinearizeIndexOp>(v) {
            return self.replace_delinearize_inverse(d, v, map, dims, syms);
        }
        let Some(apply) = self.def_of::<affine_ops::Apply>(v) else { return false };
        if is_dim {
            dims[p] = None;
        } else {
            syms[p] = None;
        }
        let Some(mut cm) = self.affine_map(apply, "map") else { return false };
        let mut cops = self[apply].operands();
        self.canonicalize_map_or_set(&mut cm, &mut cops);
        let repl = cm.shifted(dims.len() as u32, syms.len() as u32).results[0].clone();
        let to_replace = if is_dim { AffineExpr::Dim(p as u32) } else { AffineExpr::Sym(p as u32) };
        dims.extend(cops[..cm.dims as usize].iter().map(|v| Some(*v)));
        syms.extend(cops[cm.dims as usize..].iter().map(|v| Some(*v)));
        *map = map.replace_expr(&to_replace, &repl, dims.len() as u32, syms.len() as u32);
        true
    }

    fn replace_delinearize_inverse(&self, d: OpId, v: ValueId, map: &mut AffineMap, dims: &mut Vec<Option<ValueId>>, syms: &mut Vec<Option<ValueId>>) -> bool {
        if !self.dynamic_basis(d).is_empty() || self[d].results.last() != Some(&v) {
            return false;
        }
        let n = self[d].results.len();
        let mut res: Vec<Option<AffineExpr>> = vec![None; n];
        for (pos, x) in dims.iter().enumerate() {
            if let Some(x) = x
                && let Def::Result(o, r) = self[*x].def
                && o == d
            {
                res[r as usize] = Some(AffineExpr::Dim(pos as u32));
            }
        }
        for (pos, x) in syms.iter().enumerate() {
            if let Some(x) = x
                && let Def::Result(o, r) = self[*x].def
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
            dims.push(Some(self[d].operands()[0]));
        } else {
            syms.push(Some(self[d].operands()[0]));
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

    pub fn compose_map(&self, map: &mut AffineMap, ops: &mut crate::Ids<ValueId>) {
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

    pub fn fully_compose_map(&self, map: &mut AffineMap, ops: &mut crate::Ids<ValueId>) {
        while ops.iter().any(|v| self.def_of::<affine_ops::Apply>(*v).is_some()) {
            self.compose_map(map, ops);
        }
    }

    pub fn for_constant_bound(&self, f: OpId, lower: bool) -> Option<i64> {
        self.affine_map(f, if lower { "lowerBoundMap" } else { "upperBoundMap" })?.single_constant().filter(|_| {
            let m = self.affine_map(f, if lower { "lowerBoundMap" } else { "upperBoundMap" }).expect("map");
            m.dims == 0 && m.syms == 0
        })
    }

    pub fn for_step(&self, f: OpId) -> i64 {
        match self[f].get("step") {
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
        use mlirformat::AffineBin as B;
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

    pub fn simplify_map_with(&self, map: &AffineMap, ops: &[ValueId]) -> AffineMap {
        AffineMap { results: map.results.iter().map(|r| self.simplify_expr_with(r, map.dims, map.syms, ops)).collect(), ..map.clone() }
    }

    pub fn simplify_min_max_with(&self, map: &AffineMap, ops: &[ValueId], is_max: bool) -> AffineMap {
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
}

fn shorten_add_chains(e: &AffineExpr, expected: &[AffineExpr], new: &AffineExpr, repl: &mut Vec<(AffineExpr, AffineExpr)>) {
    use mlirformat::AffineBin as B;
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

fn fold_apply<'a>(b: &mut Body<'a>, op: OpId) -> Fold<'a> {
    let Some(map) = b.affine_map(op, "map") else { return Fold::Failed };
    let Some(e) = map.results.first() else { return Fold::Failed };
    match e {
        AffineExpr::Dim(d) => return Folded::Value(b[op].operands()[*d as usize]).into(),
        AffineExpr::Sym(s) => return Folded::Value(b[op].operands()[(map.dims + s) as usize]).into(),
        _ => {}
    }
    let consts: Vec<Option<i64>> = b[op].operands().iter().map(|v| b.const_index(*v)).collect();
    match map.constant_fold(&consts) {
        Err(()) => Folded::Attr(Attribute::dialect("ub.poison", "")).into(),
        Ok(Some(r)) => Folded::Attr(Attribute::index(r[0])).into(),
        Ok(None) => Fold::Failed,
    }
}

fn fold_min_max<'a>(b: &mut Body<'a>, op: OpId) -> Fold<'a> {
    let Some(map) = b.affine_map(op, "map") else { return Fold::Failed };
    let consts: Vec<Option<i64>> = b[op].operands().iter().map(|v| b.const_index(*v)).collect();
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
        return Folded::Value(b[op].operands()[0]).into();
    }
    let Some(results) = results.filter(|r| !r.is_empty()) else {
        if folded == map {
            return Fold::Failed;
        }
        b[op].set("map", Attribute::from(&folded));
        return Fold::InPlace;
    };
    let v = if b[op].is::<affine_ops::Min>() { results.iter().min() } else { results.iter().max() };
    Folded::Attr(Attribute::index(*v.expect("non-empty"))).into()
}

impl<'a> Body<'a> {
    /// The lower bound operands, upper bound operands and inits of `affine.for` `f`
    fn for_operands(&self, f: OpId) -> (crate::Ids<ValueId>, crate::Ids<ValueId>, crate::Ids<ValueId>) {
        let f = self[f].typed::<affine_ops::For>().expect("an affine.for");
        (f.lower_bound_operands.iter().copied().collect(), f.upper_bound_operands.iter().copied().collect(), f.inits.iter().copied().collect())
    }

    /// Gives `affine.for` `f` the lower (or upper) bound `map` of operands `ops`
    fn set_for_bound(&mut self, f: OpId, lower: bool, ops: Vec<ValueId>, map: &AffineMap) {
        let map = Attribute::from(map);
        self.update::<affine_ops::For>(f, |f| {
            if lower {
                (f.lower_bound_operands, f.lower_bound_map) = (ops, map);
            } else {
                (f.upper_bound_operands, f.upper_bound_map) = (ops, map);
            }
        });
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
}

fn dedup_consecutive(m: AffineMap) -> AffineMap {
    let mut r: Vec<AffineExpr> = Vec::new();
    for e in m.results {
        if r.last() != Some(&e) {
            r.push(e);
        }
    }
    AffineMap { results: r, ..m }
}

fn fold_for<'a>(b: &mut Body<'a>, f: OpId) -> Fold<'a> {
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
    if b.trivial_trip_count(f) == Some(0) && !b[f].results.is_empty() {
        results = Some(inits.clone().to_vec());
    }
    if let Some(r) = empty_loop_folder(b, f) {
        results = Some(r);
    }
    match results {
        Some(r) => Fold::Results(r.into_iter().map(Folded::Value).collect()),
        None if folded => Fold::InPlace,
        None => Fold::Failed,
    }
}

fn empty_loop_folder(b: &Body<'_>, f: OpId) -> Option<Vec<ValueId>> {
    let body = b[b[f].regions()[0]].blocks[0];
    if b.len_ops(body) != 1 || b[f].results.is_empty() {
        return None;
    }
    let (_, _, inits) = b.for_operands(f);
    let trip = b.trivial_trip_count(f);
    if trip == Some(0) {
        return Some(inits.to_vec());
    }
    let y = b.first_op(body).expect("an op in the block");
    let iter_args = &b[body].args[1..];
    let iv = b[body].args[0];
    let (mut outside, mut unordered) = (false, false);
    let mut repl = Vec::new();
    for (i, v) in b[y].operands().iter().enumerate() {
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

fn fold_load<'a>(b: &mut Body<'a>, op: OpId) -> Fold<'a> {
    if b.fold_memref_cast(op, None) {
        return Fold::InPlace;
    }
    let Some(c) = b.constant_global(b[op].operands()[0]) else { return Fold::Failed };
    let elem = c.ty.element_type().clone();
    if c.is_splat() {
        return Folded::Attr(mlirformat::Const::scalar(c.values[0], elem).into()).into();
    }
    let Some(map) = b.affine_map(op, "map") else { return Fold::Failed };
    let Some(indices) = map.results.iter().map(AffineExpr::as_const).collect::<Option<Vec<i64>>>() else { return Fold::Failed };
    let Some(shape) = c.ty.shape().map(|s| s.iter().map(|d| if let mlirformat::Dim::Static(n) = d { *n } else { 1 }).collect::<Vec<i64>>()) else { return Fold::Failed };
    let at = indices.iter().zip(&shape).fold(0i64, |acc, (i, d)| acc * d + i);
    Folded::Attr(mlirformat::Const::scalar(c.at(at as usize), elem).into()).into()
}

fn fold_parallel<'a>(b: &mut Body<'a>, op: OpId) -> Fold<'a> {
    let (Some(lbm), Some(ubm)) = (b.affine_map(op, "lowerBoundsMap"), b.affine_map(op, "upperBoundsMap")) else { return Fold::Failed };
    let n = (lbm.dims + lbm.syms) as usize;
    let all = b[op].operands();
    let (lbo, ubo) = all.split_at(n.min(all.len()));
    let mut changed = false;
    let mut bounds = Vec::new();
    for (map, ops) in [(lbm, lbo), (ubm, ubo)] {
        let (mut m, mut o): (AffineMap, crate::Ids<ValueId>) = (map.clone(), ops.to_vec().into());
        b.compose_map(&mut m, &mut o);
        changed |= m != map || o[..] != ops[..];
        bounds.push((m, o));
    }
    if !changed {
        return Fold::Failed;
    }
    let [(lm, lo), (um, uo)] = <[_; 2]>::try_from(bounds).ok().expect("two bounds");
    let mut ops = lo.to_vec();
    ops.extend(uo.iter().copied());
    b.set_operands(op, ops);
    b[op].set("lowerBoundsMap", Attribute::from(&lm));
    b[op].set("upperBoundsMap", Attribute::from(&um));
    Fold::InPlace
}

fn fold_if<'a>(b: &mut Body<'a>, op: OpId) -> Fold<'a> {
    let Some(old) = b.integer_set(op, "condition") else { return Fold::Failed };
    let old_ops = b[op].operands();
    let mut set = old.clone();
    let mut ops = old_ops.clone();
    if ops.iter().any(|v| b.def_of::<affine_ops::Apply>(*v).is_some()) {
        let mut map = AffineMap { dims: set.dims, syms: set.syms, results: set.constraints.iter().map(|c| c.0.clone()).collect() };
        b.compose_map(&mut map, &mut ops);
        set = IntegerSet { dims: map.dims, syms: map.syms, constraints: map.results.into_iter().zip(set.constraints.iter().map(|c| c.1)).collect() };
    }
    b.canonicalize_map_or_set(&mut set, &mut ops);
    if set == old && ops == old_ops {
        return Fold::Failed;
    }
    b.set_operands(op, ops);
    b[op].set("condition", Attribute::from(&set));
    Fold::InPlace
}

fn sort_min_max_terms(map: &AffineMap) -> Option<AffineMap> {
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
enum MinMax {
    Min,
    Max,
}

impl MinMax {
    /// The op of this kind that defines `v`
    fn def(self, b: &Body<'_>, v: ValueId) -> Option<OpId> {
        match self {
            MinMax::Min => b.def_of::<affine_ops::Min>(v),
            MinMax::Max => b.def_of::<affine_ops::Max>(v),
        }
    }
}

fn replace_min_max(rw: &mut crate::Rewriter<'_, '_>, op: OpId, kind: MinMax, map: &AffineMap, operands: &[ValueId]) -> bool {
    let (ops, map) = (operands.to_vec(), Attribute::from(map));
    match kind {
        MinMax::Min => rw.replace_by(op, affine_ops::Min { map_operands: ops, map, operands_ty: Type::Index, result: Type::Index, ..Default::default() }),
        MinMax::Max => rw.replace_by(op, affine_ops::Max { map_operands: ops, map, operands_ty: Type::Index, result: Type::Index, ..Default::default() }),
    };
    true
}

fn merge_min_max(rw: &mut crate::Rewriter<'_, '_>, op: OpId, kind: MinMax) -> bool {
    let b = &*rw.body;
    let Some(old) = b.affine_map(op, "map") else { return false };
    let ops = &b[op].operands();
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
        let pops = &b[p].operands();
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
enum Ofr {
    C(i64),
    V(ValueId),
    None,
}

impl<'a> Body<'a> {
    fn dynamic_basis(&self, op: OpId) -> Vec<ValueId> {
        if let Some(d) = self[op].typed::<affine::AffineDelinearizeIndexOp>() {
            return d.dynamic_basis.clone();
        }
        self[op].typed::<affine::AffineLinearizeIndexOp>().map(|l| l.dynamic_basis.clone()).unwrap_or_default()
    }

    fn multi_index(&self, op: OpId) -> Vec<ValueId> {
        self[op].typed::<affine::AffineLinearizeIndexOp>().map(|l| l.multi_index.clone()).unwrap_or_default()
    }

    fn mixed_basis(&self, op: OpId) -> Vec<Ofr> {
        let mut d = self.dynamic_basis(op).into_iter();
        self.dense_i64(op, "static_basis").into_iter().map(|b| if b == i64::MIN { Ofr::V(d.next().expect("dynamic basis")) } else { Ofr::C(b) }).collect()
    }

    fn disjoint(&self, op: OpId) -> bool {
        matches!(self[op].get("disjoint"), Some(Attribute::Unit | Attribute::Bool(true)))
    }

    fn has_outer_bound(&self, op: OpId) -> bool {
        let n = if self[op].is::<affine::AffineDelinearizeIndexOp>() { self[op].results.len() } else { self.multi_index(op).len() };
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
            Ofr::V(v) => self.splat_int(v).map(|i| i.signed() as i64),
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
        let delin = self[op].is::<affine::AffineDelinearizeIndexOp>();
        let mut operands = if delin { vec![self[op].operands()[0]] } else { self.multi_index(op) };
        let n = operands.len();
        operands.extend(&keep);
        self.set_operands(op, operands);
        if !delin {
            self[op].set("operandSegmentSizes", Attribute::DenseArray { ty: Type::int(32), values: vec![format!("{n}").into(), format!("{}", keep.len()).into()].into() });
        }
        self[op].set("static_basis", Attribute::dense_i64(&statics));
        true
    }
}

fn fold_delinearize<'a>(b: &mut Body<'a>, op: OpId) -> Fold<'a> {
    if b.fold_constant_basis(op) {
        return Fold::InPlace;
    }
    if b[op].results.len() == 1 {
        return Folded::Value(b[op].operands()[0]).into();
    }
    let Some(mut high) = b.const_index(b[op].operands()[0]) else { return Fold::Failed };
    if !b.dynamic_basis(op).is_empty() {
        return Fold::Failed;
    }
    let mut basis = b.dense_i64(op, "static_basis");
    if b.has_outer_bound(op) {
        basis.remove(0);
    }
    let ty = b[b[op].operands()[0]].ty.clone();
    let attr = |v: i64| Attribute::Int { lit: format!("{v}").into(), ty: Some(ty.clone()) };
    let mut out = Vec::new();
    for m in basis.iter().rev() {
        out.push(Folded::Attr(attr(high.rem_euclid(*m))));
        high = high.div_euclid(*m);
    }
    out.push(Folded::Attr(attr(high)));
    out.reverse();
    Fold::Results(out)
}

fn fold_linearize<'a>(b: &mut Body<'a>, op: OpId) -> Fold<'a> {
    if b.fold_constant_basis(op) {
        return Fold::InPlace;
    }
    let multi = b.multi_index(op);
    let ty = b[b[op].results[0]].ty.clone();
    if multi.is_empty() {
        return Folded::Attr(Attribute::Int { lit: "0".into(), ty: Some(ty) }).into();
    }
    if multi.len() == 1 {
        return Folded::Value(multi[0]).into();
    }
    let Some(idx) = multi.iter().map(|v| b.const_index(*v)).collect::<Option<Vec<i64>>>() else { return Fold::Failed };
    if !b.dynamic_basis(op).is_empty() {
        return Fold::Failed;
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

impl<'a> crate::Rewriter<'_, 'a> {
    fn delinearize(&mut self, index: ValueId, basis: &[Ofr], outer: bool) -> Vec<ValueId> {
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
        let ty = self.body[index].ty.clone();
        let o = self.emit(affine::AffineDelinearizeIndexOp { linear_index: index, dynamic_basis: dynamic, static_basis: Attribute::dense_i64(&statics), linear_index_ty: ty.clone(), dynamic_basis_ty: Type::Index, multi_index: vec![ty; n], ..Default::default() });
        self.body[o].results.clone().to_vec()
    }

    fn linearize_op(&self, multi: &[ValueId], basis: &[Ofr], disjoint: bool, ty: Type<'a>) -> affine::AffineLinearizeIndexOp<'a> {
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
        affine::AffineLinearizeIndexOp { multi_index: multi.to_vec(), dynamic_basis: dynamic, static_basis: Attribute::dense_i64(&statics), disjoint, dynamic_basis_ty: Type::Index, linear_index: ty, ..Default::default() }
    }

    fn linearize(&mut self, multi: &[ValueId], basis: &[Ofr], disjoint: bool) -> ValueId {
        let ty = multi.first().map_or(Type::Index, |v| self.body[*v].ty.clone());
        let new = self.linearize_op(multi, basis, disjoint, ty);
        self.put(new)
    }

    fn zero_of(&mut self, ty: &Type<'a>) -> ValueId {
        let value = match ty {
            Type::Index => Attribute::index(0),
            t => mlirformat::Const::splat(mlirformat::Scalar::Int(mlirformat::ApInt::zero(64)), t.clone()).into(),
        };
        let o = self.emit(arith::Constant { value, result: ty.clone(), ..Default::default() });
        self.body[o].results[0]
    }

    fn product(&mut self, terms: &[Ofr]) -> Ofr {
        let mut e = AffineExpr::Const(1);
        let mut dynamic = Vec::new();
        for t in terms {
            match self.body.ofr_const(*t) {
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
        Ofr::V(self.put(affine_ops::Apply { map_operands: dynamic, map: Attribute::from(&map), operands_ty: Type::Index, result: Type::Index, ..Default::default() }))
    }
}

/// The simplified map and operands of an affine op whose map is `map` and whose map operands start at `start`
fn simplify_affine_op<'a>(b: &Body<'a>, op: OpId, map: &Attribute<'a>, start: usize) -> Option<(Attribute<'a>, Vec<ValueId>)> {
    let old = AffineMap::try_from(map).ok()?;
    let old_ops = b[op].operands()[start..].to_vec();
    let mut map = old.clone();
    let mut ops: crate::Ids<ValueId> = old_ops[..].into();
    b.compose_map(&mut map, &mut ops);
    b.canonicalize_map_or_set(&mut map, &mut ops);
    let map = b.simplify_map_with(&map, &ops);
    if map == old && ops[..] == old_ops[..] {
        return None;
    }
    Some((Attribute::from(&map), ops.to_vec()))
}

pub struct AffineCanon;

#[crate::patterns]
impl AffineCanon {
    #[rewrite(affine::AffineDelinearizeIndexOp)]
    fn cancel_delinearize_of_linearize_disjoint_exact_tail<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine::AffineDelinearizeIndexOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(lin) = b.def_of::<affine::AffineLinearizeIndexOp>(b[op].operands()[0]) else { return false };
        if !b.disjoint(lin) {
            return false;
        }
        let ins = b.multi_index(lin);
        let (lb, db) = (b.mixed_basis(lin), b.mixed_basis(op));
        let matches = lb.iter().rev().zip(db.iter().rev()).take_while(|(a, c)| a == c).count();
        if matches == 0 {
            return false;
        }
        if matches == lb.len() && matches == db.len() && ins.len() == b[op].results.len() {
            rw.replace_op(op, &ins);
            return true;
        }
        let outer = b.has_outer_bound(op);
        rw.set_before(op);
        let nl = rw.linearize(&ins[..ins.len() - matches], &lb[..lb.len() - matches], true);
        let mut results = rw.delinearize(nl, &db[..db.len() - matches], outer);
        results.extend(&ins[ins.len() - matches..]);
        rw.replace_op(op, &results);
        true
    }

    #[rewrite(affine::AffineDelinearizeIndexOp)]
    fn drop_unit_extent_basis<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine::AffineDelinearizeIndexOp<'a>) -> bool {
        let b = &*rw.body;
        let padded = b.padded_basis(op);
        let n = b[op].results.len();
        let index = b[op].operands()[0];
        let unit: Vec<bool> = padded.iter().map(|o| *o != Ofr::None && b.ofr_const(*o) == Some(1)).collect();
        let new_basis: Vec<Ofr> = padded.iter().zip(&unit).filter(|(_, u)| !**u).map(|(o, _)| *o).collect();
        if new_basis.len() == n {
            return false;
        }
        rw.set_before(op);
        let mut zero = None;
        let mut repl = vec![None; n];
        for (i, u) in unit.iter().enumerate() {
            if *u {
                let ty = rw.body[index].ty.clone();
                let z = *zero.get_or_insert_with(|| rw.zero_of(&ty));
                repl[i] = Some(z);
            }
        }
        if !new_basis.is_empty() {
            let mut fresh = rw.delinearize(index, &new_basis, true).into_iter();
            for r in &mut repl {
                if r.is_none() {
                    *r = fresh.next();
                }
            }
        }
        let repl: Vec<ValueId> = repl.into_iter().map(|r| r.expect("replaced")).collect();
        rw.replace_op(op, &repl);
        true
    }

    #[rewrite(affine::AffineDelinearizeIndexOp)]
    fn split_delinearize_spanning_last_linearize_arg<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine::AffineDelinearizeIndexOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(lin) = b.def_of::<affine::AffineLinearizeIndexOp>(b[op].operands()[0]) else { return false };
        if !b.disjoint(lin) {
            return false;
        }
        let lsb = b.dense_i64(lin, "static_basis");
        let Some(&target) = lsb.last() else { return false };
        if target == i64::MIN {
            return false;
        }
        let basis = b.dense_i64(op, "static_basis");
        let (mut size, mut elems) = (1i64, 0usize);
        for e in basis.iter().rev() {
            if *e == i64::MIN {
                return false;
            }
            size *= e;
            elems += 1;
            if size > target {
                return false;
            }
            if size == target {
                break;
            }
        }
        if size < target || elems < 2 {
            return false;
        }
        let ins = b.multi_index(lin);
        let lin_dyn = b.dynamic_basis(lin);
        let lin_basis: Vec<Ofr> = { let mut d = lin_dyn.iter(); lsb[..lsb.len() - 1].iter().map(|x| if *x == i64::MIN { Ofr::V(*d.next().expect("dyn")) } else { Ofr::C(*x) }).collect() };
        let del_dyn = b.dynamic_basis(op);
        let del_basis: Vec<Ofr> = { let mut d = del_dyn.iter(); basis[..basis.len() - elems].iter().map(|x| if *x == i64::MIN { Ofr::V(*d.next().expect("dyn")) } else { Ofr::C(*x) }).collect() };
        let outer = b.has_outer_bound(op);
        let back: Vec<Ofr> = basis[basis.len() - elems..].iter().map(|x| Ofr::C(*x)).collect();
        let last = *ins.last().expect("an index");
        rw.set_before(op);
        let without = rw.linearize(&ins[..ins.len() - 1], &lin_basis, true);
        let mut results = rw.delinearize(without, &del_basis, outer);
        results.extend(rw.delinearize(last, &back, true));
        rw.replace_op(op, &results);
        true
    }

    #[rewrite(affine::AffineLinearizeIndexOp)]
    fn cancel_linearize_of_delinearize_portion<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine::AffineLinearizeIndexOp<'a>) -> bool {
        let b = &*rw.body;
        let lin_basis = b.padded_basis(op);
        let multi = b.multi_index(op);
        let disjoint = b.disjoint(op);
        struct M { d: OpId, lin_start: usize, delin_start: usize, len: usize }
        let mut matches: Vec<M> = Vec::new();
        let mut seen = Vec::new();
        let mut i = 0;
        while i < multi.len() {
            let Def::Result(d, r) = b[multi[i]].def else { i += 1; continue };
            if !b[d].is::<affine::AffineDelinearizeIndexOp>() {
                i += 1;
                continue;
            }
            let r = r as usize;
            let delin_basis = b.padded_basis(d);
            let (fd, fl) = (delin_basis[r], lin_basis[i]);
            let bounds_match = fd == fl;
            let both_front = i == 0 && r == 0;
            let known = disjoint && r == 0 && fd == Ofr::None;
            if !bounds_match && !both_front && !known {
                i += 1;
                continue;
            }
            let outs = b[d].results.len();
            let mut j = 1;
            while j + i < multi.len() && j + r < outs {
                if multi[i + j] != b[d].results[r + j] || lin_basis[i + j] != delin_basis[r + j] {
                    break;
                }
                j += 1;
            }
            if j <= 1 || seen.contains(&d) {
                i += 1;
                continue;
            }
            seen.push(d);
            matches.push(M { d, lin_start: i, delin_start: r, len: j });
            i += j;
        }
        if matches.is_empty() {
            return false;
        }
        let mut repls: Vec<Vec<ValueId>> = Vec::new();
        let mut new_index = Vec::new();
        let mut new_basis = Vec::new();
        let mut prev = 0;
        for m in &matches {
            new_index.extend(&multi[prev..m.lin_start]);
            new_basis.extend(&lin_basis[prev..m.lin_start]);
            prev = m.lin_start + m.len;
            rw.set_before(m.d);
            let merge = lin_basis[m.lin_start..m.lin_start + m.len].to_vec();
            let size = rw.product(&merge);
            let b = &*rw.body;
            if m.len == b[m.d].results.len() {
                new_index.push(b[m.d].operands()[0]);
                new_basis.push(size);
                repls.push(Vec::new());
                continue;
            }
            let mut nb = b.padded_basis(m.d);
            nb.splice(m.delin_start..m.delin_start + m.len, [size]);
            let index = b[m.d].operands()[0];
            let fresh = rw.delinearize(index, &nb, true);
            let combined = fresh[m.delin_start];
            let residual = rw.delinearize(combined, &merge, true);
            let mut r = fresh[..m.delin_start].to_vec();
            r.extend(residual);
            r.extend(&fresh[m.delin_start + 1..]);
            repls.push(r);
            new_index.push(combined);
            new_basis.push(size);
        }
        new_index.extend(&multi[prev..]);
        new_basis.extend(&lin_basis[prev..]);
        let ty = rw.body[rw.body[op].results[0]].ty.clone();
        let new = rw.linearize_op(&new_index, &new_basis, disjoint, ty);
        rw.replace_by(op, new);
        for (m, r) in matches.iter().zip(repls) {
            if !r.is_empty() {
                rw.replace_op(m.d, &r);
            }
        }
        true
    }

    #[rewrite(affine::AffineLinearizeIndexOp)]
    fn drop_linearize_leading_zero<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine::AffineLinearizeIndexOp<'a>) -> bool {
        let b = &*rw.body;
        let multi = b.multi_index(op);
        let Some(&lead) = multi.first() else { return false };
        if b.splat_int(lead).map(|i| i.signed() as i64) != Some(0) {
            return false;
        }
        if multi.len() == 1 {
            rw.replace_op(op, &[lead]);
            return true;
        }
        let mut basis = b.mixed_basis(op);
        if b.has_outer_bound(op) {
            basis.remove(0);
        }
        let disjoint = b.disjoint(op);
        let ty = rw.body[rw.body[op].results[0]].ty.clone();
        let new = rw.linearize_op(&multi[1..], &basis, disjoint, ty);
        rw.replace_by(op, new);
        true
    }

    #[rewrite(affine::AffineLinearizeIndexOp)]
    fn drop_linearize_unit_components_if_disjoint_or_zero<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine::AffineLinearizeIndexOp<'a>) -> bool {
        let b = &*rw.body;
        let multi = b.multi_index(op);
        let n = multi.len();
        let disjoint = b.disjoint(op);
        let (mut idx, mut basis) = (Vec::new(), Vec::new());
        let mut rest = &multi[..];
        if !b.has_outer_bound(op) {
            idx.push(multi[0]);
            rest = &multi[1..];
        }
        for (i, e) in rest.iter().zip(b.mixed_basis(op)) {
            if b.ofr_const(e) != Some(1) {
                idx.push(*i);
                basis.push(e);
                continue;
            }
            if !disjoint && b.splat_int(*i).map(|i| i.signed() as i64) != Some(0) {
                idx.push(*i);
                basis.push(e);
            }
        }
        if idx.len() == n {
            return false;
        }
        let ty = rw.body[rw.body[op].results[0]].ty.clone();
        if idx.is_empty() {
            rw.set_before(op);
            let z = rw.zero_of(&ty);
            rw.replace_op(op, &[z]);
            return true;
        }
        let new = rw.linearize_op(&idx, &basis, disjoint, ty);
        rw.replace_by(op, new);
        true
    }

    #[rewrite(affine_ops::If)]
    fn simplify_dead_else<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::If<'a>) -> bool {
        let b = &*rw.body;
        let er = b[op].regions()[1];
        let Some(&blk) = b[er].blocks.first() else { return false };
        if b.len_ops(blk) != 1 || !b[op].results.is_empty() {
            return false;
        }
        rw.erase_block(blk);
        rw.touched(op);
        true
    }

    #[rewrite(affine_ops::If)]
    fn always_true_or_false_if<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::If<'a>) -> bool {
        let b = &*rw.body;
        let Some(set) = b.integer_set(op, "condition") else { return false };
        let empty = set.constraints == [(AffineExpr::Const(1), true)];
        let always = set.constraints == [(AffineExpr::Const(0), true)];
        let has_else = b[b[op].regions()[1]].blocks.first().is_some();
        let block = if empty {
            if b[op].results.is_empty() && !has_else {
                rw.erase_op(op);
                return true;
            }
            b[b[op].regions()[1]].blocks[0]
        } else if always {
            b[b[op].regions()[0]].blocks[0]
        } else {
            return false;
        };
        let term = b.last_op(block).expect("terminator");
        let vals = b[term].operands();
        rw.inline_block_before(block, b[op].parent.expect("placed"), Some(op), &[]);
        rw.replace_op(op, &vals);
        rw.erase_op(term);
        true
    }

    #[rewrite(affine_ops::Min)]
    fn single_result_affine_min<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::Min<'a>) -> bool { single_result_min_max(rw, op) }

    #[rewrite(affine_ops::Min)]
    fn deduplicate_affine_min<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::Min<'a>) -> bool { dedup_min_max(rw, op, MinMax::Min) }

    #[rewrite(affine_ops::Min)]
    fn merge_affine_min<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::Min<'a>) -> bool { merge_min_max(rw, op, MinMax::Min) }

    #[rewrite(affine_ops::Min)]
    fn simplify_affine_min<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, o: affine_ops::Min<'a>) -> bool {
        let Some((map, ops)) = simplify_affine_op(rw.body, op, &o.map, 0) else { return false };
        rw.replace_by(op, affine_ops::Min { map, map_operands: ops, ..o });
        true
    }

    #[rewrite(affine_ops::Min)]
    fn order_affine_min<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::Min<'a>) -> bool { order_min_max(rw, op, MinMax::Min) }

    #[rewrite(affine_ops::Max)]
    fn single_result_affine_max<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::Max<'a>) -> bool { single_result_min_max(rw, op) }

    #[rewrite(affine_ops::Max)]
    fn deduplicate_affine_max<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::Max<'a>) -> bool { dedup_min_max(rw, op, MinMax::Max) }

    #[rewrite(affine_ops::Max)]
    fn merge_affine_max<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::Max<'a>) -> bool { merge_min_max(rw, op, MinMax::Max) }

    #[rewrite(affine_ops::Max)]
    fn simplify_affine_max<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, o: affine_ops::Max<'a>) -> bool {
        let Some((map, ops)) = simplify_affine_op(rw.body, op, &o.map, 0) else { return false };
        rw.replace_by(op, affine_ops::Max { map, map_operands: ops, ..o });
        true
    }

    #[rewrite(affine_ops::Max)]
    fn order_affine_max<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::Max<'a>) -> bool { order_min_max(rw, op, MinMax::Max) }

    #[rewrite(affine_ops::Apply)]
    fn simplify_affine_apply<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, o: affine_ops::Apply<'a>) -> bool {
        let Some((map, ops)) = simplify_affine_op(rw.body, op, &o.map, 0) else { return false };
        rw.replace_by(op, affine_ops::Apply { map, map_operands: ops, ..o });
        true
    }

    #[rewrite(affine_ops::Load)]
    fn simplify_affine_load<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, o: affine_ops::Load<'a>) -> bool {
        let Some((map, ops)) = simplify_affine_op(rw.body, op, &o.map, 1) else { return false };
        rw.replace_by(op, affine_ops::Load { map, indices: ops, ..o });
        true
    }

    #[rewrite(affine_ops::Store)]
    fn simplify_affine_store<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, o: affine_ops::Store<'a>) -> bool {
        let Some((map, ops)) = simplify_affine_op(rw.body, op, &o.map, 2) else { return false };
        rw.replace_by(op, affine_ops::Store { map, indices: ops, ..o });
        true
    }

    #[rewrite(affine::AffineVectorLoadOp)]
    fn simplify_affine_vector_load<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, o: affine::AffineVectorLoadOp<'a>) -> bool {
        let Some((map, ops)) = simplify_affine_op(rw.body, op, &o.map, 1) else { return false };
        rw.replace_by(op, affine::AffineVectorLoadOp { map, indices: ops, ..o });
        true
    }

    #[rewrite(affine::AffineVectorStoreOp)]
    fn simplify_affine_vector_store<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, o: affine::AffineVectorStoreOp<'a>) -> bool {
        let Some((map, ops)) = simplify_affine_op(rw.body, op, &o.map, 2) else { return false };
        rw.replace_by(op, affine::AffineVectorStoreOp { map, indices: ops, ..o });
        true
    }

    #[rewrite(affine::AffinePrefetchOp)]
    fn simplify_affine_prefetch<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, o: affine::AffinePrefetchOp<'a>) -> bool {
        let Some((map, ops)) = simplify_affine_op(rw.body, op, &o.map, 1) else { return false };
        rw.replace_by(op, affine::AffinePrefetchOp { map, indices: ops, ..o });
        true
    }
}

fn single_result_min_max(rw: &mut crate::Rewriter<'_, '_>, op: OpId) -> bool {
    let b = &*rw.body;
    let Some(map) = b.affine_map(op, "map").filter(|m| m.results.len() == 1) else { return false };
    let ops = b[op].operands();
    rw.replace_by(op, affine_ops::Apply { map_operands: ops.to_vec(), map: Attribute::from(&map), operands_ty: Type::Index, result: Type::Index, ..Default::default() });
    true
}

fn dedup_min_max(rw: &mut crate::Rewriter<'_, '_>, op: OpId, kind: MinMax) -> bool {
    let b = &*rw.body;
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
    let ops = b[op].operands();
    replace_min_max(rw, op, kind, &AffineMap { results: exprs, ..map }, &ops)
}

fn order_min_max(rw: &mut crate::Rewriter<'_, '_>, op: OpId, kind: MinMax) -> bool {
    let b = &*rw.body;
    let Some(map) = b.affine_map(op, "map").and_then(|m| sort_min_max_terms(&m)) else { return false };
    let ops = b[op].operands();
    replace_min_max(rw, op, kind, &map, &ops)
}

crate::patterns::canonicalize::op_folds!(implement_folds, crate::patterns::canonicalize::by_op;
    affine_ops::Apply => fold_apply,
    mlirformat::affine::AffineDelinearizeIndexOp => fold_delinearize,
    affine_ops::Min => fold_min_max,
    affine_ops::Max => fold_min_max,
    affine_ops::For => fold_for,
    affine_ops::If => fold_if,
    mlirformat::affine::AffineLinearizeIndexOp => fold_linearize,
    affine_ops::Load => fold_load,
    affine_ops::Parallel => fold_parallel,
);

impl AffineCanon {
    pub fn materialize<'a>(value: &Attribute<'a>, ty: &Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        crate::ArithCanon::materialize(value, ty)
    }

    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(SimplifyAffineApply);
        set.add(SimplifyDeadElse);
        set.add(AlwaysTrueOrFalseIf);
        set.add(SingleResultAffineMin);
        set.add(DeduplicateAffineMin);
        set.add(MergeAffineMin);
        set.add(SimplifyAffineMin);
        set.add(OrderAffineMin);
        set.add(SingleResultAffineMax);
        set.add(DeduplicateAffineMax);
        set.add(MergeAffineMax);
        set.add(SimplifyAffineMax);
        set.add(OrderAffineMax);
        set.add(CancelDelinearizeOfLinearizeDisjointExactTail);
        set.add(DropUnitExtentBasis);
        set.add(SplitDelinearizeSpanningLastLinearizeArg);
        set.add(CancelLinearizeOfDelinearizePortion);
        set.add(DropLinearizeLeadingZero);
        set.add(DropLinearizeUnitComponentsIfDisjointOrZero);
        set.add(SimplifyAffineLoad);
        set.add(SimplifyAffineStore);
        set.add(SimplifyAffineVectorLoad);
        set.add(SimplifyAffineVectorStore);
        set.add(SimplifyAffinePrefetch);
    }
}

impl crate::Rewriter<'_, '_> {
    pub fn composed_folded_apply(&mut self, map: AffineMap, operands: &[mlirformat::interfaces::types::Ofr]) -> mlirformat::interfaces::types::Ofr {
        let mut values = crate::Ids::new();
        let (mut nd, mut ns) = (0, 0);
        let dims: Vec<AffineExpr> = operands[..map.dims as usize]
            .iter()
            .map(|o| match o {
                mlirformat::interfaces::types::Ofr::C(c) => AffineExpr::Const(*c),
                mlirformat::interfaces::types::Ofr::V(v) => {
                    values.push(*v);
                    nd += 1;
                    AffineExpr::Dim(nd - 1)
                }
            })
            .collect();
        let syms: Vec<AffineExpr> = operands[map.dims as usize..]
            .iter()
            .map(|o| match o {
                mlirformat::interfaces::types::Ofr::C(c) => AffineExpr::Const(*c),
                mlirformat::interfaces::types::Ofr::V(v) => {
                    values.push(*v);
                    ns += 1;
                    AffineExpr::Sym(ns - 1)
                }
            })
            .collect();
        let mut map = map.replace(&dims, &syms, nd, ns);
        self.body.compose_map(&mut map, &mut values);
        let op = self.body.emit(affine_ops::Apply { map_operands: values.to_vec(), map: Attribute::from(&map), operands_ty: Type::Index, result: Type::Index, ..Default::default() });
        let ip = self.ip.expect("insertion point");
        match ip.before {
            Some(b) => self.body.insert_before(op, b),
            None => self.body.insert(op, ip.block, None),
        }
        match self.body.fold(op) {
            Fold::Results(r) if !r.is_empty() => {
                self.body.erase(op);
                match &r[0] {
                    Folded::Value(v) => mlirformat::interfaces::types::Ofr::V(*v),
                    Folded::Attr(Attribute::Int { lit, .. }) => mlirformat::interfaces::types::Ofr::C(lit.parse().unwrap_or(0)),
                    Folded::Attr(_) => unreachable!("affine.apply folds to an index"),
                }
            }
            _ => {
                self.notify_inserted(op);
                mlirformat::interfaces::types::Ofr::V(self.body[op].results[0])
            }
        }
    }

    pub fn composed_apply(&mut self, map: AffineMap, operands: &[mlirformat::interfaces::types::Ofr]) -> ValueId {
        let mut values = crate::Ids::new();
        let (mut nd, mut ns) = (0, 0);
        let mut fold = |o: &mlirformat::interfaces::types::Ofr, sym: bool| match o {
            mlirformat::interfaces::types::Ofr::C(c) => AffineExpr::Const(*c),
            mlirformat::interfaces::types::Ofr::V(v) => {
                values.push(*v);
                if sym {
                    ns += 1;
                    AffineExpr::Sym(ns - 1)
                } else {
                    nd += 1;
                    AffineExpr::Dim(nd - 1)
                }
            }
        };
        let dims: Vec<AffineExpr> = operands[..map.dims as usize].iter().map(|o| fold(o, false)).collect();
        let syms: Vec<AffineExpr> = operands[map.dims as usize..].iter().map(|o| fold(o, true)).collect();
        let mut map = map.replace(&dims, &syms, nd, ns);
        self.body.compose_map(&mut map, &mut values);
        self.put(affine_ops::Apply { map_operands: values.to_vec(), map: Attribute::from(&map), operands_ty: Type::Index, result: Type::Index, ..Default::default() })
    }
}
