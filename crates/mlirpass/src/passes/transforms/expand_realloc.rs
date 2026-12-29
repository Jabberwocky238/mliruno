//! `ExpandRealloc`：`memref.realloc` 展开成按大小判断的 `scf.if`（MLIR 的 `-expand-realloc`，`ExpandRealloc.cpp`）：
//!
//! ```mlir
//! %c0 = arith.constant 0 : index
//! %dim = memref.dim %old, %c0 : memref<?xf32>
//! %smaller = arith.cmpi ult, %dim, %size : index
//! %r = scf.if %smaller -> (memref<?xf32>) {
//!   %new = memref.alloc(%size) : memref<?xf32>
//!   %sub = memref.subview %new[0] [%dim] [1] : ..
//!   memref.copy %old, %sub : ..
//!   memref.dealloc %old : memref<?xf32>          // `emit-deallocs=false` 时不写
//!   scf.yield %new : memref<?xf32>
//! } else {
//!   %cast = memref.reinterpret_cast %old to offset: [0], sizes: [%size], strides: [1] : ..
//!   scf.yield %cast : memref<?xf32>
//! }
//! ```
//!
//! 同上游的部分转换：只改 `realloc`，不折叠、不删死代码；静态的大小建成 `arith.constant`。

use mlirformat::Shaped;
use crate::consts::CtxBuild;
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Dim, OpId, Ty, TypeData, ValueId};
use mlirformat::dialects::{arith, memref, scf};
use mlircontext::{At, StaticSingleAssignment};

use crate::behaviors::ViewTypes;
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// `memref.realloc` → `scf.if` + 分配 / 拷贝
pub struct ExpandRealloc {
    emit_deallocs: bool,
    behaviors: Behaviors,
}

impl Default for ExpandRealloc {
    fn default() -> Self {
        Self::new(true)
    }
}

impl ExpandRealloc {
    /// `emit_deallocs`：新分配后释放旧缓冲区（`emit-deallocs`）
    pub fn new(emit_deallocs: bool) -> Self {
        Self { emit_deallocs, behaviors: Behaviors::upstream() }
    }
}

impl Pass for ExpandRealloc {
    fn name(&self) -> &str {
        "expand-realloc"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let work: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<memref::ReallocOp>()).collect();
        for op in work {
            let Some(r) = ssa.op(op).get::<memref::ReallocOp>() else { continue };
            let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
            Expansion { rw: &mut rw, op, emit_deallocs: self.emit_deallocs }.expand(&r).map_err(|m| PassError::new(self.name(), m).at(op))?;
        }
        Ok(())
    }
}

/// 展开一个 `realloc`
struct Expansion<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    op: OpId,
    emit_deallocs: bool,
}

impl Expansion<'_, '_, '_> {
    fn constant(&mut self, n: i64, at: At) -> ValueId {
        let ctx = self.rw.ctx();
        let c = self.rw.create_at(&arith::Constant { value: ctx.integer(i128::from(n), Ty::INDEX), result: Ty::INDEX, ..Default::default() }, at);
        self.rw.ssa().op(c).results()[0]
    }

    /// op 的唯一结果
    fn result(&self, o: OpId) -> ValueId {
        self.rw.ssa().op(o).results()[0]
    }

    fn expand(&mut self, r: &memref::ReallocOp) -> Result<(), String> {
        let ctx = self.rw.ctx();
        let at = At::Before(self.op);
        let dim0 = |t: Ty| match Shaped::of(t, ctx).and_then(|s| s.shape).and_then(|s| s.first().cloned()) {
            Some(Dim::Static(n)) => Some(Some(n)),
            Some(_) => Some(None),
            None => None,
        };
        let src_ty = self.rw.ssa().value(r.source).ty();
        let (Some(in_size), Some(out_size)) = (dim0(src_ty), dim0(r.result)) else {
            return Err(String::from("'memref.realloc' 的源与结果须是一维 memref"));
        };
        // 旧大小：静态的建常量，动态的取 `memref.dim`
        let curr = match in_size {
            Some(n) => self.constant(n, at),
            None => {
                let zero = self.constant(0, at);
                { let o = self.rw.create_at(&memref::DimOp { source: r.source, index: zero, result: Ty::INDEX, ..Default::default() }, at); self.result(o) }
            }
        };
        let target = match out_size {
            Some(n) => self.constant(n, at),
            None => *r.dynamic_result_size.first().ok_or_else(|| String::from("'memref.realloc' 缺动态大小"))?,
        };
        let cond = { let o = self.rw.create_at(&arith::CmpI { predicate: arith::CmpIPredicate::ult, lhs: curr, rhs: target, result: Ty::I1, ..Default::default() }, at); self.result(o) };
        let results_ty: Vec<Ty> = vec![r.result];
        let iff = self.rw.create_at(&scf::If { condition: cond, results: results_ty, ..Default::default() }, at);
        let regions = self.rw.ssa().op(iff).regions().to_vec();
        let (then_b, else_b) = (self.rw.add_block(regions[0]), self.rw.add_block(regions[1]));
        // 新分配、把旧内容拷进前一段、（释放旧的）
        let t = At::End(then_b);
        let memref_ty = r.result;
        let new = { let o = self.rw.create_at(&memref::AllocOp { dynamic_sizes: r.dynamic_result_size.clone(), alignment: r.alignment.clone(), memref: memref_ty, ..Default::default() }, t); self.result(o) };
        let (sizes, static_size) = match in_size {
            Some(n) => (Vec::new(), n),
            None => (alloc::vec![curr], i64::MIN),
        };
        let sub_ty = ViewTypes::subview(ctx, r.result, &[0], &[static_size], &[1], &[static_size]).ok_or_else(|| String::from("'memref.realloc' 的结果不是恒等布局"))?;
        let sub = { let o = self.rw.create_at(
            &memref::SubViewOp {
                source: new,
                sizes,
                static_offsets: ctx.dense_i64(&[0]),
                static_sizes: ctx.dense_i64(&[static_size]),
                static_strides: ctx.dense_i64(&[1]),
                result: sub_ty,
                ..Default::default()
            },
            t,
        ); self.result(o) };
        self.rw.create_at(&memref::CopyOp { source: r.source, target: sub, ..Default::default() }, t);
        if self.emit_deallocs {
            self.rw.create_at(&memref::DeallocOp { memref: r.source, ..Default::default() }, t);
        }
        self.rw.create_at(&scf::YieldOp { results: alloc::vec![new], ..Default::default() }, t);
        // 够大：按新大小重新解释
        let e = At::End(else_b);
        let (sizes, static_size) = match out_size {
            Some(n) => (Vec::new(), n),
            None => (alloc::vec![target], i64::MIN),
        };
        let cast = { let o = self.rw.create_at(
            &memref::ReinterpretCastOp {
                source: r.source,
                sizes,
                static_offsets: ctx.dense_i64(&[0]),
                static_sizes: ctx.dense_i64(&[static_size]),
                static_strides: ctx.dense_i64(&[1]),
                result: r.result.clone(),
                ..Default::default()
            },
            e,
        ); self.result(o) };
        self.rw.create_at(&scf::YieldOp { results: alloc::vec![cast], ..Default::default() }, e);
        let v = self.rw.ssa().op(iff).results()[0];
        self.rw.replace(self.op, &[v]);
        Ok(())
    }
}
