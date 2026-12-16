//! bufferization 方言的规范化规则（MLIR `BufferizationOps.cpp` 的 `getCanonicalizationPatterns`）：
//!
//! - `alloc_tensor`：常量动态大小并进类型再 `tensor.cast` 回去（`ReplaceStaticShapeDims`）；`tensor.dim` 取它的动态维
//!   改成对应的大小操作数（`FoldDimOfAllocTensorOp`）。
//! - `clone`：没有用处时删掉；与源只各有一个释放、且其中一个在 clone 所在块时，换成源（类型不同时 `memref.cast`）并删掉
//!   那个多余的释放（`SimplifyClones`）。
//! - `to_tensor`：`tensor.dim` 改问缓冲区（`DimOfToTensorFolder`）。
//! - `to_buffer`：`memref.dim` 改问张量（`DimOfCastOp`）；只读时 `memref.load` 改成 `tensor.extract`（`LoadOfToBuffer`）；
//!   吞掉张量上的 `tensor.cast`（`ToBufferOfCast`）；`to_buffer(to_tensor(m))` 化成 `m`（`ToBufferToTensorFolding`）。
//! - `dealloc`：要释放的去重（条件取或）、保留的去重、没有要释放的换成 `false`、条件恒假的去掉、
//!   `extract_strided_metadata` 的源是分配时直接释放源、只被它用的分配连同这一项删掉。

use alloc::vec::Vec;

use mlircontext::{Dim, IntoStatic, MemRefType, OpId, Ty, Type, ValueId};
use mlirformat::dialects::{arith, bufferization, memref, tensor};

use super::super::bufferize::{BufferCast, MemRefCast};
use crate::alias::MemEffects;
use mlirformat::AccessKind;
use super::super::region_branch::Bound;
use super::bounds::bound_int;
use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(ReplaceStaticShapeDims);
    t.add(FoldDimOfAllocTensorOp);
    t.add(SimplifyClones);
    t.add(DimOfToTensorFolder);
    t.add(DimOfCastOp);
    t.add(LoadOfToBuffer);
    t.add(ToBufferOfCast);
    t.add(ToBufferToTensorFolding);
    register_dealloc(t);
}

/// `dealloc` 的规范化规则（上游 `populateDeallocOpCanonicalizationPatterns`）
pub(super) fn register_dealloc(t: &mut RuleTable) {
    t.add(DeallocRemoveDuplicateDeallocMemrefs);
    t.add(DeallocRemoveDuplicateRetainedMemrefs);
    t.add(EraseEmptyDealloc);
    t.add(EraseAlwaysFalseDealloc);
    t.add(SkipExtractMetadataOfAlloc);
    t.add(RemoveAllocDeallocPairWhenNoOtherUsers);
}

/// 副作用的查询
pub(super) struct Effects<'r, 's, 'a> {
    pub(super) rw: &'r Rewriter<'s, 'a>,
}

impl Effects<'_, '_, '_> {
    /// `op` 在 `v` 上有 `kind` 副作用（副作用未知时为假，同上游 `hasEffect`）
    pub(super) fn has(&self, op: OpId, kind: AccessKind, v: ValueId) -> bool {
        let rw = self.rw;
        rw.dialects().effects(rw.ctx(), rw.ssa(), op).is_some_and(|es| es.iter().any(|e| e.kind == kind && e.addr == Some(v)))
    }

    /// `op` 只有在 `v` 上分配这一项副作用（上游 `hasSingleEffect<Allocate>`）
    fn only_alloc(&self, op: OpId, v: ValueId) -> bool {
        let rw = self.rw;
        rw.dialects().effects(rw.ctx(), rw.ssa(), op).is_some_and(|es| !es.is_empty() && es.iter().all(|e| e.kind == AccessKind::Alloc && e.addr == Some(v)))
    }

    /// `v` 唯一的释放（上游 `memref::findDealloc`）：没有为 `Some(None)`，多于一个或是 `realloc` 为 `None`
    fn find_dealloc(&self, v: ValueId) -> Option<Option<OpId>> {
        let ssa = self.rw.ssa();
        let mut found = None;
        for u in ssa.value(v).uses().iter().map(|u| u.op) {
            if !self.has(u, AccessKind::Free, v) {
                continue;
            }
            if ssa.op(u).is::<memref::ReallocOp>() || found.is_some() {
                return None;
            }
            found = Some(u);
        }
        Some(found)
    }

    /// 视图 op（上游 `ViewLikeOpInterface`：源是第 0 个操作数、视图是第 0 个结果）
    pub(super) fn is_view(name: &str) -> bool {
        const VIEWS: [&str; 10] = [
            "memref.assume_alignment",
            "memref.cast",
            "memref.extract_strided_metadata",
            "memref.memory_space_cast",
            "memref.reinterpret_cast",
            "memref.reshape",
            "memref.expand_shape",
            "memref.collapse_shape",
            "memref.subview",
            "memref.view",
        ];
        VIEWS.contains(&name)
    }

    /// 视图之下的值（上游沿 `ViewLikeOpInterface` 的 `getViewSource` 往上找）
    pub(super) fn view_base(&self, mut v: ValueId) -> ValueId {
        let ssa = self.rw.ssa();
        while let Some(d) = ssa.value(v).defining_op() {
            if !Self::is_view(ssa.op(d).name()) || ssa.op(d).result(0) != v {
                break;
            }
            v = ssa.op(d).operand(0);
        }
        v
    }
}

/// `dealloc` 的要释放与条件换成 `memrefs` / `conditions`；没有变化时为假（上游 `updateDeallocIfChanged`）
pub(super) struct DeallocUpdate;

impl DeallocUpdate {
    pub(super) fn apply(rw: &mut Rewriter<'_, '_>, op: OpId, d: &bufferization::DeallocOp, memrefs: Vec<ValueId>, conditions: Vec<ValueId>) -> bool {
        if d.memrefs == memrefs && d.conditions == conditions {
            return false;
        }
        rw.update(op, &bufferization::DeallocOp { memrefs, conditions, ..d.clone() });
        true
    }

    /// 新建保留值为 `retained` 的 `dealloc`，返回它的结果
    pub(super) fn create(rw: &mut Rewriter<'_, '_>, memrefs: Vec<ValueId>, conditions: Vec<ValueId>, retained: Vec<ValueId>, before: OpId) -> Vec<ValueId> {
        let updated_conditions = alloc::vec![Ty::I1; retained.len()];
        let n = rw.create(&bufferization::DeallocOp { memrefs, conditions, retained, updated_conditions, ..Default::default() }, before);
        rw.ssa().op(n).results().to_vec()
    }

    pub(super) fn constant_bool(rw: &mut Rewriter<'_, '_>, b: bool, before: OpId) -> ValueId {
        rw.create_value(&arith::Constant { value: mlircontext::Attribute::Bool(b), result: Type::I1, ..Default::default() }, before)
    }
}

struct ReplaceStaticShapeDims;

impl<'a> Rule<'a> for ReplaceStaticShapeDims {
    type Root = bufferization::AllocTensorOp;

    fn rewrite(&self, r: &bufferization::AllocTensorOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if r.copy.is_some() {
            return false;
        }
        let mut ty = rw.ssa().interners().legacy_type(r.result).clone();
        let Type::Shaped(s) = &mut ty else { return false };
        let Some(shape) = s.shape.as_mut() else { return false };
        let mut sizes = r.dynamic_sizes.iter();
        let mut dynamic = Vec::new();
        for d in shape.iter_mut() {
            if !matches!(d, Dim::Dynamic) {
                continue;
            }
            let Some(&v) = sizes.next() else { return false };
            match bound_int(rw, Bound::Value(v)) {
                Some(n) if n >= 0 => *d = Dim::Static(n),
                _ => dynamic.push(v),
            }
        }
        if &ty == rw.ssa().interners().legacy_type(r.result) {
            return false;
        }
        let result_ty = rw.ssa().interners().legacy_ty(&ty);
        let n = rw.create_value(&bufferization::AllocTensorOp { dynamic_sizes: dynamic, result: result_ty, ..Default::default() }, op);
        let dest_ty = rw.ssa().interners().legacy_ty(&rw.ssa().interners().legacy_type(r.result));
        let v = rw.create_value(&tensor::CastOp { source: n, dest: dest_ty, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

struct FoldDimOfAllocTensorOp;

impl<'a> Rule<'a> for FoldDimOfAllocTensorOp {
    type Root = tensor::DimOp;

    fn rewrite(&self, r: &tensor::DimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(a) = rw.ssa().value(r.source).defining::<bufferization::AllocTensorOp>() else { return false };
        let Some(i) = bound_int(rw, Bound::Value(r.index)) else { return false };
        let Some(shape) = rw.ssa().interners().legacy_type(a.result).shape().map(<[Dim]>::to_vec) else { return false };
        let Ok(i) = usize::try_from(i) else { return false };
        if i >= shape.len() || !matches!(shape[i], Dim::Dynamic) {
            return false;
        }
        // 上游 `getDynamicSize`：有 `copy` 时问它的维
        let v = match a.copy {
            Some(c) => rw.create_value(&tensor::DimOp { source: c, index: r.index, result: Ty::INDEX, ..Default::default() }, op),
            None => {
                let k = shape[..i].iter().filter(|d| matches!(d, Dim::Dynamic)).count();
                a.dynamic_sizes[k]
            }
        };
        rw.replace(op, &[v]);
        true
    }
}

struct SimplifyClones;

impl<'a> Rule<'a> for SimplifyClones {
    type Root = bufferization::CloneOp;

    fn rewrite(&self, r: &bufferization::CloneOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let out = rw.ssa().op(op).result(0);
        if !rw.ssa().value(out).has_uses() {
            rw.erase(op);
            return true;
        }
        let src_ty = rw.ssa().value(r.input).ty().clone().into_static();
        let output = rw.ssa().interners().legacy_type(r.output).clone();
        if src_ty != output && !MemRefCast::compatible(&src_ty, &output) {
            return false;
        }
        let fx = Effects { rw };
        let canonical = fx.view_base(r.input);
        let Some(clone_dealloc) = fx.find_dealloc(out) else { return false };
        let Some(source_dealloc) = fx.find_dealloc(canonical) else { return false };
        let ssa = rw.ssa();
        let block = |o: OpId| ssa.op(o).parent_block();
        if let (Some(a), Some(b)) = (clone_dealloc, source_dealloc) {
            if block(a) == block(b) {
                return false;
            }
        }
        let here = block(op);
        let redundant = match (clone_dealloc, source_dealloc) {
            (Some(c), _) if block(c) == here => c,
            (_, Some(s)) if block(s) == here => s,
            _ => return false,
        };
        // 其间不能有别的释放
        let mut pos = ssa.op(op).next();
        loop {
            let Some(p) = pos else { return false };
            if p == redundant {
                break;
            }
            let frees = rw.dialects().effects(rw.ctx(), ssa, p).is_some_and(|es| es.iter().any(|e| e.kind == AccessKind::Free));
            if frees {
                return false;
            }
            pos = ssa.op(p).next();
        }
        let dest_ty = rw.ssa().interners().legacy_ty(&output);
        let source = if src_ty != output { rw.create_value(&memref::CastOp { source: r.input, dest: dest_ty, ..Default::default() }, op) } else { r.input };
        rw.replace(op, &[source]);
        rw.erase(redundant);
        true
    }
}

struct DimOfToTensorFolder;

impl<'a> Rule<'a> for DimOfToTensorFolder {
    type Root = tensor::DimOp;

    fn rewrite(&self, r: &tensor::DimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(t) = rw.ssa().value(r.source).defining::<bufferization::ToTensorOp>() else { return false };
        let v = rw.create_value(&memref::DimOp { source: t.buffer, index: r.index, result: Ty::INDEX, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

struct DimOfCastOp;

impl<'a> Rule<'a> for DimOfCastOp {
    type Root = memref::DimOp;

    fn rewrite(&self, r: &memref::DimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(b) = rw.ssa().value(r.source).defining::<bufferization::ToBufferOp>() else { return false };
        let v = rw.create_value(&tensor::DimOp { source: b.tensor, index: r.index, result: Ty::INDEX, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

struct LoadOfToBuffer;

impl<'a> Rule<'a> for LoadOfToBuffer {
    type Root = memref::LoadOp;

    fn rewrite(&self, r: &memref::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(b) = rw.ssa().value(r.memref).defining::<bufferization::ToBufferOp>() else { return false };
        if !b.read_only {
            return false;
        }
        let result_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(r.result));
        let v = rw.create_value(&tensor::ExtractOp { tensor: b.tensor, indices: r.indices.clone(), result: result_ty, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

struct ToBufferOfCast;

impl<'a> Rule<'a> for ToBufferOfCast {
    type Root = bufferization::ToBufferOp;

    fn rewrite(&self, r: &bufferization::ToBufferOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = rw.ssa().value(r.tensor).defining::<tensor::CastOp>() else { return false };
        let src = rw.ssa().value(c.source).ty().clone().into_static();
        let Some(shape) = src.shape().map(<[Dim]>::to_vec) else { return false };
        let buffer = rw.ssa().interners().legacy_type(r.buffer).clone();
        if MemRefType::try_from(&buffer).is_err() {
            return false;
        }
        // 上游 `cloneWith(形状, 元素)`：无秩的 memref 也变成有秩，布局与内存空间保留
        let mut ty = buffer;
        let Type::Shaped(s) = &mut ty else { return false };
        s.shape = Some(shape);
        s.elem = alloc::boxed::Box::new(src.element_type().owned());
        let buffer_ty = rw.ssa().interners().legacy_ty(&ty);
        let m = rw.create_value(&bufferization::ToBufferOp { tensor: c.source, read_only: r.read_only, buffer: buffer_ty, ..Default::default() }, op);
        let dest_ty = rw.ssa().interners().legacy_ty(&rw.ssa().interners().legacy_type(r.buffer));
        let v = rw.create_value(&memref::CastOp { source: m, dest: dest_ty, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

struct ToBufferToTensorFolding;

impl<'a> Rule<'a> for ToBufferToTensorFolding {
    type Root = bufferization::ToBufferOp;

    fn rewrite(&self, _: &bufferization::ToBufferOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        BufferCast { rw, alignment: 0 }.fold_to_buffer(op)
    }
}

struct DeallocRemoveDuplicateDeallocMemrefs;

impl<'a> Rule<'a> for DeallocRemoveDuplicateDeallocMemrefs {
    type Root = bufferization::DeallocOp;

    fn rewrite(&self, r: &bufferization::DeallocOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (mut memrefs, mut conditions): (Vec<ValueId>, Vec<ValueId>) = (Vec::new(), Vec::new());
        for (&m, &c) in r.memrefs.iter().zip(&r.conditions) {
            match memrefs.iter().position(|&x| x == m) {
                Some(i) if conditions[i] != c => {
                    conditions[i] = rw.create_value(&arith::OrI { lhs: conditions[i], rhs: c, result: Type::I1, ..Default::default() }, op);
                }
                Some(_) => {}
                None => {
                    memrefs.push(m);
                    conditions.push(c);
                }
            }
        }
        DeallocUpdate::apply(rw, op, r, memrefs, conditions)
    }
}

struct DeallocRemoveDuplicateRetainedMemrefs;

impl<'a> Rule<'a> for DeallocRemoveDuplicateRetainedMemrefs {
    type Root = bufferization::DeallocOp;

    fn rewrite(&self, r: &bufferization::DeallocOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut retained: Vec<ValueId> = Vec::new();
        let mut idx = Vec::with_capacity(r.retained.len());
        for &v in &r.retained {
            match retained.iter().position(|&x| x == v) {
                Some(i) => idx.push(i),
                None => {
                    idx.push(retained.len());
                    retained.push(v);
                }
            }
        }
        if retained.len() == r.retained.len() {
            return false;
        }
        let results = DeallocUpdate::create(rw, r.memrefs.clone(), r.conditions.clone(), retained, op);
        let replacements: Vec<ValueId> = idx.into_iter().map(|i| results[i]).collect();
        rw.replace(op, &replacements);
        true
    }
}

struct EraseEmptyDealloc;

impl<'a> Rule<'a> for EraseEmptyDealloc {
    type Root = bufferization::DeallocOp;

    fn rewrite(&self, r: &bufferization::DeallocOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !r.memrefs.is_empty() {
            return false;
        }
        let f = DeallocUpdate::constant_bool(rw, false, op);
        let n = rw.ssa().op(op).results().len();
        rw.replace(op, &alloc::vec![f; n]);
        true
    }
}

struct EraseAlwaysFalseDealloc;

impl<'a> Rule<'a> for EraseAlwaysFalseDealloc {
    type Root = bufferization::DeallocOp;

    fn rewrite(&self, r: &bufferization::DeallocOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (mut memrefs, mut conditions) = (Vec::new(), Vec::new());
        for (&m, &c) in r.memrefs.iter().zip(&r.conditions) {
            if bound_int(rw, Bound::Value(c)) != Some(0) {
                memrefs.push(m);
                conditions.push(c);
            }
        }
        DeallocUpdate::apply(rw, op, r, memrefs, conditions)
    }
}

struct SkipExtractMetadataOfAlloc;

impl<'a> Rule<'a> for SkipExtractMetadataOfAlloc {
    type Root = bufferization::DeallocOp;

    fn rewrite(&self, r: &bufferization::DeallocOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let fx = Effects { rw };
        let memrefs: Vec<ValueId> = r
            .memrefs
            .iter()
            .map(|&m| {
                let Some(e) = rw.ssa().value(m).defining::<memref::ExtractStridedMetadataOp>() else { return m };
                match rw.ssa().value(e.source).defining_op() {
                    Some(a) if fx.has(a, AccessKind::Alloc, e.source) => e.source,
                    _ => m,
                }
            })
            .collect();
        DeallocUpdate::apply(rw, op, r, memrefs, r.conditions.clone())
    }
}

struct RemoveAllocDeallocPairWhenNoOtherUsers;

impl<'a> Rule<'a> for RemoveAllocDeallocPairWhenNoOtherUsers {
    type Root = bufferization::DeallocOp;

    fn rewrite(&self, r: &bufferization::DeallocOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let fx = Effects { rw };
        let (mut memrefs, mut conditions, mut dead) = (Vec::new(), Vec::new(), Vec::new());
        for (&m, &c) in r.memrefs.iter().zip(&r.conditions) {
            if let Some(a) = rw.ssa().value(m).defining_op() {
                if fx.has(a, AccessKind::Alloc, m) && fx.only_alloc(a, m) && rw.ssa().value(m).uses().len() == 1 {
                    dead.push(a);
                    continue;
                }
            }
            memrefs.push(m);
            conditions.push(c);
        }
        if !DeallocUpdate::apply(rw, op, r, memrefs, conditions) {
            return false;
        }
        for a in dead {
            rw.erase(a);
        }
        true
    }
}
