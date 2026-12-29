//! `GpuToLlvm`：主机侧的 gpu 运行时 op → `mgpu*` 运行时调用（MLIR 的 `-gpu-to-llvm`，
//! `GPUCommon/GPUToLLVMConversion.cpp`）。
//!
//! 先按 `convert-to-llvm` 把各方言转成 llvm（主机函数可用 bare-ptr 约定），再改写 gpu op：
//! `gpu.wait`（流 / 事件的同步与创建）、`alloc` / `dealloc`、`memcpy` / `memset`、`set_default_device`，
//! 以及把 `gpu.launch_func` 的实参换成 llvm 值（memref 展开成描述符各字段或 bare 指针，异步依赖换成流）。
//! `!gpu.async.token` 换成流 / 事件指针 `!llvm.ptr`；`gpu.module` 里面不动。运行时函数在模块末尾按首次使用的先后声明。

use crate::consts::CtxBuild;
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, BlockId, OpId, Sym, Ty, TypeData, ValueId};
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlirformat::dialects::{builtin, gpu, llvm};
use mlircontext::{At, StaticSingleAssignment};

use super::memref_to_llvm::{Desc, Layout};
use super::{positions, Build, ConvertToLlvm, LlvmTypes};
use crate::{Canonicalize, Pass, PassCx, PassError, RuleTable};

/// gpu-to-llvm
#[derive(Default)]
pub struct GpuToLlvm {
    types: LlvmTypes,
    /// 主机函数用 bare-ptr 约定（`use-bare-pointers-for-host`）
    host_bare: bool,
    /// kernel 实参用 bare 指针（`use-bare-pointers-for-kernels`）
    kernel_bare: bool,
    /// kernel 实参后面各跟一个字节数（`intersperse-sizes-for-kernels`）
    intersperse: bool,
}

impl GpuToLlvm {
    pub fn new(types: LlvmTypes) -> Self {
        Self { types, ..Self::default() }
    }

    pub fn host_bare_ptr(mut self, on: bool) -> Self {
        self.host_bare = on;
        self
    }

    pub fn kernel_bare_ptr(mut self, on: bool) -> Self {
        self.kernel_bare = on;
        self
    }

    pub fn intersperse_sizes(mut self, on: bool) -> Self {
        self.intersperse = on;
        self
    }
}

impl Pass for GpuToLlvm {
    fn name(&self) -> &str {
        "gpu-to-llvm"
    }

    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        // 同上游先跑的一轮贪婪改写（向量 transfer / from_elements 的展开）：驱动顺带折叠各 op（如全真掩码的 vector.mask）
        let mut pre = Canonicalize::new().top_down(true);
        let mut rules = RuleTable::new();
        crate::behaviors::register_mask_folds(&mut rules);
        *pre.rules_mut() = rules;
        pre.run(cx, ssa, root, exec)?;
        ConvertToLlvm::new(self.types).bare_ptr_call_conv(self.host_bare).run(cx, ssa, root, exec)?;
        let t = self.types.data_layout(ssa, root);
        let ops: Vec<OpId> = ssa
            .op(root)
            .preorder()
            .filter(|&o| ssa.op(o).name().starts_with("gpu.") && !ssa.op(o).ancestors().any(|p| ssa.op(p).is::<gpu::GPUModuleOp>()))
            .collect();
        let mut b = Build::new(ssa, cx.dialects());
        let g = Lower { t, kernel_bare: self.kernel_bare, intersperse: self.intersperse };
        for o in ops {
            if b.ssa.op(o).exists() {
                g.lower(&mut b, o);
            }
        }
        // 改写后没人用的类型转换
        let casts: Vec<OpId> = b.ssa.op(root).preorder().filter(|&o| b.ssa.op(o).is::<UnrealizedConversionCast>()).collect();
        for &o in casts.iter().rev() {
            if b.ssa.op(o).exists() && b.ssa.op(o).results().iter().all(|&r| !b.ssa.value(r).has_uses()) {
                b.ssa.op_mut(o).erase();
            }
        }
        Ok(())
    }
}

const STREAM_CREATE: &str = "mgpuStreamCreate";

struct Lower {
    t: LlvmTypes,
    kernel_bare: bool,
    intersperse: bool,
}

/// `op` 所在模块的顶层块
fn module_block(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<BlockId> {
    let m = ssa.op(op).ancestors().find(|&p| ssa.op(p).is::<builtin::ModuleOp>())?;
    let &r = ssa.op(m).regions().first()?;
    ssa.region(r).blocks().first().copied()
}

impl Lower {
    fn lower(&self, b: &mut Build<'_, '_>, o: OpId) {
        let _ = self.wait(b, o).or_else(|| self.alloc(b, o)).or_else(|| self.dealloc(b, o)).or_else(|| self.memcpy(b, o)).or_else(|| self.memset(b, o)).or_else(|| self.launch(b, o)).or_else(|| self.set_device(b, o));
    }

    /// 调用运行时函数 `name`（模块里没有就在末尾声明）
    fn call(&self, b: &mut Build<'_, '_>, op: OpId, at: At, name: &str, ret: Option<Ty>, arg_tys: &[Ty], args: Vec<ValueId>) -> Option<ValueId> {
        let ctx = &b.ssa.ctx().clone();
        let top = module_block(b.ssa, op)?;
        let exists = b.ssa.block(top).ops().filter_map(|f| b.ssa.op(f).get::<llvm::LLVMFuncOp>()).any(|f| matches!(ctx.attr_data(f.sym_name), AttrData::Str { text: lit, .. } if *lit == *name));
        if !exists {
            let fty = self.t.func_type(ctx, arg_tys, ret.as_slice());
            b.op(&llvm::LLVMFuncOp { sym_name: ctx.str_attr(&name), function_type: ctx.attr(AttrData::Type(fty)), ..Default::default() }, At::End(top));
        }
        let h_result = ret.iter().map(|t| t).copied().collect();
        let c = b.op(
            &llvm::CallOp {
                callee: Some(ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym(&name)]).into()))),
                callee_operands: args,
                op_bundle_sizes: ctx.dense_array::<usize>(32, &[]),
                result: h_result,
                ..Default::default()
            },
            at,
        );
        b.ssa.op(c).results().first().copied()
    }

    fn ptr_call(&self, b: &mut Build<'_, '_>, op: OpId, at: At, name: &str, args: Vec<ValueId>) -> Option<ValueId> {
        let ctx = &b.ssa.ctx().clone();
        let p = self.t.ptr(ctx);
        let tys = alloc::vec![p.clone(); args.len()];
        self.call(b, op, at, name, Some(p), &tys, args)
    }

    fn void_call(&self, b: &mut Build<'_, '_>, op: OpId, at: At, name: &str, args: Vec<ValueId>) {
        let ctx = &b.ssa.ctx().clone();
        let tys = alloc::vec![self.t.ptr(ctx); args.len()];
        self.call(b, op, at, name, None, &tys, args);
    }

    /// 由 `mgpuStreamCreate` 建的流
    fn is_stream(b: &Build<'_, '_>, v: ValueId) -> bool {
        let ctx = &b.ssa.ctx().clone();
        b.ssa.value(v).defining_op().and_then(|d| b.ssa.op(d).get::<llvm::CallOp>()).is_some_and(|c| matches!(c.callee.map(|x| ctx.attr_data(x)), Some(AttrData::SymbolRef(p)) if p.len() == 1 && p[0] == *STREAM_CREATE))
    }

    /// 除第一个以外的依赖都换成事件，让 `stream` 等它们（同上游多依赖的处理）
    fn wait_events(&self, b: &mut Build<'_, '_>, op: OpId, at: At, stream: Option<ValueId>, deps: &[ValueId]) -> Vec<ValueId> {
        let mut events = Vec::new();
        for &d in deps {
            if !Self::is_stream(b, d) {
                events.push(d);
                continue;
            }
            let def = b.ssa.value(d).defining_op().expect("流由调用定义");
            let e = self.ptr_call(b, op, At::After(def), "mgpuEventCreate", Vec::new()).expect("有结果");
            let e_def = b.ssa.value(e).defining_op().expect("事件由调用定义");
            self.void_call(b, op, At::After(e_def), "mgpuEventRecord", alloc::vec![e, d]);
            events.push(e);
        }
        let _ = stream;
        let _ = at;
        events
    }

    fn wait(&self, b: &mut Build<'_, '_>, o: OpId) -> Option<()> {
        let r = b.ssa.op(o).get::<gpu::WaitOp>()?;
        let at = At::Before(o);
        if r.async_token.is_none() {
            for &d in &r.async_dependencies {
                if Self::is_stream(b, d) {
                    self.void_call(b, o, at, "mgpuStreamSynchronize", alloc::vec![d]);
                    self.void_call(b, o, at, "mgpuStreamDestroy", alloc::vec![d]);
                } else {
                    self.void_call(b, o, at, "mgpuEventSynchronize", alloc::vec![d]);
                    self.void_call(b, o, at, "mgpuEventDestroy", alloc::vec![d]);
                }
            }
            b.ssa.op_mut(o).erase();
            return Some(());
        }
        let events = self.wait_events(b, o, at, None, &r.async_dependencies);
        let stream = self.ptr_call(b, o, at, STREAM_CREATE, Vec::new())?;
        for &e in &events {
            self.void_call(b, o, at, "mgpuStreamWaitEvent", alloc::vec![stream, e]);
        }
        for &e in &events {
            self.void_call(b, o, at, "mgpuEventDestroy", alloc::vec![e]);
        }
        b.ssa.op_mut(o).replace(&[stream]);
        Some(())
    }

    fn zero(&self, b: &mut Build<'_, '_>, at: At, ty: Ty) -> ValueId {
        b.value(&llvm::ZeroOp { res: ty, ..Default::default() }, at)
    }

    fn alloc(&self, b: &mut Build<'_, '_>, o: OpId) -> Option<()> {
        let ctx = &b.ssa.ctx().clone();
        let r = b.ssa.op(o).get::<gpu::AllocOp>()?;
        let t = self.t;
        let lay = Layout::of(ctx, &t, r.memref).filter(|l| l.identity)?;
        if (r.host_shared && !r.async_token.is_none()) || r.async_dependencies.len() > 1 {
            return Some(());
        }
        let at = At::Before(o);
        let (sizes, strides, bytes) = {
            let mut d = Desc::new(b, t, at);
            let (sizes, strides, total) = d.shape(ctx, &lay, &r.dynamic_sizes);
            let bytes = d.bytes(ctx, total, lay.elem);
            (sizes, strides, bytes)
        };
        let null = self.zero(b, at, t.ptr(ctx));
        let stream = r.async_dependencies.first().copied().unwrap_or(null);
        let h_res = mlircontext::Ty::I8;
        let shared = b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(i64::from(r.host_shared).into(), Some(Ty::I8))), res: h_res, ..Default::default() }, at);
        let mut p = self.call(b, o, at, "mgpuMemAlloc", Some(t.ptr(ctx)), &[t.index(ctx), t.ptr(ctx), Ty::I8], alloc::vec![bytes, stream, shared])?;
        if lay.space != 0 {
            p = b.value(&llvm::AddrSpaceCastOp { arg: p, res: lay.ptr, ..Default::default() }, at);
        }
        let desc = Desc::new(b, t, at).build_with(ctx, lay.sizes.len(), lay.space, p, p, None, &sizes, &strides);
        let memref = r.memref.clone();
        let m = b.cast_to(desc, memref, at);
        if r.async_token.is_none() {
            b.ssa.op_mut(o).replace(&[m]);
        } else {
            b.ssa.op_mut(o).replace(&[m, stream]);
        }
        Some(())
    }

    /// memref 值的描述符与布局
    fn desc(&self, b: &mut Build<'_, '_>, m: ValueId, at: At) -> Option<(ValueId, Layout)> {
        let ctx = &b.ssa.ctx().clone();
        let ty = b.ty(m);
        let lay = Layout::of(ctx, &self.t, ty)?;
        let to = self.t.descriptor_in(ctx, lay.sizes.len(), lay.space);
        Some((b.cast_to(m, to, at), lay))
    }

    fn dealloc(&self, b: &mut Build<'_, '_>, o: OpId) -> Option<()> {
        let ctx = &b.ssa.ctx().clone();
        let r = b.ssa.op(o).get::<gpu::DeallocOp>()?;
        if r.async_dependencies.len() > 1 {
            return Some(());
        }
        let at = At::Before(o);
        let (d, lay) = self.desc(b, r.memref, at)?;
        let p = Desc::new(b, self.t, at).get(ctx, d, &[0], lay.ptr.clone());
        let null = self.zero(b, at, self.t.ptr(ctx));
        let stream = r.async_dependencies.first().copied().unwrap_or(null);
        self.void_call(b, o, at, "mgpuMemFree", alloc::vec![p, stream]);
        if r.async_token.is_none() {
            b.ssa.op_mut(o).erase();
        } else {
            b.ssa.op_mut(o).replace(&[stream]);
        }
        Some(())
    }

    /// 元素个数（同上游 `getNumElements`：静态形状为常量，否则各维大小相乘）
    fn num_elements(&self, b: &mut Build<'_, '_>, d: ValueId, lay: &Layout, at: At) -> ValueId {
        let ctx = &b.ssa.ctx().clone();
        let mut x = Desc::new(b, self.t, at);
        if let Some(n) = lay.sizes.iter().copied().collect::<Option<Vec<i64>>>() {
            return x.int(ctx, n.iter().product());
        }
        let mut acc: Option<ValueId> = None;
        for (i, s) in lay.sizes.iter().enumerate() {
            let v = match s {
                Some(n) => x.int(ctx, *n),
                None => x.get(ctx, d, &[3, i as i64], self.t.index(ctx)),
            };
            acc = Some(match acc {
                None => v,
                Some(a) => x.mul(ctx, a, v),
            });
        }
        acc.unwrap_or_else(|| x.int(ctx, 1))
    }

    /// 对齐指针，不在 0 号地址空间时转过去
    fn aligned_generic(&self, b: &mut Build<'_, '_>, d: ValueId, lay: &Layout, at: At) -> ValueId {
        let ctx = &b.ssa.ctx().clone();
        let p = Desc::new(b, self.t, at).get(ctx, d, &[1], lay.ptr.clone());
        if lay.space == 0 {
            return p;
        }
        b.value(&llvm::AddrSpaceCastOp { arg: p, res: self.t.ptr(ctx), ..Default::default() }, at)
    }

    fn memcpy(&self, b: &mut Build<'_, '_>, o: OpId) -> Option<()> {
        let ctx = &b.ssa.ctx().clone();
        let r = b.ssa.op(o).get::<gpu::MemcpyOp>()?;
        if r.async_dependencies.len() != 1 || r.async_token.is_none() {
            return Some(());
        }
        let at = At::Before(o);
        let (sd, sl) = self.desc(b, r.src, at)?;
        let (dd, dl) = self.desc(b, r.dst, at)?;
        if !sl.identity {
            return Some(());
        }
        let n = self.num_elements(b, sd, &sl, at);
        let null = self.zero(b, at, sl.ptr.clone());
        let g = Desc::new(b, self.t, at).gep(ctx, null, n, sl.elem);
        let h_res = self.t.index(ctx);
        let bytes = b.value(&llvm::PtrToIntOp { arg: g, res: h_res, ..Default::default() }, at);
        let src = self.aligned_generic(b, sd, &sl, at);
        let dst = self.aligned_generic(b, dd, &dl, at);
        let stream = r.async_dependencies[0];
        let t = self.t;
        self.call(b, o, at, "mgpuMemcpy", None, &[t.ptr(ctx), t.ptr(ctx), t.index(ctx), t.ptr(ctx)], alloc::vec![dst, src, bytes, stream]);
        b.ssa.op_mut(o).replace(&[stream]);
        Some(())
    }

    fn memset(&self, b: &mut Build<'_, '_>, o: OpId) -> Option<()> {
        let ctx = &b.ssa.ctx().clone();
        let r = b.ssa.op(o).get::<gpu::MemsetOp>()?;
        if r.async_dependencies.len() != 1 || r.async_token.is_none() {
            return Some(());
        }
        let at = At::Before(o);
        let vt = b.ty(r.value);
        let w = ctx.bit_width(vt)?;
        if w != 16 && w != 32 {
            return Some(());
        }
        let (dd, dl) = self.desc(b, r.dst, at)?;
        if !dl.identity {
            return Some(());
        }
        let n = self.num_elements(b, dd, &dl, at);
        let it = ctx.int(w);
        let h_res = it;
        let v = b.value(&llvm::BitcastOp { arg: r.value, res: h_res, ..Default::default() }, at);
        let dst = self.aligned_generic(b, dd, &dl, at);
        let stream = r.async_dependencies[0];
        let t = self.t;
        let name = if w == 32 { "mgpuMemset32" } else { "mgpuMemset16" };
        self.call(b, o, at, name, None, &[t.ptr(ctx), it, t.index(ctx), t.ptr(ctx)], alloc::vec![dst, v, n, stream]);
        b.ssa.op_mut(o).replace(&[stream]);
        Some(())
    }

    fn set_device(&self, b: &mut Build<'_, '_>, o: OpId) -> Option<()> {
        let r = b.ssa.op(o).get::<gpu::SetDefaultDeviceOp>()?;
        self.call(b, o, At::Before(o), "mgpuSetDefaultDevice", None, &[Ty::I32], alloc::vec![r.dev_index]);
        b.ssa.op_mut(o).erase();
        Some(())
    }

    fn launch(&self, b: &mut Build<'_, '_>, o: OpId) -> Option<()> {
        let ctx = &b.ssa.ctx().clone();
        let r = b.ssa.op(o).get::<gpu::LaunchFunc>()?;
        let t = self.t;
        if r.async_token.is_none() && !r.async_dependencies.is_empty() {
            return Some(());
        }
        let at = At::Before(o);
        let stream = match r.async_dependencies.split_first() {
            Some((&first, rest)) => {
                if !rest.is_empty() {
                    let events = self.wait_events(b, o, at, Some(first), rest);
                    for &e in &events {
                        self.void_call(b, o, at, "mgpuStreamWaitEvent", alloc::vec![first, e]);
                    }
                    for &e in &events {
                        self.void_call(b, o, at, "mgpuEventDestroy", alloc::vec![e]);
                    }
                }
                Some(first)
            }
            None if !r.async_token.is_none() => self.ptr_call(b, o, at, STREAM_CREATE, Vec::new()),
            None => None,
        };
        let mut args = Vec::new();
        for &v in &r.kernel_operands {
            let ty = b.ty(v);
            if t.is_unranked_memref(ctx, ty) {
                if self.kernel_bare {
                    return Some(());
                }
                let u = b.cast_to(v, t.unranked_descriptor(), at);
                let mut x = Desc::new(b, t, at);
                args.push(x.get(ctx, u, &[0], t.index(ctx)));
                args.push(x.get(ctx, u, &[1], t.ptr(ctx)));
            } else if let Some(rank) = t.memref_rank(ctx, ty) {
                let space = t.memref_space(ctx, ty).unwrap_or(0);
                let d = b.cast_to(v, t.descriptor_in(ctx, rank, space), at);
                if self.kernel_bare {
                    args.push(Desc::new(b, t, at).get(ctx, d, &[1], t.ptr_in(ctx, space)));
                    continue;
                }
                for (k, ft) in t.descriptor_fields_in(ctx, rank, space).into_iter().enumerate() {
                    args.push(b.value(&llvm::ExtractValueOp { container: d, position: positions(ctx, &LlvmTypes::descriptor_field_pos(k, rank)), res: ft, ..Default::default() }, at));
                }
            } else {
                let ct = t.convert(ctx, ty);
                args.push(b.cast_to(v, ct, at));
            }
        }
        if self.intersperse {
            if args.len() != r.kernel_operands.len() {
                return Some(());
            }
            let mut with = Vec::with_capacity(args.len() * 2);
            for (&a, &v) in args.iter().zip(&r.kernel_operands) {
                let ty = b.ty(v);
                let lay = Layout::of(ctx, &t, ty)?;
                let n: i64 = lay.sizes.iter().copied().collect::<Option<Vec<i64>>>()?.iter().product();
                let bits = i64::from(ctx.bit_width(lay.elem)?);
                if bits % 8 != 0 {
                    return Some(());
                }
                with.push(a);
                with.push(Desc::new(b, t, at).int(ctx, bits / 8 * n));
            }
            args = with;
        }
        let idx = t.index(ctx);
        let cv = |b: &mut Build<'_, '_>, v: ValueId| b.cast_to(v, idx, at);
        let n = gpu::LaunchFunc {
            grid_size_x: cv(b, r.grid_size_x),
            grid_size_y: cv(b, r.grid_size_y),
            grid_size_z: cv(b, r.grid_size_z),
            block_size_x: cv(b, r.block_size_x),
            block_size_y: cv(b, r.block_size_y),
            block_size_z: cv(b, r.block_size_z),
            cluster_size_x: r.cluster_size_x.iter().map(|&v| cv(b, v)).collect(),
            cluster_size_y: r.cluster_size_y.iter().map(|&v| cv(b, v)).collect(),
            cluster_size_z: r.cluster_size_z.iter().map(|&v| cv(b, v)).collect(),
            dynamic_shared_memory_size: r.dynamic_shared_memory_size.clone(),
            kernel_operands: args,
            async_object: stream.into_iter().collect(),
            kernel: r.kernel.clone(),
            cooperative: r.cooperative,
            ..Default::default()
        };
        b.op(&n, at);
        match stream {
            Some(s) if !r.async_token.is_none() => b.ssa.op_mut(o).replace(&[s]),
            _ => b.ssa.op_mut(o).erase(),
        }
        Some(())
    }
}
