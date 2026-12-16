//! 向量化一个循环嵌套（MLIR `VectorizationState` 与 `vectorize*` 各函数）。

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AffineExpr, AffineMap, Attribute, Const, Dim, OpId, Str, Ty, Type, ValueId, VectorType};
use mlirformat::dialects::{affine, arith, ub, vector};
use mlirformat::{Def, Mapping, SsaCfg};

use super::{Analysis, Cursor, Kind, Reduction};
use crate::{Behaviors, PassCx, Rewriter};

pub(super) struct Vectorizer<'v, 's, 'a> {
    rw: Rewriter<'s, 'a>,
    pub(super) cx: PassCx<'v>,
    pub(super) sizes: &'v [i64],
    loop_dim: &'v BTreeMap<OpId, usize>,
    pub(super) reductions: &'v BTreeMap<OpId, Vec<Reduction>>,
    /// 新建的向量循环 → 向量维
    vec_loop_dim: BTreeMap<OpId, usize>,
    op_vec: BTreeMap<OpId, OpId>,
    val_vec: BTreeMap<ValueId, ValueId>,
    val_scalar: BTreeMap<ValueId, ValueId>,
    loop_results: Vec<(ValueId, ValueId)>,
    masks: BTreeMap<OpId, ValueId>,
    /// 建在新嵌套之外、用到新循环结果的 op（失败时一并删掉）
    outside: Vec<OpId>,
    at: Cursor,
}

impl<'v, 's, 'a> Vectorizer<'v, 's, 'a> {
    pub(super) fn new(cx: PassCx<'v>, ssa: &'s mut SsaCfg<'a>, behaviors: &'v Behaviors, sizes: &'v [i64], loop_dim: &'v BTreeMap<OpId, usize>, reductions: &'v BTreeMap<OpId, Vec<Reduction>>) -> Self
    where
        'v: 's,
    {
        let top = ssa.top();
        Self {
            rw: Rewriter::new(ssa, cx.ctx(), cx.dialects(), behaviors),
            cx,
            sizes,
            loop_dim,
            reductions,
            vec_loop_dim: BTreeMap::new(),
            op_vec: BTreeMap::new(),
            val_vec: BTreeMap::new(),
            val_scalar: BTreeMap::new(),
            loop_results: Vec::new(),
            masks: BTreeMap::new(),
            outside: Vec::new(),
            at: Cursor::End(top),
        }
    }

    pub(super) fn ssa(&self) -> &SsaCfg<'a> {
        self.rw.ssa()
    }

    pub(super) fn an(&self) -> Analysis<'v, '_, 'a> {
        Analysis { cx: self.cx, ssa: self.rw.ssa() }
    }

    fn vec_type(&self, elem: &Type<'_>) -> Type<'static> {
        Type::vector(self.sizes, &[], elem.owned())
    }

    fn scalar(&self, v: ValueId) -> ValueId {
        self.val_scalar.get(&v).copied().unwrap_or(v)
    }

    /// 在插入点建 op，返回它
    fn put<T: mlircontext::Op<'a>>(&mut self, t: &T) -> OpId {
        self.rw.create_at(t, self.at.at())
    }

    fn put_value<T: mlircontext::Op<'a>>(&mut self, t: &T) -> ValueId {
        let o = self.put(t);
        self.rw.ssa().op(o).result(0)
    }

    fn register_op(&mut self, old: OpId, new: OpId) {
        self.op_vec.insert(old, new);
        let (a, b) = (self.ssa().op(old).results().to_vec(), self.ssa().op(new).results().to_vec());
        for (x, y) in a.into_iter().zip(b) {
            self.val_vec.insert(x, y);
        }
    }

    /// 向量化以 `root` 为根的嵌套；成功时删掉原嵌套（MLIR `vectorizeLoopNest`）
    pub(super) fn nest(&mut self, root: OpId) -> bool {
        if !self.an().vectorizable(root, None) {
            return false;
        }
        self.at = Cursor::after(self.ssa(), root);
        let ops: Vec<OpId> = self.ssa().op(root).preorder().collect();
        let ok = ops.into_iter().all(|o| self.one(o));
        if !ok {
            for o in self.outside.clone().into_iter().rev() {
                self.rw.erase(o);
            }
            if let Some(&n) = self.op_vec.get(&root) {
                self.rw.erase(n);
            }
            return false;
        }
        for (old, new) in core::mem::take(&mut self.loop_results) {
            self.rw.replace_all_uses(old, new);
        }
        self.rw.erase(root);
        true
    }

    fn one(&mut self, o: OpId) -> bool {
        let name = String::from(self.ssa().op(o).name());
        match name.as_str() {
            "affine.load" => self.load(o),
            "affine.store" => self.store(o),
            "affine.for" => self.for_(o),
            "affine.yield" => self.yield_(o),
            "arith.constant" => self.constant(o).is_some(),
            "affine.apply" => self.apply(o),
            _ if !self.ssa().op(o).regions().is_empty() => false,
            _ => self.widen(o).is_some(),
        }
    }

    /// 标量常量 → splat 向量常量，建在最内层的向量循环开头（MLIR `vectorizeConstant`）
    fn constant(&mut self, o: OpId) -> Option<ValueId> {
        let c = self.ssa().op(o).get::<arith::Constant>()?;
        if !Analysis::valid_elem(self.rw.ssa().interners().legacy_type(c.result)) {
            return None;
        }
        let vty = self.vec_type(self.rw.ssa().interners().legacy_type(c.result));
        let k = Const::try_from(&c.value).ok()?;
        let splat = Const { ty: vty.clone(), values: k.values.clone(), elements: true };
        let ssa = self.ssa();
        let mut b = self.at.block(ssa)?;
        let l = loop {
            let p = ssa.block(b).parent_op()?;
            if self.vec_loop_dim.contains_key(&p) {
                break p;
            }
            b = ssa.op(p).parent_block()?;
        };
        let body = ssa.region(ssa.op(l).region(0)).blocks()[0];
        let saved = self.at;
        self.at = Cursor::start(ssa, body);
        let n = self.put(&arith::Constant { value: Attribute::from(splat), result: self.rw.ssa().interners().legacy_ty(&vty), ..Default::default() });
        self.register_op(o, n);
        if c.result == Ty::INDEX {
            let s = self.put_value(&arith::Constant { value: c.value.clone(), result: Ty::INDEX, ..Default::default() });
            self.val_scalar.insert(self.ssa().op(o).result(0), s);
        }
        self.at = saved;
        Some(self.ssa().op(n).result(0))
    }

    /// `affine.apply` 不向量化，只换成标量替身（MLIR `vectorizeAffineApplyOp`）
    pub(super) fn apply(&mut self, o: OpId) -> bool {
        let Some(a) = self.ssa().op(o).get::<affine::ApplyOp>() else { return false };
        if a.map_operands.iter().any(|v| self.val_vec.contains_key(v)) {
            return false;
        }
        let map_operands = a.map_operands.iter().map(|&v| self.scalar(v)).collect();
        let n = self.put_value(&affine::ApplyOp { map: a.map.clone(), map_operands, result: Ty::INDEX, ..Default::default() });
        self.val_scalar.insert(self.ssa().op(o).result(0), n);
        true
    }

    /// 操作数的向量替身：已有的、常量 splat、或循环外标量的广播（MLIR `vectorizeOperand`）
    fn operand(&mut self, v: ValueId) -> Option<ValueId> {
        if let Some(&x) = self.val_vec.get(&v) {
            return Some(x);
        }
        let ssa = self.ssa();
        if VectorType::try_from(ssa.value(v).ty()).is_ok() {
            return None;
        }
        if let Some(d) = ssa.value(v).defining_op()
            && ssa.op(d).is::<arith::Constant>()
        {
            return self.constant(d);
        }
        if !self.uniform(v) {
            return None;
        }
        let s = self.scalar(v);
        let ssa = self.ssa();
        let at = match ssa.value(s).def() {
            Def::Result(d, _) => Cursor::after(ssa, d),
            Def::Arg(b, _) => Cursor::start(ssa, b),
            Def::Forward => return None,
        };
        let vty = self.vec_type(ssa.value(v).ty());
        let saved = self.at;
        self.at = at;
        let x = self.put_value(&vector::BroadcastOp { source: s, vector: self.rw.ssa().interners().legacy_ty(&vty), ..Default::default() });
        self.at = saved;
        self.val_vec.insert(v, x);
        Some(x)
    }

    /// 对所有向量化的循环都不变的标量（MLIR `isUniformDefinition`）
    fn uniform(&self, v: ValueId) -> bool {
        let an = self.an();
        if let Some(l) = an.iv_owner(v)
            && !self.loop_dim.contains_key(&l)
        {
            return true;
        }
        if self.loop_dim.keys().any(|&l| self.ssa().op(l).exists() && an.defined_inside(v, l)) {
            return false;
        }
        let t = self.ssa().value(v).ty();
        matches!(t, Type::Integer { .. } | Type::Index | Type::Float(_))
    }

    /// 加宽：同名 op，操作数换成向量、结果类型换成向量（MLIR `widenOp`）
    fn widen(&mut self, o: OpId) -> Option<OpId> {
        let ops = self.ssa().op(o).operands().to_vec();
        let mut map = Mapping::new();
        for v in ops {
            let x = self.operand(v)?;
            map.map_value(v, x);
        }
        let n = self.rw.clone(o, &mut map, self.at.at());
        let results = self.ssa().op(n).results().to_vec();
        for r in results {
            let ty = self.vec_type(self.ssa().value(r).ty());
            let h_ty = self.rw.ssa().interners().legacy_ty(&ty);
            self.rw.set_result_type(n, r, h_ty);
        }
        self.register_op(o, n);
        Some(n)
    }

    /// 读写的下标：map 非恒等时每个结果一个 `affine.apply`（MLIR `computeMemoryOpIndices`）
    pub(super) fn indices(&mut self, map: &Attribute<'static>, operands: &[ValueId], rank: usize, is_load: bool) -> Option<Vec<ValueId>> {
        let m = AffineMap::try_from(map).ok()?;
        let ops: Vec<ValueId> = operands.iter().map(|&v| self.scalar(v)).collect();
        if m == AffineMap::identity(rank as u32) {
            return Some(ops);
        }
        if is_load && ops.iter().any(|&v| self.ssa().value(v).defining_op().is_some_and(|d| self.ssa().op(d).is::<affine::ApplyOp>())) {
            return None;
        }
        let mut out = Vec::with_capacity(m.results.len());
        for r in &m.results {
            let single = AffineMap { dims: m.dims, syms: m.syms, results: vec![r.clone()] };
            out.push(self.put_value(&affine::ApplyOp { map: Attribute::from(&single), map_operands: ops.clone(), result: Ty::INDEX, ..Default::default() }));
        }
        Some(out)
    }

    /// 某个向量循环的归纳变量驱动了不止一个下标（MLIR `isIVMappedToMultipleIndices`）
    fn iv_drives_many(&self, indices: &[ValueId]) -> bool {
        let an = self.an();
        self.vec_loop_dim.keys().any(|&l| {
            let iv = an.iv(l);
            indices.iter().filter(|&&i| !an.invariant(iv, i)).count() > 1
        })
    }

    /// 置换映射：包住插入点的各向量循环 → 它驱动的下标（MLIR `makePermutationMap`）
    fn permutation(&self, indices: &[ValueId]) -> Option<AffineMap> {
        let ssa = self.ssa();
        let an = self.an();
        let b = self.at.block(ssa)?;
        let enclosing: Vec<(OpId, usize)> = ssa.block(b).parent_op().into_iter().flat_map(|p| core::iter::once(p).chain(ssa.op(p).ancestors())).filter_map(|o| self.vec_loop_dim.get(&o).map(|&d| (o, d))).collect();
        if enclosing.is_empty() {
            return None;
        }
        let mut perm = vec![AffineExpr::Const(0); enclosing.len()];
        for &(l, d) in &enclosing {
            let iv = an.iv(l);
            for (i, &x) in indices.iter().enumerate() {
                if !an.invariant(iv, x) {
                    *perm.get_mut(d)? = AffineExpr::Dim(i as u32);
                }
            }
        }
        Some(AffineMap { dims: indices.len() as u32, syms: 0, results: perm })
    }

    /// `in_bounds`：恒为广播、或 memref 该维静态且是向量长度的倍数（MLIR `computeInBoundsFromPermutationMap`）
    fn in_bounds(&self, perm: &AffineMap, memref: &Type<'_>) -> Attribute<'static> {
        let shape = memref.shape().unwrap_or(&[]);
        let v = perm
            .results
            .iter()
            .zip(self.sizes)
            .map(|(e, &n)| {
                Attribute::Bool(match e {
                    AffineExpr::Dim(d) => matches!(shape.get(*d as usize), Some(Dim::Static(k)) if k % n == 0),
                    AffineExpr::Const(_) => true,
                    _ => false,
                })
            })
            .collect();
        Attribute::Array(v)
    }

    pub(super) fn load(&mut self, o: OpId) -> bool {
        let Some(l) = self.ssa().op(o).get::<affine::LoadOp>() else { return false };
        let mty = self.ssa().value(l.memref).ty().owned();
        let rank = mty.shape().map_or(0, |s| s.len());
        let Some(indices) = self.indices(&l.map, &l.indices, rank, true) else { return false };
        if self.iv_drives_many(&indices) {
            return false;
        }
        let Some(perm) = self.permutation(&indices) else { return false };
        let elem = mty.element_type().owned();
        let vty = self.vec_type(&elem);
        let in_bounds = self.in_bounds(&perm, &mty);
        let padding = self.put_value(&ub::PoisonOp { result: self.rw.ssa().interners().legacy_ty(&elem), ..Default::default() });
        let n = self.put(&vector::TransferReadOp { base: l.memref, indices, padding, permutation_map: Attribute::from(&perm), in_bounds, vector: self.rw.ssa().interners().legacy_ty(&vty), ..Default::default() });
        self.register_op(o, n);
        true
    }

    pub(super) fn store(&mut self, o: OpId) -> bool {
        let Some(s) = self.ssa().op(o).get::<affine::StoreOp>() else { return false };
        let Some(value) = self.operand(s.value) else { return false };
        let mty = self.ssa().value(s.memref).ty().owned();
        let rank = mty.shape().map_or(0, |s| s.len());
        let Some(indices) = self.indices(&s.map, &s.indices, rank, false) else { return false };
        if self.iv_drives_many(&indices) {
            return false;
        }
        let Some(perm) = self.permutation(&indices) else { return false };
        if perm.results.iter().any(|e| matches!(e, AffineExpr::Const(_))) {
            return false;
        }
        let in_bounds = self.in_bounds(&perm, &mty);
        let n = self.put(&vector::TransferWriteOp { value_to_store: value, base: s.memref, indices, permutation_map: Attribute::from(&perm), in_bounds, ..Default::default() });
        self.op_vec.insert(o, n);
        true
    }

    /// 归约种类 `k` 在类型 `ty` 上的单位元常量
    fn identity_const(k: Kind, ty: &Type<'_>, splat: Option<&Type<'static>>) -> Option<Attribute<'static>> {
        let s = k.identity(ty)?;
        let c = match splat {
            Some(v) => Const { ty: v.clone(), values: vec![s], elements: true },
            None => Const { ty: ty.owned(), values: vec![s], elements: false },
        };
        Some(Attribute::from(c))
    }

    /// `v` 是种类 `k` 的单位元常量（MLIR `isNeutralElementConst`）
    fn is_neutral(&self, k: Kind, v: ValueId) -> bool {
        let ssa = self.ssa();
        let Some(c) = ssa.value(v).defining_op().and_then(|d| ssa.op(d).get::<arith::Constant>()) else { return false };
        let Some(id) = Self::identity_const(k, self.rw.ssa().interners().legacy_type(c.result), None) else { return false };
        match (Const::try_from(&c.value), Const::try_from(&id)) {
            (Ok(a), Ok(b)) => a.values == b.values,
            _ => false,
        }
    }

    /// `lhs ⊕ rhs`（MLIR `arith::getReductionOp`）
    fn combine(&mut self, k: Kind, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ssa().value(lhs).ty().owned();
        match k {
            Kind::AddF => self.put_value(&arith::AddF { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }),
            Kind::MulF => self.put_value(&arith::MulF { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }),
            Kind::AddI => self.put_value(&arith::AddI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }),
            Kind::MulI => self.put_value(&arith::MulI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }),
            Kind::AndI => self.put_value(&arith::AndI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }),
            Kind::OrI => self.put_value(&arith::OrI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }),
            Kind::XOrI => self.put_value(&arith::XOrI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }),
            Kind::MinimumF => self.put_value(&arith::MinimumF { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }),
            Kind::MaximumF => self.put_value(&arith::MaximumF { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }),
            Kind::MinNumF => self.put_value(&arith::MinNumF { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }),
            Kind::MaxNumF => self.put_value(&arith::MaxNumF { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }),
            Kind::MinSI => self.put_value(&arith::MinSI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }),
            Kind::MaxSI => self.put_value(&arith::MaxSI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }),
            Kind::MinUI => self.put_value(&arith::MinUI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }),
            Kind::MaxUI => self.put_value(&arith::MaxUI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }),
        }
    }

    /// MLIR `vectorizeAffineForOp`
    fn for_(&mut self, o: OpId) -> bool {
        let Some(f) = self.ssa().op(o).get::<affine::ForOp>() else { return false };
        let dim = self.loop_dim.get(&o).copied();
        let step = f.step_value();
        if dim.is_some() && !f.inits.is_empty() && step != 1 {
            return false;
        }
        let new_step = dim.map_or(step, |d| step * self.sizes[d]);
        let reds: Vec<Reduction> = match dim {
            Some(_) if !f.inits.is_empty() => match self.reductions.get(&o) {
                Some(r) if r.len() == f.inits.len() => r.clone(),
                _ => return false,
            },
            _ => Vec::new(),
        };
        let mut inits = Vec::with_capacity(f.inits.len());
        if dim.is_none() {
            for &v in &f.inits {
                let Some(x) = self.operand(v) else { return false };
                inits.push(x);
            }
        } else {
            for (r, &v) in reds.iter().zip(&f.inits) {
                let ty = self.ssa().value(v).ty().owned();
                if !Analysis::valid_elem(&ty) {
                    return false;
                }
                let vty = self.vec_type(&ty);
                let Some(value) = Self::identity_const(r.kind, &ty, Some(&vty)) else { return false };
                inits.push(self.put_value(&arith::Constant { value, result: self.rw.ssa().interners().legacy_ty(&vty), ..Default::default() }));
            }
        }
        let types: Vec<Type<'static>> = inits.iter().map(|&v| self.ssa().value(v).ty().owned()).collect();
        let lower_bound_operands = f.lower_bound_operands.iter().map(|&v| self.scalar(v)).collect();
        let upper_bound_operands = f.upper_bound_operands.iter().map(|&v| self.scalar(v)).collect();
        let n = self.put(&affine::ForOp {
            lower_bound_operands,
            upper_bound_operands,
            inits: inits.clone(),
            lower_bound_map: f.lower_bound_map.clone(),
            upper_bound_map: f.upper_bound_map.clone(),
            step: Attribute::of_int(new_step as i128, Type::Index),
            results: types.iter().map(|t| self.ssa().interners().legacy_ty(t)).collect(),
            ..Default::default()
        });
        let r = self.ssa().op(n).region(0);
        let body = self.rw.add_block(r);
        let iv = self.rw.add_arg(body, mlircontext::Ty::INDEX);
        let args: Vec<ValueId> = types.iter().map(|t| { let h_ty = self.rw.ssa().interners().legacy_ty(&t); self.rw.add_arg(body, h_ty) }).collect();
        self.register_op(o, n);
        let old_body = self.an().body(o);
        let old_args = self.ssa().block(old_body).args().to_vec();
        self.val_scalar.insert(old_args[0], iv);
        for (a, b) in old_args[1..].iter().zip(&args) {
            self.val_vec.insert(*a, *b);
        }
        if let Some(d) = dim {
            self.at = Cursor::after(self.ssa(), n);
            for (i, r) in reds.iter().enumerate() {
                let vres = self.ssa().op(n).result(i);
                let scalar_ty = self.ssa().value(f.inits[i]).ty().owned();
                let red = self.put(&vector::ReductionOp { vector: vres, kind: Attribute::dialect_with("vector.kind", r.kind.vector_kind()), dest: self.rw.ssa().interners().legacy_ty(&scalar_ty), ..Default::default() });
                self.outside.push(red);
                let mut fin = self.ssa().op(red).result(0);
                if !self.is_neutral(r.kind, f.inits[i]) {
                    fin = self.combine(r.kind, fin, f.inits[i]);
                    let c = self.ssa().value(fin).defining_op().expect("刚建的 op");
                    self.outside.push(c);
                }
                let old = self.ssa().op(o).result(i);
                self.loop_results.push((old, fin));
            }
            self.vec_loop_dim.insert(n, d);
        }
        self.at = Cursor::End(body);
        if dim.is_some() && !f.inits.is_empty() {
            self.mask(n, &f);
        }
        true
    }

    /// 迭代次数不能整除向量长度时的遮罩（MLIR `createMask`）
    fn mask(&mut self, n: OpId, f: &affine::ForOp) {
        let (Ok(lb), Ok(ub)) = (AffineMap::try_from(&f.lower_bound_map), AffineMap::try_from(&f.upper_bound_map)) else { return };
        if let (Some(l), Some(u)) = (lb.single_constant(), ub.single_constant())
            && f.lower_bound_operands.is_empty()
            && f.upper_bound_operands.is_empty()
            && (u - l) % (f.step_value() * self.sizes[0]) == 0
        {
            return;
        }
        let ub_ops: Vec<ValueId> = f.upper_bound_operands.iter().map(|&v| self.scalar(v)).collect();
        let iv = self.an().iv(n);
        // 同 makeComposedAffineApply：上界只有一个结果时并进 `d0 - d1`，否则先取 affine.min
        let (map, operands) = if ub.results.len() == 1 {
            let nd = ub.dims;
            let e = ub.results[0].clone().sub(AffineExpr::Dim(nd));
            let mut ops = ub_ops.clone();
            ops.insert(nd as usize, iv);
            (AffineMap { dims: nd + 1, syms: ub.syms, results: vec![e.simplify(nd + 1, ub.syms)] }, ops)
        } else {
            let top = ub_ops.iter().all(|&v| self.top_level(v));
            let m = self.put_value(&affine::MinOp { map: f.upper_bound_map.clone(), operands: ub_ops, result: Ty::INDEX, ..Default::default() });
            // 同上游 canonicalize：`affine.min` 的操作数都是合法符号时它的结果也是，提为符号
            if top {
                (AffineMap { dims: 1, syms: 1, results: vec![AffineExpr::Sym(0).sub(AffineExpr::Dim(0)).simplify(1, 1)] }, vec![iv, m])
            } else {
                (AffineMap { dims: 2, syms: 0, results: vec![AffineExpr::Dim(0).sub(AffineExpr::Dim(1))] }, vec![m, iv])
            }
        };
        let left = self.put_value(&affine::ApplyOp { map: Attribute::from(&map), map_operands: operands, result: Ty::INDEX, ..Default::default() });
        let mty = Type::vector(self.sizes, &[], Type::I1);
        let mask = self.put_value(&vector::CreateMaskOp { mask_dim_sizes: vec![left], result: self.rw.ssa().interners().legacy_ty(&mty), ..Default::default() });
        self.masks.insert(n, mask);
    }

    /// `v` 定义在任何 affine 循环之外（可作 affine 符号）
    fn top_level(&self, v: ValueId) -> bool {
        let ssa = self.ssa();
        let start = match ssa.value(v).def() {
            Def::Result(o, _) => ssa.op(o).parent_op(),
            Def::Arg(b, _) => ssa.block(b).parent_op(),
            Def::Forward => return false,
        };
        let Some(start) = start else { return true };
        core::iter::once(start).chain(ssa.op(start).ancestors()).take_while(|&o| !ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).all(|o| !matches!(ssa.op(o).name(), "affine.for" | "affine.parallel"))
    }

    /// MLIR `vectorizeAffineYieldOp`
    fn yield_(&mut self, o: OpId) -> bool {
        let Some(y) = self.widen(o) else { return false };
        let ssa = self.ssa();
        let Some(parent) = ssa.op(y).parent_op() else { return false };
        if let Some(&mask) = self.masks.get(&parent) {
            let n = ssa.op(y).operands().len();
            for i in 0..n {
                let Some((reduced, comb, _)) = self.an().reduction(parent, i) else { return false };
                let neutral = self.ssa().op(parent).operand(self.ssa().op(parent).operands().len() - n + i);
                let saved = self.at;
                self.at = Cursor::Before(comb);
                let ty = self.ssa().value(reduced).ty().owned();
                let sel = self.put_value(&arith::Select { condition: mask, true_value: reduced, false_value: neutral, result: self.rw.ssa().interners().legacy_ty(&ty), ..Default::default() });
                self.at = saved;
                let k = self.ssa().op(comb).operands().iter().position(|&v| v == reduced).expect("合并 op 用到归约值");
                self.rw.set_operand(comb, k, sel);
            }
        }
        self.at = Cursor::after(self.ssa(), parent);
        true
    }
}
