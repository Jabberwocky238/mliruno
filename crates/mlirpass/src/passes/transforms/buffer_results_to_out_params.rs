//! `BufferResultsToOutParams`：函数返回的 memref 改成调用方传入的出参（MLIR 的 `-buffer-results-to-out-params`，
//! `BufferResultsToOutParams.cpp`）。
//!
//! - 只改模块顶层有函数体、非公开（`modify-public-functions` 时也改公开）的 `func.func`：memref 返回值挪到参数末尾，
//!   返回处把值 `memref.copy` 进出参；`hoist-static-allocs` / `hoist-dynamic-allocs` 时，返回的值若是函数里新分配的，
//!   直接改用出参、删掉分配（动态形状要求大小都是函数参数）。
//! - 调用处为每个出参新分配（恒等布局；原类型是全动态布局时再 `memref.cast`），新建不返回 memref 的 `func.call`。
//! - memref 返回值的布局只能是恒等或全动态。

use crate::consts::{CtxBuild, Signature};
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{Attr, AttrData, Dim, TypeData, Sym, OpId, Ty, ValueId, Context, AttrTrait};
use mlirformat::{Shaped, AffineMap};
use mlirformat::dialects::{func, memref};
use mlircontext::{Def, StaticSingleAssignment};
use mlirformat::SymbolVisibility;

use crate::{BufferAnalysis, Behaviors, LayoutMap, Pass, PassCx, PassError, Rewriter};

/// 把 memref 返回值改成出参
pub struct BufferResultsToOutParams {
    /// 出参带 `bufferize.result` 参数属性
    pub add_result_attribute: bool,
    /// 返回的静态形状新分配直接换成出参
    pub hoist_static_allocs: bool,
    /// 返回的动态形状新分配直接换成出参
    pub hoist_dynamic_allocs: bool,
    /// 也改公开函数
    pub modify_public_functions: bool,
    behaviors: Behaviors,
}

impl Default for BufferResultsToOutParams {
    fn default() -> Self {
        Self { add_result_attribute: false, hoist_static_allocs: false, hoist_dynamic_allocs: false, modify_public_functions: false, behaviors: Behaviors::upstream() }
    }
}

impl<E: Executor + Sync> Pass<E> for BufferResultsToOutParams {
    fn name(&self) -> &str {
        "buffer-results-to-out-params"
    }

    fn anchor(&self) -> Option<&str> {
        Some("builtin.module")
    }

    fn run(&self, (_, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        OutParams { pass: self, rw: &mut rw, sizes: BTreeMap::new() }.run(ctx, op).map_err(|(o, m)| PassError::new(Pass::<E>::name(self), m).at(o))
    }
}

/// 一次改写；`sizes`：函数 → 各个上提的动态分配用到的（函数参数）大小
struct OutParams<'p, 'r, 's, 'a> {
    pass: &'p BufferResultsToOutParams,
    rw: &'r mut Rewriter<'s, 'a>,
    sizes: BTreeMap<OpId, Vec<Vec<usize>>>,
}

impl<'a> OutParams<'_, '_, '_, 'a> {
    fn ssa(&self) -> &StaticSingleAssignment<'_> {
        self.rw.ssa()
    }

    /// 函数可以改：有函数体，且不是公开的（或允许改公开的）
    fn modifiable(&self, f: &func::FuncOp) -> bool {
        let public = SymbolVisibility::from_word(f.sym_visibility.as_deref()) == SymbolVisibility::Public;
        (!public || self.pass.modify_public_functions) && !self.ssa().region(f.body).blocks().is_empty()
    }

    /// 恒等布局
    fn identity(ctx: &Context, ty: Ty) -> bool {
        let Some(m) = Shaped::memref(ty, ctx) else { return false };
        match m.layout(ctx) {
            None => true,
            Some(l) => AffineMap::of(l, ctx).is_some_and(|m| m.is_identity()) || m.strided(ctx).is_some_and(|s| s.offset == 0 && s.strides.len() <= 1 && s.strides.iter().all(|&x| x == 1)),
        }
    }

    /// 全动态布局：步长、偏移都是 `?`
    fn fully_dynamic(ctx: &Context, ty: Ty) -> bool {
        Shaped::memref(ty, ctx).and_then(|m| m.strided(ctx)).is_some_and(|s| s.offset == Shaped::DYNAMIC && s.strides.iter().all(|&x| x == Shaped::DYNAMIC))
    }

    /// 分配类 op（上游 `AllocationOpInterface`）
    fn is_alloc(&self, o: OpId) -> bool {
        let op = self.ssa().op(o);
        op.is::<memref::AllocOp>() || op.is::<memref::AllocaOp>() || op.is::<memref::ReallocOp>()
    }

    /// 失败时为（出错的 op，原因）
    fn run(&mut self, ctx: &Context, module: OpId) -> Result<(), (OpId, String)> {
        let ssa = self.ssa();
        let mut funcs: Vec<OpId> = Vec::new();
        for &r in ssa.op(module).regions() {
            for &b in ssa.region(r).blocks() {
                funcs.extend(ssa.block(b).ops().filter(|&o| ssa.op(o).is::<func::FuncOp>()));
            }
        }
        let by_name: BTreeMap<String, OpId> = funcs.iter().filter_map(|&f| Some((ssa.op(f).get::<func::FuncOp>()?.sym_name, f))).collect();
        let mut changed = Vec::new();
        for &f in &funcs {
            if self.ssa().op(f).get::<func::FuncOp>().is_some_and(|fo| self.modifiable(&fo)) {
                self.update_func(ctx, f).map_err(|m| (f, m))?;
                changed.push(f);
            }
        }
        let calls: Vec<OpId> = self.ssa().op(module).preorder().filter(|&c| self.ssa().op(c).is::<func::Call>()).collect();
        for c in calls {
            let Some(call) = self.ssa().op(c).get::<func::Call>() else { continue };
            let AttrData::SymbolRef(path) = ctx.attr_data(call.callee) else { continue };
            let name = path.last().map(|n| String::from(ctx.sym_str(*n))).unwrap_or_default();
            let Some(&f) = by_name.get(&name) else { return Err((c, format!("cannot find callee '{name}' in symbol table"))) };
            if changed.contains(&f) {
                self.update_call(ctx, c, &call, f).map_err(|m| (c, m))?;
            }
        }
        Ok(())
    }

    /// 签名：memref 返回值挪成末尾参数；返回处拷进出参或上提分配
    fn update_func(&mut self, ctx: &Context, f: OpId) -> Result<(), String> {
        let Some(mut fo) = self.ssa().op(f).get::<func::FuncOp>() else { return Ok(()) };
        let Some(ft) = Signature::of(ctx, fo.function_type) else { return Ok(()) };
        let mut erased = Vec::new();
        for (i, t) in ft.results.iter().enumerate() {
            if Shaped::memref(*t, ctx).is_none() {
                continue;
            }
            if !Self::identity(ctx, *t) && !Self::fully_dynamic(ctx, *t) {
                return Err(String::from("cannot create out param for result with unsupported layout"));
            }
            erased.push(i);
        }
        let n_in = ft.inputs.len();
        let mut inputs = ft.inputs.clone();
        inputs.extend(erased.iter().map(|&i| ft.results[i].clone()));
        let results: Vec<Ty> = ft.results.iter().enumerate().filter(|(i, _)| !erased.contains(i)).map(|(_, t)| t.clone()).collect();
        fo.function_type = ctx.ty(TypeData::Function { inputs: inputs.clone().into(), results: results.into() });
        // 参数属性：出参取原返回值的属性（可再加 `bufferize.result`）；返回值属性去掉挪走的
        let dict = |a: &Option<Attr>, i: usize| match a.map(|a| ctx.attr_data(a)) {
            Some(AttrData::Array(ds)) => match ds.get(i).map(|d| ctx.attr_data(*d)) {
                Some(AttrData::Dict(d)) => d.to_vec(),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        };
        let mut args: Vec<Vec<(Sym, Attr)>> = (0..n_in).map(|i| dict(&fo.arg_attrs, i)).collect();
        for &i in &erased {
            let mut d = dict(&fo.res_attrs, i);
            if self.pass.add_result_attribute {
                d.push((ctx.sym("bufferize.result"), Attr::UNIT));
            }
            args.push(d);
        }
        let res: Vec<Vec<(Sym, Attr)>> = (0..ft.results.len()).filter(|i| !erased.contains(i)).map(|i| dict(&fo.res_attrs, i)).collect();
        fo.arg_attrs = ctx.dicts(args);
        fo.res_attrs = ctx.dicts(res);
        self.rw.update(f, &fo);
        let Some(&entry) = self.ssa().region(fo.body).blocks().first() else { return Ok(()) };
        let outs: Vec<ValueId> = erased.iter().map(|&i| { let h_ty = ft.results[i]; self.rw.add_arg(entry, h_ty) }).collect();
        let args_now = self.ssa().block(entry).args().to_vec();
        let returns: Vec<OpId> = self.ssa().op(f).preorder().filter(|&o| self.ssa().op(o).is::<func::Return>()).collect();
        for r in returns {
            let operands = self.ssa().op(r).operands().to_vec();
            let (copy, keep): (Vec<ValueId>, Vec<ValueId>) = operands.into_iter().partition(|&v| Shaped::memref(self.ssa().value(v).ty(), ctx).is_some());
            let mut dynamic = Vec::new();
            for (&orig, &out) in copy.iter().zip(&outs) {
                let static_shape = Shaped::of(self.ssa().value(orig).ty(), ctx).and_then(|s| s.shape).is_some_and(|s| s.iter().all(|d| matches!(d, Dim::Static(_))));
                let hoist = (self.pass.hoist_static_allocs && static_shape) || (self.pass.hoist_dynamic_allocs && !static_shape);
                match self.ssa().value(orig).defining_op().filter(|&d| hoist && self.is_alloc(d)) {
                    Some(d) => {
                        if self.pass.hoist_dynamic_allocs && !static_shape {
                            // 分配用到的大小都是函数参数时记下参数序号（上游 `getDynamicSize`）
                            let mut sizes = Vec::new();
                            for &s in self.ssa().op(d).operands() {
                                if self.ssa().value(s).ty() != mlircontext::Ty::INDEX {
                                    continue;
                                }
                                match (self.ssa().value(s).def(), args_now.iter().position(|&a| a == s)) {
                                    (Def::Arg(..), Some(k)) => sizes.push(k),
                                    _ => {
                                        sizes.clear();
                                        break;
                                    }
                                }
                            }
                            dynamic.push(sizes);
                        }
                        self.rw.replace_all_uses(orig, out);
                        self.rw.erase(d);
                    }
                    None => {
                        self.rw.create(&memref::CopyOp { source: orig, target: out, ..Default::default() }, r);
                    }
                }
            }
            self.rw.create(&func::Return { operands: keep, ..Default::default() }, r);
            self.rw.erase(r);
            self.sizes.entry(f).or_insert(dynamic);
        }
        Ok(())
    }

    /// 调用处：为出参分配，新建不返回 memref 的调用
    fn update_call(&mut self, ctx: &Context, c: OpId, call: &func::Call, f: OpId) -> Result<(), String> {
        let olds = self.ssa().op(c).results().to_vec();
        let sizes = self.sizes.get(&f).cloned().unwrap_or_default();
        let mut next_size = 0;
        let mut outs = Vec::new();
        let mut kept = Vec::new();
        for &r in &olds {
            let ty_id = self.ssa().value(r).ty();
            let ty = self.ssa().value(r).ty();
            if Shaped::memref(ty, ctx).is_none() {
                kept.push(r);
                continue;
            }
            let static_shape = Shaped::of(ty, ctx).and_then(|s| s.shape).is_some_and(|s| s.iter().all(|d| matches!(d, Dim::Static(_))));
            let mut dynamic = Vec::new();
            if !static_shape {
                let Some(ks) = sizes.get(next_size).filter(|k| !k.is_empty()) else { return Err(String::from("cannot create out param for dynamically shaped result")) };
                next_size += 1;
                dynamic = ks.iter().map(|&k| call.operands[k]).collect();
            }
            let space = Shaped::of(ty, ctx).and_then(|s| s.memory_space(ctx));
            let alloc_ty = BufferAnalysis::memref_of(ctx, ty, LayoutMap::Identity, space);
            let memref_ty = alloc_ty;
            let mut out = self.rw.create_value(&memref::AllocOp { dynamic_sizes: dynamic, memref: memref_ty, ..Default::default() }, c);
            if !Self::identity(ctx, ty) {
                out = self.rw.create_value(&memref::CastOp { source: out, dest: ty_id, ..Default::default() }, c);
            }
            self.rw.replace_all_uses(r, out);
            outs.push(out);
        }
        let mut operands = call.operands.clone();
        operands.extend(outs);
        let results: Vec<Ty> = kept.iter().map(|&r| self.ssa().value(r).ty()).collect();
        let results_ty: Vec<Ty> = (&results).iter().map(|t| t).copied().collect();
        let new = self.rw.create(&func::Call { callee: call.callee.clone(), operands, results: results_ty, ..Default::default() }, c);
        let news = self.ssa().op(new).results().to_vec();
        for (&o, &n) in kept.iter().zip(&news) {
            self.rw.replace_all_uses(o, n);
        }
        self.rw.erase(c);
        Ok(())
    }
}
