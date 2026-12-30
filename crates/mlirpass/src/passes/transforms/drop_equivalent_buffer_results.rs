//! `DropEquivalentBufferResults`：函数返回的缓冲区就是某个参数（可隔着 `memref.cast`）时，去掉这个返回值，
//! 调用处改用对应的实参（MLIR 的 `-drop-equivalent-buffer-results`，`DropEquivalentBufferResults.cpp`）。
//!
//! - 只看模块顶层有函数体的 `func.func`；公开函数默认不动（`modify-public-functions` 打开时也动）。
//! - 调用处新建不带返回值的 `func.call`，类型不同时给实参加 `memref.cast`。

use crate::consts::{CtxBuild, Signature};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{AttrData, TypeData, OpId, Ty, ValueId, Context};
use mlirformat::dialects::{func, memref};
use mlircontext::StaticSingleAssignment;
use mlirformat::SymbolVisibility;

use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// 去掉与参数等价的缓冲区返回值
pub struct DropEquivalentBufferResults {
    modify_public: bool,
    behaviors: Behaviors,
}

impl Default for DropEquivalentBufferResults {
    fn default() -> Self {
        Self::new(false)
    }
}

impl DropEquivalentBufferResults {
    /// `modify_public`：也改公开函数的签名（`modify-public-functions`）
    pub fn new(modify_public: bool) -> Self {
        Self { modify_public, behaviors: Behaviors::upstream() }
    }
}

impl Pass for DropEquivalentBufferResults {
    fn name(&self) -> &str {
        "drop-equivalent-buffer-results"
    }

    fn anchor(&self) -> Option<&str> {
        Some("builtin.module")
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        Dropping { pass: self, rw: &mut rw }.run(ctx, op);
        Ok(())
    }
}

/// 一次改写
struct Dropping<'p, 'r, 's, 'a> {
    pass: &'p DropEquivalentBufferResults,
    rw: &'r mut Rewriter<'s, 'a>,
}

impl<'a> Dropping<'_, '_, '_, 'a> {
    fn ssa(&self) -> &StaticSingleAssignment<'_> {
        self.rw.ssa()
    }

    /// 函数可以改：有函数体，且不是公开的（或允许改公开的）
    fn modifiable(&self, f: &func::FuncOp) -> bool {
        let public = SymbolVisibility::from_word(f.sym_visibility.as_deref()) == SymbolVisibility::Public;
        (!public || self.pass.modify_public) && !self.ssa().region(f.body).blocks().is_empty()
    }

    /// 剥掉 `memref.cast`
    fn uncast(&self, mut v: ValueId) -> ValueId {
        while let Some(c) = self.ssa().value(v).defining::<memref::CastOp>() {
            v = c.source;
        }
        v
    }

    fn run(&mut self, ctx: &Context, module: OpId) {
        let ssa = self.ssa();
        let mut funcs: Vec<OpId> = Vec::new();
        for &r in ssa.op(module).regions() {
            for &b in ssa.region(r).blocks() {
                funcs.extend(ssa.block(b).ops().filter(|&o| ssa.op(o).is::<func::FuncOp>()));
            }
        }
        let by_name: BTreeMap<String, OpId> = funcs.iter().filter_map(|&f| Some((ssa.op(f).get::<func::FuncOp>()?.sym_name, f))).collect();
        let mut callers: BTreeMap<OpId, Vec<OpId>> = BTreeMap::new();
        for c in ssa.op(module).preorder() {
            let Some(call) = ssa.op(c).get::<func::Call>() else { continue };
            if ssa.op(c).ancestors().find(|&p| ssa.op(p).is::<mlirformat::dialects::builtin::ModuleOp>()) != Some(module) {
                continue;
            }
            let AttrData::SymbolRef(path) = ctx.attr_data(call.callee) else { continue };
            let Some(&f) = path.last().and_then(|n| by_name.get(ctx.sym_str(*n))) else { continue };
            if ssa.op(f).get::<func::FuncOp>().is_some_and(|fo| self.modifiable(&fo)) {
                callers.entry(f).or_default().push(c);
            }
        }
        for f in funcs {
            self.drop_results(ctx, f, callers.remove(&f).unwrap_or_default());
        }
    }

    fn drop_results(&mut self, ctx: &Context, f: OpId, calls: Vec<OpId>) {
        let Some(mut fo) = self.ssa().op(f).get::<func::FuncOp>() else { return };
        if !self.modifiable(&fo) {
            return;
        }
        let blocks = self.ssa().region(fo.body).blocks().to_vec();
        let returns: Vec<OpId> = blocks.iter().filter_map(|&b| self.ssa().block(b).last_op()).filter(|&o| self.ssa().op(o).is::<func::Return>()).collect();
        if returns.is_empty() {
            return;
        }
        let args = self.ssa().block(blocks[0]).args().to_vec();
        let Some(ft) = Signature::of(ctx, fo.function_type) else { return };
        // 返回值下标 → 与之相同的参数下标
        let mut to_arg: BTreeMap<usize, usize> = BTreeMap::new();
        for i in 0..ft.results.len() {
            let found = args.iter().position(|&a| returns.iter().all(|&r| self.uncast(self.ssa().op(r).operands()[i]) == a));
            if let Some(j) = found {
                to_arg.insert(i, j);
            }
        }
        let keep = |i: &usize| !to_arg.contains_key(i);
        let results: Vec<Ty> = ft.results.iter().enumerate().filter(|(i, _)| keep(i)).map(|(_, t)| t.clone()).collect();
        fo.function_type = ctx.ty(TypeData::Function { inputs: ft.inputs.clone().into(), results: results.clone().into() });
        if let Some(AttrData::Array(ds)) = fo.res_attrs.take().map(|x| ctx.attr_data(x)) {
            let ds: Vec<_> = ds.into_iter().enumerate().filter(|(i, _)| keep(i)).map(|(_, d)| if let AttrData::Dict(d) = ctx.attr_data(*d) { d.to_vec() } else { Vec::new() }).collect();
            fo.res_attrs = ctx.dicts(ds);
        }
        self.rw.update(f, &fo);
        for r in returns {
            let Some(ret) = self.ssa().op(r).get::<func::Return>() else { continue };
            let operands = ret.operands.iter().enumerate().filter(|(i, _)| keep(i)).map(|(_, &v)| v).collect();
            self.rw.update(r, &func::Return { operands, ..ret });
        }
        for c in calls {
            let Some(call) = self.ssa().op(c).get::<func::Call>() else { continue };
            let results_ty: Vec<Ty> = (&results).iter().map(|t| t).copied().collect();
            let new = self.rw.create(&func::Call { callee: call.callee.clone(), operands: call.operands.clone(), results: results_ty, ..Default::default() }, c);
            let new_results = self.ssa().op(new).results().to_vec();
            let old_results = self.ssa().op(c).results().to_vec();
            let mut next = new_results.into_iter();
            let mut with = Vec::with_capacity(old_results.len());
            for (i, &old) in old_results.iter().enumerate() {
                let Some(&j) = to_arg.get(&i) else {
                    with.extend(next.next());
                    continue;
                };
                let mut v = call.operands[j];
                let expected_id = self.ssa().value(old).ty();
                let expected = self.ssa().value(old).ty();
                if self.ssa().value(v).ty() != expected {
                    v = self.rw.create_value(&memref::CastOp { source: v, dest: expected_id, ..Default::default() }, c);
                }
                with.push(v);
            }
            self.rw.replace(c, &with);
        }
    }
}
