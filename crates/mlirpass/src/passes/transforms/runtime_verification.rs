//! `GenerateRuntimeVerification`：在可在运行时检查的 op 前插入检查（`cf.assert`）（MLIR 的
//! `-generate-runtime-verification`，`GenerateRuntimeVerification.cpp` 与各方言的 `RuntimeOpVerification.cpp`）。
//!
//! - memref：`assume_alignment`（指针按对齐）、`cast`（秩、各静态维、偏移、步长相符）、`copy`（两边各维相等）、
//!   `dim`（下标在秩内）、`load` / `store` / `atomic_rmw`（下标不越界）、`subview`（偏移、末位置不越界）、
//!   `expand_shape`（每组输出维之积等于输入维）；
//! - linalg 结构化 op：迭代域非空时，按各操作数的 indexing map 推出的下标范围不为负、与实际维相符。
//!
//! 同上游用 `createOrFold` 的地方建出就试着折叠（常量按方言物化）。tensor 方言的检查尚未移植。
//! 出错信息：`ERROR: Runtime op verification failed\n<op>\n^ <原因>\nLocation: <位置>`；`verbose-level=0` 时不写 op。

use crate::consts::CtxBuild;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use mlirformat::{AffineExpr, AffineMap, ApInt, Const, Shaped};
use mlirformat::dialects::arith::{self, CmpIPredicate};
use mlirformat::dialects::index::{self as idx, IndexCmpPredicate};
use mlirformat::dialects::{cf, linalg, memref, scf};
use mlircontext::{At, StaticSingleAssignment};
use mlirformat::Dialects;

use super::linalg_generalize::GeneralizeTable;
use crate::behaviors::Folded;
use crate::passes::{ComposedApply, Ofr};
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// 插入运行时检查
pub struct GenerateRuntimeVerification {
    behaviors: Behaviors,
    table: GeneralizeTable,
    verbose: u32,
}

impl GenerateRuntimeVerification {
    pub fn new(verbose: u32) -> Self {
        Self { behaviors: Behaviors::upstream(), table: GeneralizeTable::upstream(), verbose }
    }
}

impl Default for GenerateRuntimeVerification {
    fn default() -> Self {
        Self::new(1)
    }
}

impl Pass for GenerateRuntimeVerification {
    fn name(&self) -> &str {
        "generate-runtime-verification"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        if self.verbose > 1 {
            return Err(PassError::new(self.name(), "generate-runtime-verification pass: set verboseLevel to 0 or 1"));
        }
        let ops: Vec<OpId> = ssa.op(op).preorder().filter(|&o| o != op).collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for o in ops {
            let mut g = Gen { rw: &mut rw, behaviors: &self.behaviors, dialects: cx.dialects(), exec, verbose: self.verbose, op: o, at: At::Before(o) };
            g.verify(&self.table);
        }
        Ok(())
    }
}

/// 给一个 op 插检查
struct Gen<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    behaviors: &'r Behaviors,
    op: OpId,
    at: At,
    dialects: &'r Dialects,
    exec: &'r MultiThreadExecutor,
    verbose: u32,
}

impl Gen<'_, '_, '_> {
    /// 出错信息（字符串属性存的是源码写法，换行、引号写成转义）
    fn msg(&self, m: &str) -> String {
        let loc = self.rw.ssa().op(self.op).data().loc().map_or_else(|| String::from("loc(unknown)"), |l| alloc::format!("loc({l})"));
        // 1 级时写出 op 本身（region 只写 `{...}`）
        let op = if self.verbose > 0 { alloc::format!("{}\n", self.dialects.op_text(self.rw.ctx(), self.rw.ssa(), self.op, self.exec)) } else { String::new() };
        let text = alloc::format!("ERROR: Runtime op verification failed\n{op}^ {m}\nLocation: {loc}");
        text.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
    }

    fn index(&mut self, k: i64) -> ValueId {
        let ctx = self.rw.ctx();
        let value = Const::int(ApInt::new(64, i128::from(k)), Ty::INDEX).into_attr(ctx);
        let c = self.rw.create_at(&arith::Constant { value, result: Ty::INDEX, ..Default::default() }, self.at);
        self.rw.ssa().op(c).results()[0]
    }

    fn ofr(&mut self, x: Ofr) -> ValueId {
        match x {
            Ofr::V(v) => v,
            Ofr::C(k) => self.index(k),
        }
    }

    /// 新建的 op 能折叠就换成折叠结果（上游 `createOrFold`）
    fn fold(&mut self, o: OpId) -> ValueId {
        let v = self.rw.ssa().op(o).results()[0];
        let fold = self.behaviors.fold();
        let consts: Vec<Option<Attr>> = self.rw.ssa().op(o).operands().iter().map(|&x| fold.constant_attr(self.rw.ctx(), self.rw.ssa(), x)).collect();
        let refs: Vec<Option<Attr>> = consts.iter().map(Option::as_ref).collect();
        let Some(folded) = fold.fold_with(self.rw.ctx(), self.rw.ssa(), o, &refs) else { return v };
        let ty = self.rw.ssa().op(o).data().result_types()[0];
        let dialect = String::from(self.rw.ssa().op(o).name().split('.').next().unwrap_or(""));
        let new = match folded.first() {
            Some(Folded::Value(x)) => *x,
            Some(Folded::Attr(a)) => {
                let Some((name, st)) = fold.materialize(self.rw.ssa(), &dialect, *a, ty) else { return v };
                let c = self.rw.create_state(name, st, At::Before(o));
                self.rw.ssa().op(c).results()[0]
            }
            None => return v,
        };
        self.rw.replace(o, &[new]);
        new
    }

    fn cmpi(&mut self, predicate: CmpIPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        let o = self.rw.create_at(&arith::CmpI { predicate, lhs, rhs, result: Ty::I1, ..Default::default() }, self.at);
        self.rw.ssa().op(o).results()[0]
    }

    fn andi(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let o = self.rw.create_at(&arith::AndI { lhs, rhs, result: Ty::I1, ..Default::default() }, self.at);
        self.rw.ssa().op(o).results()[0]
    }

    fn assert(&mut self, arg: ValueId, m: &str) {
        let msg = self.msg(m);
        self.rw.create_at(&cf::Assert { arg, msg, ..Default::default() }, self.at);
    }

    /// `lb <= v < ub`（上游 `generateInBoundsCheck`，三处都是 createOrFold）
    fn in_bounds(&mut self, v: ValueId, lb: ValueId, ub: ValueId) -> ValueId {
        let a = self.cmpi(CmpIPredicate::sge, v, lb);
        let a = self.fold_value(a);
        let b = self.cmpi(CmpIPredicate::slt, v, ub);
        let b = self.fold_value(b);
        let c = self.andi(a, b);
        self.fold_value(c)
    }

    fn fold_value(&mut self, v: ValueId) -> ValueId {
        match self.rw.ssa().value(v).defining_op() {
            Some(o) => self.fold(o),
            None => v,
        }
    }

    fn dim(&mut self, memref: ValueId, d: i64) -> ValueId {
        let c = self.index(d);
        let o = self.rw.create_at(&memref::DimOp { source: memref, index: c, result: Ty::INDEX, ..Default::default() }, self.at);
        self.rw.ssa().op(o).results()[0]
    }

    fn verify(&mut self, table: &GeneralizeTable) {
        let ssa = self.rw.ssa();
        let o = ssa.op(self.op);
        if let Some(x) = o.get::<memref::ExpandShapeOp>() {
            self.expand_shape(&x);
        } else if let Some(x) = o.get::<memref::SubViewOp>() {
            self.subview(&x);
        } else if let Some(x) = o.get::<memref::LoadOp>() {
            self.load_store(x.memref, &x.indices);
        } else if let Some(x) = o.get::<memref::StoreOp>() {
            self.load_store(x.memref, &x.indices);
        } else if let Some(x) = o.get::<memref::AtomicRMWOp>() {
            self.load_store(x.memref, &x.indices);
        } else if let Some(x) = o.get::<memref::DimOp>() {
            self.dim_op(&x);
        } else if let Some(x) = o.get::<memref::CopyOp>() {
            self.copy(&x);
        } else if let Some(x) = o.get::<memref::AssumeAlignmentOp>() {
            self.assume_alignment(&x);
        } else if let Some(x) = o.get::<memref::CastOp>() {
            self.cast(&x);
        } else if let Some((inputs, outputs, maps)) = structured(table, ssa, self.op) {
            self.structured(&inputs, &outputs, &maps);
        }
    }

    // ------------------------------------------------------------ memref

    fn expand_shape(&mut self, x: &memref::ExpandShapeOp) {
        let ctx = self.rw.ctx();
        let out = Ofr::mixed_attr(ctx, x.static_output_shape, &x.output_shape);
        let groups: Vec<Vec<usize>> = match ctx.attr_data(x.reassociation) {
            AttrData::Array(gs) => gs.iter().map(|g| match ctx.attr_data(*g) {
                AttrData::Array(ds) => ds.iter().filter_map(|d| ctx.attr_data(*d).as_i64().map(|k| k as usize)).collect(),
                _ => Vec::new(),
            }).collect(),
            _ => return,
        };
        for (i, g) in groups.iter().enumerate() {
            let src = self.dim(x.src, i as i64);
            let Some(&first) = g.first() else { continue };
            let mut prod = self.ofr(out[first]);
            for &d in &g[1..] {
                let v = self.ofr(out[d]);
                let o = self.rw.create_at(&arith::MulI { lhs: prod, rhs: v, result: Ty::INDEX, ..Default::default() }, self.at);
                prod = self.rw.ssa().op(o).results()[0];
            }
            let eq = self.cmpi(CmpIPredicate::eq, prod, src);
            self.assert(eq, "product of output dims in reassoc group does not equal input dim");
        }
    }

    fn subview(&mut self, x: &memref::SubViewOp) {
        let ctx = self.rw.ctx();
        let rank = Shaped::dims_of(self.rw.ssa().value(x.source).ty(), ctx).map_or(0, |d| d.len());
        let zero = self.index(0);
        let one = self.index(1);
        let src_ty = self.rw.ssa().value(x.source).ty();
        let space = Shaped::of(src_ty, ctx).and_then(|s| s.memory_space(ctx));
        let base = crate::BufferAnalysis::memref_of(ctx, ctx.tensor(&[], ctx.elem(src_ty)), crate::LayoutMap::Identity, space);
        let md = memref::ExtractStridedMetadataOp { source: x.source, base_buffer: base, offset: Ty::INDEX, sizes: vec![Ty::INDEX; rank], strides: vec![Ty::INDEX; rank], ..Default::default() };
        let md = self.rw.create_at(&md, self.at);
        let offsets = Ofr::mixed_attr(ctx, x.static_offsets, &x.offsets);
        let sizes = Ofr::mixed_attr(ctx, x.static_sizes, &x.sizes);
        let strides = Ofr::mixed_attr(ctx, x.static_strides, &x.strides);
        for i in 0..rank {
            let offset = self.ofr(offsets[i]);
            let size = self.ofr(sizes[i]);
            let stride = self.ofr(strides[i]);
            let dim_size = self.rw.ssa().op(md).results()[2 + i];
            // 偏移：大小为 0 时可以等于维长，否则要在 [0, 维长) 里
            let size_zero = self.cmpi(CmpIPredicate::eq, size, zero);
            let check = self.if_i1(size_zero, |g| {
                let a = g.cmpi(CmpIPredicate::sge, offset, zero);
                let b = g.cmpi(CmpIPredicate::sle, offset, dim_size);
                g.andi(a, b)
            }, |g| g.in_bounds(offset, zero, dim_size));
            self.assert(check, &alloc::format!("offset {i} is out-of-bounds"));
            // 末位置：offset + (size - 1) * stride 在 [0, 维长) 里
            let nonzero = self.cmpi(CmpIPredicate::sgt, size, zero);
            let check = self.if_i1(nonzero, |g| {
                let s1 = g.rw.create_at(&arith::SubI { lhs: size, rhs: one, result: Ty::INDEX, ..Default::default() }, g.at);
                let s1 = g.rw.ssa().op(s1).results()[0];
                let m = g.rw.create_at(&arith::MulI { lhs: s1, rhs: stride, result: Ty::INDEX, ..Default::default() }, g.at);
                let m = g.rw.ssa().op(m).results()[0];
                let last = g.rw.create_at(&arith::AddI { lhs: offset, rhs: m, result: Ty::INDEX, ..Default::default() }, g.at);
                let last = g.rw.ssa().op(last).results()[0];
                g.in_bounds(last, zero, dim_size)
            }, |g| {
                let value = Const::int(ApInt::new(1, 1), Ty::I1).into_attr(ctx);
                let c = g.rw.create_at(&arith::Constant { value, result: Ty::I1, ..Default::default() }, g.at);
                g.rw.ssa().op(c).results()[0]
            });
            self.assert(check, &alloc::format!("subview runs out-of-bounds along dimension {i}"));
        }
    }

    /// `scf.if %c -> i1`：两支各算出一个 `i1`
    fn if_i1(&mut self, c: ValueId, then: impl FnOnce(&mut Self) -> ValueId, other: impl FnOnce(&mut Self) -> ValueId) -> ValueId {
        let results_ty: Vec<Ty> = vec![Ty::I1];
        let i = self.rw.create_at(&scf::If { condition: c, results: results_ty, ..Default::default() }, self.at);
        let saved = self.at;
        let then_r = self.rw.ssa().op(i).regions()[0];
        let then_b = self.rw.add_block(then_r);
        let else_r = self.rw.ssa().op(i).regions()[1];
        let else_b = self.rw.add_block(else_r);
        self.at = At::End(then_b);
        let tv = then(self);
        self.rw.create_at(&scf::YieldOp { results: vec![tv], ..Default::default() }, At::End(then_b));
        self.at = At::End(else_b);
        let ev = other(self);
        self.rw.create_at(&scf::YieldOp { results: vec![ev], ..Default::default() }, At::End(else_b));
        self.at = saved;
        self.rw.ssa().op(i).results()[0]
    }

    fn load_store(&mut self, memref: ValueId, indices: &[ValueId]) {
        let ctx = self.rw.ctx();
        let Some(shape) = Shaped::dims_of(self.rw.ssa().value(memref).ty(), ctx) else { return };
        if shape.is_empty() {
            return;
        }
        let zero = self.index(0);
        let mut cond: Option<ValueId> = None;
        for (i, &ix) in indices.iter().enumerate().take(shape.len()) {
            let d = self.dim(memref, i as i64);
            let d = self.fold_value(d);
            let ok = self.in_bounds(ix, zero, d);
            cond = Some(match cond {
                Some(c) => {
                    let a = self.andi(c, ok);
                    self.fold_value(a)
                }
                None => ok,
            });
        }
        if let Some(c) = cond {
            self.assert(c, "out-of-bounds access");
        }
    }

    fn dim_op(&mut self, x: &memref::DimOp) {
        let r = self.rw.create_at(&memref::RankOp { memref: x.source, result: Ty::INDEX, ..Default::default() }, self.at);
        let rank = self.rw.ssa().op(r).results()[0];
        let zero = self.index(0);
        let ok = self.in_bounds(x.index, zero, rank);
        self.assert(ok, "index is out of bounds");
    }

    fn copy(&mut self, x: &memref::CopyOp) {
        let ctx = self.rw.ctx();
        let (Some(s), Some(t)) = (Shaped::dims_of(self.rw.ssa().value(x.source).ty(), ctx), Shaped::dims_of(self.rw.ssa().value(x.target).ty(), ctx)) else { return };
        for i in 0..s.len().min(t.len()) {
            if s[i] != i64::MIN && t[i] != i64::MIN {
                continue;
            }
            let sd = if s[i] == i64::MIN { self.dim(x.source, i as i64) } else { self.index(s[i]) };
            let td = if t[i] == i64::MIN { self.dim(x.target, i as i64) } else { self.index(t[i]) };
            let eq = self.cmpi(CmpIPredicate::eq, sd, td);
            self.assert(eq, &alloc::format!("size of {i}-th source/target dim does not match"));
        }
    }

    fn assume_alignment(&mut self, x: &memref::AssumeAlignmentOp) {
        let ctx = self.rw.ctx();
        let Some(align) = ctx.attr_data(x.alignment).as_i64() else { return };
        let p = self.rw.create_at(&memref::ExtractAlignedPointerAsIndexOp { source: x.memref, aligned_pointer: Ty::INDEX, ..Default::default() }, self.at);
        let p = self.rw.ssa().op(p).results()[0];
        let a = self.index(align as i64);
        let rest = self.rw.create_at(&arith::RemUI { lhs: p, rhs: a, result: Ty::INDEX, ..Default::default() }, self.at);
        let rest = self.rw.ssa().op(rest).results()[0];
        let zero = self.index(0);
        let eq = self.cmpi(CmpIPredicate::eq, rest, zero);
        self.assert(eq, &alloc::format!("memref is not aligned to {align}"));
    }

    fn cast(&mut self, x: &memref::CastOp) {
        let ctx = self.rw.ctx();
        let src_ty = self.rw.ssa().value(x.source).ty();
        let Some(rdims) = Shaped::dims_of(x.dest, ctx) else { return };
        let sdims = Shaped::dims_of(src_ty, ctx);
        if sdims.is_none() {
            let r = self.rw.create_at(&memref::RankOp { memref: x.source, result: Ty::INDEX, ..Default::default() }, self.at);
            let r = self.rw.ssa().op(r).results()[0];
            let n = self.index(rdims.len() as i64);
            let eq = self.cmpi(CmpIPredicate::eq, r, n);
            self.assert(eq, "rank mismatch");
        }
        // 全动态布局的辅助 cast 取元数据
        let space = Shaped::of(x.dest, ctx).and_then(|s| s.memory_space(ctx));
        let dyn_ty = crate::BufferAnalysis::memref_of(ctx, ctx.tensor(&vec![i64::MIN; rdims.len()], ctx.elem(x.dest)), crate::LayoutMap::FullyDynamic, space.clone());
        let dest_ty = dyn_ty;
        let helper = self.rw.create_at(&memref::CastOp { source: x.source, dest: dest_ty, ..Default::default() }, self.at);
        let helper = self.rw.ssa().op(helper).results()[0];
        let base = crate::BufferAnalysis::memref_of(ctx, ctx.tensor(&[], ctx.elem(x.dest)), crate::LayoutMap::Identity, space);
        let md = memref::ExtractStridedMetadataOp { source: helper, base_buffer: base, offset: Ty::INDEX, sizes: vec![Ty::INDEX; rdims.len()], strides: vec![Ty::INDEX; rdims.len()], ..Default::default() };
        let md = self.rw.create_at(&md, self.at);
        for (i, &d) in rdims.iter().enumerate() {
            if sdims.as_ref().is_some_and(|s| s[i] != i64::MIN) || d == i64::MIN {
                continue;
            }
            let sd = self.dim(x.source, i as i64);
            let rd = self.index(d);
            let eq = self.cmpi(CmpIPredicate::eq, sd, rd);
            self.assert(eq, &alloc::format!("size mismatch of dim {i}"));
        }
        let Some((strides, offset)) = crate::behaviors::MemRefCast::strides_offset(ctx, x.dest) else { return };
        if offset != i64::MIN {
            let so = self.rw.ssa().op(md).results()[1];
            let ro = self.index(offset);
            let eq = self.cmpi(CmpIPredicate::eq, so, ro);
            self.assert(eq, "offset mismatch");
        }
        for (i, &s) in strides.iter().enumerate() {
            if s == i64::MIN {
                continue;
            }
            let ss = self.rw.ssa().op(md).results()[2 + rdims.len() + i];
            let rs = self.index(s);
            let eq = self.cmpi(CmpIPredicate::eq, ss, rs);
            self.assert(eq, &alloc::format!("stride mismatch of dim {i}"));
        }
    }

    // ------------------------------------------------------------ linalg

    fn icmp(&mut self, pred: IndexCmpPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        let o = self.rw.create_at(&idx::CmpOp { pred, lhs, rhs, result: mlircontext::Ty::I1, ..Default::default() }, self.at);
        self.rw.ssa().op(o).results()[0]
    }

    fn structured(&mut self, inputs: &[ValueId], outputs: &[ValueId], maps: &[AffineMap]) {
        let ctx = self.rw.ctx();
        let operands: Vec<ValueId> = inputs.iter().chain(outputs).copied().collect();
        let n = maps.first().map_or(0, |m| m.dims as usize);
        // 各循环的范围：第一个直接以它为下标的操作数维（上游 `createLoopRanges`）
        let mut ends: Vec<Option<Ofr>> = vec![None; n];
        for (&v, m) in operands.iter().zip(maps) {
            let Some(shape) = Shaped::dims_of(self.rw.ssa().value(v).ty(), ctx) else { continue };
            for (k, e) in m.results.iter().enumerate() {
                if let AffineExpr::Dim(d) = e
                    && ends[*d as usize].is_none()
                {
                    ends[*d as usize] = Some(if shape[k] == i64::MIN {
                        let dv = self.dim(v, k as i64);
                        Ofr::V(dv)
                    } else {
                        Ofr::C(shape[k])
                    });
                }
            }
        }
        let Some(ends) = ends.into_iter().collect::<Option<Vec<Ofr>>>() else { return };
        let zero = self.index(0);
        let one = self.index(1);
        let starts = vec![Ofr::C(0); n];
        let mut non_degenerate: Option<ValueId> = None;
        for (&s, &e) in starts.iter().zip(&ends) {
            let sv = self.ofr(s);
            let ev = self.ofr(e);
            let c = self.icmp(IndexCmpPredicate::slt, sv, ev);
            non_degenerate = Some(match non_degenerate {
                Some(prev) => self.andi(prev, c),
                None => c,
            });
        }
        let Some(cond) = non_degenerate else { return };
        let i = self.rw.create_at(&scf::If { condition: cond, results: Vec::new(), ..Default::default() }, self.at);
        let r = self.rw.ssa().op(i).regions()[0];
        let b = self.rw.add_block(r);
        let y = self.rw.create_at(&scf::YieldOp::default(), At::End(b));
        let saved = self.at;
        self.at = At::Before(y);
        let mut last = Vec::new();
        for &e in &ends {
            let ev = self.ofr(e);
            let o = self.rw.create_at(&idx::SubOp { lhs: ev, rhs: one, result: Ty::INDEX, ..Default::default() }, self.at);
            last.push(self.fold(o));
        }
        let last: Vec<Ofr> = last.into_iter().map(Ofr::V).collect();
        for (k, (&v, m)) in operands.iter().zip(maps).enumerate() {
            let Some(shape) = Shaped::dims_of(self.rw.ssa().value(v).ty(), ctx) else { continue };
            for (dim, e) in m.results.iter().enumerate() {
                let single = AffineMap { dims: m.dims, syms: m.syms, results: vec![e.clone()] };
                let at_op = match self.at {
                    At::Before(o) => o,
                    _ => return,
                };
                let si = ComposedApply::new(self.rw, at_op).apply(ctx, &single, &starts);
                let ei = ComposedApply::new(self.rw, at_op).apply(ctx, &single, &last);
                let si = self.ofr(si);
                let ei = self.ofr(ei);
                let mn = self.rw.create_at(&idx::MinSOp { lhs: si, rhs: ei, result: Ty::INDEX, ..Default::default() }, self.at);
                let mn = self.fold(mn);
                let c = self.icmp(IndexCmpPredicate::sge, mn, zero);
                let c = self.fold_value(c);
                self.assert(c, &alloc::format!("unexpected negative result on dimension #{dim} of input/output operand #{k}"));
                let mx = self.rw.create_at(&idx::MaxSOp { lhs: si, rhs: ei, result: Ty::INDEX, ..Default::default() }, self.at);
                let mx = self.fold(mx);
                let inferred = self.rw.create_at(&idx::AddOp { lhs: mx, rhs: one, result: Ty::INDEX, ..Default::default() }, self.at);
                let inferred = self.fold(inferred);
                let actual = if shape[dim] == i64::MIN { self.dim(v, dim as i64) } else { self.index(shape[dim]) };
                let pred = if matches!(e, AffineExpr::Dim(_)) { IndexCmpPredicate::eq } else { IndexCmpPredicate::sle };
                let c = self.icmp(pred, inferred, actual);
                let c = self.fold_value(c);
                self.assert(c, &alloc::format!("dimension #{dim} of input/output operand #{k} is incompatible with inferred dimension size"));
            }
        }
        self.at = saved;
    }
}

/// linalg 结构化 op 的（输入, 输出, map）
fn structured(table: &GeneralizeTable, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(Vec<ValueId>, Vec<ValueId>, Vec<AffineMap>)> {
    let ctx = ssa.ctx();
    if let Some(g) = ssa.op(op).get::<linalg::Generic>() {
        let maps = linalg::NamedParts::maps_of(ctx, &g.indexing_maps)?;
        return Some((g.inputs, g.outputs, maps));
    }
    table.operand_maps(ssa, op)
}
