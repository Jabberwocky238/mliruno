//! `BufferizationToMemRef`：bufferization 方言降到 memref（MLIR 的 `-convert-bufferization-to-memref`，
//! `BufferizationToMemRef.cpp`）：
//!
//! - `bufferization.clone` → 同形状、恒等布局的 `memref.alloc`（动态维取源的 `memref.dim`；布局不同时再 `memref.cast`）
//!   + `memref.copy`；
//! - `bufferization.dealloc` → 同 `bufferization-lower-deallocations`（需要辅助函数时建在模块开头）。
//!
//! 整个 bufferization 方言非法，别的 op 剩下就报错。根须是 `builtin.module` 或函数。

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use mlirformat::{ApInt, Const};
use mlirformat::dialects::{arith, bufferization, func, memref, scf};
use mlircontext::{At, StaticSingleAssignment};

use crate::passes::transforms::LowerDeallocations;
use crate::{Behaviors, BufferAnalysis, LayoutMap, Pass, PassCx, PassError, Rewriter};

/// bufferization → memref
pub struct BufferizationToMemRef {
    behaviors: Behaviors,
}

impl BufferizationToMemRef {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Default for BufferizationToMemRef {
    fn default() -> Self {
        Self::new()
    }
}

impl Pass for BufferizationToMemRef {
    fn name(&self) -> &str {
        "convert-bufferization-to-memref"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let fail = |m: String| PassError::new(self.name(), m);
        if !ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() && !ssa.op(op).is::<func::FuncOp>() {
            return Err(fail(String::from("root operation must be a builtin.module or a function")).at(op));
        }
        let clones: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<bufferization::CloneOp>()).collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for c in clones {
            let Some(x) = rw.ssa().op(c).get::<bufferization::CloneOp>() else { continue };
            let output = rw.ssa().cfg().interners().legacy_type(x.output).clone();
            let at = At::Before(c);
            let Some(shape) = output.dims() else {
                let alloc = unranked(&mut rw, &x, at);
                rw.create_at(&memref::CopyOp { source: x.input, target: alloc, ..Default::default() }, at);
                rw.replace(c, &[alloc]);
                continue;
            };
            let space = output.shaped().and_then(|s| s.memory_space()).map(Attribute::owned);
            let alloc_ty = BufferAnalysis::memref_of(&output, LayoutMap::Identity, space);
            // 恒等布局的分配要能 cast 成结果类型（步长、偏移两边都静态时得相等），否则同上游转不了
            let compatible = match (crate::behaviors::MemRefCast::strides_offset(&alloc_ty), crate::behaviors::MemRefCast::strides_offset(&output)) {
                (Some((sa, oa)), Some((sb, ob))) => {
                    let ok = |a: i64, b: i64| a == b || a == i64::MIN || b == i64::MIN;
                    ok(oa, ob) && sa.len() == sb.len() && sa.iter().zip(&sb).all(|(&a, &b)| ok(a, b))
                }
                _ => false,
            };
            if !compatible {
                return Err(fail(String::from("failed to legalize operation 'bufferization.clone' that was explicitly marked illegal")).at(c));
            }
            let mut dyn_sizes = Vec::new();
            for (i, &d) in shape.iter().enumerate() {
                if d != i64::MIN {
                    continue;
                }
                let k = index(&mut rw, i as i64, at);
                let dim = rw.create_at(&memref::DimOp { source: x.input, index: k, result: Ty::INDEX, ..Default::default() }, at);
                dyn_sizes.push(rw.ssa().op(dim).result(0));
            }
            let memref_ty = rw.ssa().cfg().interners().legacy_ty(&alloc_ty);
            let a = rw.create_at(&memref::AllocOp { dynamic_sizes: dyn_sizes, memref: memref_ty, ..Default::default() }, at);
            let mut alloc = rw.ssa().op(a).result(0);
            if alloc_ty != output {
                let dest_ty = rw.ssa().cfg().interners().legacy_ty(&output);
                let cast = rw.create_at(&memref::CastOp { source: alloc, dest: dest_ty, ..Default::default() }, at);
                alloc = rw.ssa().op(cast).result(0);
            }
            rw.create_at(&memref::CopyOp { source: x.input, target: alloc, ..Default::default() }, at);
            rw.replace(c, &[alloc]);
        }
        LowerDeallocations::lower(&mut rw, op, true, self.name())?;
        // 整个方言非法：还剩别的 bufferization op 就报错
        let left: Vec<OpId> = rw.ssa().op(op).preorder().filter(|&o| rw.ssa().op(o).dialect() == "bufferization").collect();
        if let Some(&o) = left.first() {
            let n = String::from(rw.ssa().op(o).name());
            return Err(fail(alloc::format!("failed to legalize operation '{n}' that was explicitly marked illegal")).at(o));
        }
        Ok(())
    }
}

fn index(rw: &mut Rewriter<'_, '_>, k: i64, at: At) -> ValueId {
    let value = Attribute::from(Const::int(ApInt::new(64, i128::from(k)), Ty::INDEX));
    let o = rw.create_at(&arith::Constant { value, result: Ty::INDEX, ..Default::default() }, at);
    rw.ssa().op(o).result(0)
}

/// 无秩的 clone：逐维取长度存进 `memref<?xindex>`、乘出总长，分配一维的再 `memref.reshape` 回去
fn unranked(rw: &mut Rewriter<'_, '_>, x: &bufferization::CloneOp, at: At) -> ValueId {
    let output = rw.ssa().cfg().interners().legacy_type(x.output).clone();
    let zero = index(rw, 0, at);
    let one = index(rw, 1, at);
    let r = rw.create_at(&memref::RankOp { memref: x.input, result: Ty::INDEX, ..Default::default() }, at);
    let rank = rw.ssa().op(r).result(0);
    let shape_ty = BufferAnalysis::memref_of(&Type::tensor(&[i64::MIN], Ty::INDEX), LayoutMap::Identity, None);
    let memref_ty = rw.ssa().cfg().interners().legacy_ty(&shape_ty);
    let sh = rw.create_at(&memref::AllocaOp { dynamic_sizes: vec![rank], memref: memref_ty, ..Default::default() }, at);
    let shape = rw.ssa().op(sh).result(0);
    let results_ty: Vec<Ty> = vec![Ty::INDEX];
    let f = rw.create_at(&scf::For { lower_bound: zero, upper_bound: rank, step: one, init_args: vec![one], results: results_ty, ..Default::default() }, at);
    let body = rw.add_block(rw.ssa().op(f).region(0));
    let i = rw.add_arg(body, mlircontext::Ty::INDEX);
    let acc = rw.add_arg(body, mlircontext::Ty::INDEX);
    let end = At::End(body);
    let d = rw.create_at(&memref::DimOp { source: x.input, index: i, result: Ty::INDEX, ..Default::default() }, end);
    let d = rw.ssa().op(d).result(0);
    rw.create_at(&memref::StoreOp { value: d, memref: shape, indices: vec![i], ..Default::default() }, end);
    let m = rw.create_at(&arith::MulI { lhs: acc, rhs: d, result: Ty::INDEX, ..Default::default() }, end);
    let m = rw.ssa().op(m).result(0);
    rw.create_at(&scf::YieldOp { results: vec![m], ..Default::default() }, end);
    let size = rw.ssa().op(f).result(0);
    let flat = BufferAnalysis::memref_of(&Type::tensor(&[i64::MIN], output.element_type().owned()), LayoutMap::Identity, None);
    let memref_ty = rw.ssa().cfg().interners().legacy_ty(&flat);
    let a = rw.create_at(&memref::AllocOp { dynamic_sizes: vec![size], memref: memref_ty, ..Default::default() }, at);
    let a = rw.ssa().op(a).result(0);
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&output);
    let re = rw.create_at(&memref::ReshapeOp { source: a, shape, result: result_ty, ..Default::default() }, at);
    rw.ssa().op(re).result(0)
}
