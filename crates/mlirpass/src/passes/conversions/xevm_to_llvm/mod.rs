//! `XevmToLlvm`：xevm 方言 → llvm（MLIR 的 `-convert-xevm-to-llvm`，`XeVMToLLVM/XeVMToLLVM.cpp`）。
//!
//! xevm op 换成对 OpenCL / SPIR-V 设备函数的 `llvm.call`（`spir_funccc`，名字按 Itanium 规则改编）。设备函数声明
//! 插在最近的符号表开头（同上游 `lookupOrCreateFn`），调用照上游带上声明的全部属性（`createDeviceFunctionCall`）。
//!
//! - `launch`：local_id / local_size / group_id / group_count（`get_local_id(j)` 等）与 lane_id、subgroup_id、
//!   subgroup_size（`get_sub_group_*()`）
//! - `mx`：truncf / extf / mma_mx → IGC 内建函数（`__builtin_IB_*`）
//! - `misc`：mma（`intel_sub_group_*_matrix_mad_k*`）、prefetch、memfence（`atomic_work_item_fence`）
//! - `alloca`：地址空间 3 的定长 alloca → `__global_alloca_<n>` 全局
//! - `block1d`：blockload / blockstore → `intel_sub_group_block_{read,write}_u*`
//! - `cache`：缓存控制注解（`llvm.intr.ptr.annotation`）；带 `cache_control` 的 llvm.load/store
//! - `block2d`：blockload2d / blockstore2d / blockprefetch2d → `intel_sub_group_2d_block_*`

mod alloca;
mod block1d;
mod block2d;
mod cache;
mod launch;
mod misc;
mod mx;

use mlirformat::Shaped;
use crate::consts::CtxBuild;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, TypeData, Sym, OpId, Ty, ValueId, Context, TypeTrait};
use mlirformat::dialects::{builtin, gpu, llvm};
use mlircontext::{At, StaticSingleAssignment};

use super::{Build, LlvmTypes};
use crate::{Canonicalize, Pass, PassCx, PassError, RuleTable};

/// convert-xevm-to-llvm
#[derive(Default)]
pub struct XevmToLlvm;

impl XevmToLlvm {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for XevmToLlvm {
    fn name(&self) -> &str {
        "convert-xevm-to-llvm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let types = LlvmTypes::new(0).data_layout(ssa, root);
        let ops: Vec<OpId> = ssa.op(root).preorder().collect();
        let mut b = Build::new(ssa, cx.dialects());
        let mut ann = cache::Annotator::default();
        let mut allocas = 0;
        for o in ops {
            let _ = alloca::lower(&mut b, o, &mut allocas) || launch::lower(&mut b, o, &types) || block2d::lower(&mut b, o, &mut ann) || block1d::lower(&mut b, o, &mut ann) || misc::lower(&mut b, o, &mut ann) || mx::lower(&mut b, o) || ann.load_store(&mut b, o);
        }
        // 之后不折叠的贪心改写（上游为 `HandleVectorExtractPattern`）：顺带合并常量、提到入口
        let mut post = Canonicalize::new().top_down(false).fold(false);
        *post.rules_mut() = RuleTable::new();
        post.run(cx, ssa, root, exec)
    }
}

/// 类型的 Itanium 改编（同上游 `getTypeMangling`）
fn type_mangling(ctx: &Context, t: Ty, unsigned: bool) -> String {
    match ctx.ty_data(t) {
        TypeData::Float(mlircontext::FloatKind::F16) => String::from("Dh"),
        TypeData::Float(mlircontext::FloatKind::F32) => String::from("f"),
        TypeData::Float(mlircontext::FloatKind::F64) => String::from("d"),
        TypeData::Integer { width, .. } => String::from(match (width, unsigned) {
            (8, false) => "c",
            (8, true) => "h",
            (16, false) => "s",
            (16, true) => "t",
            (32, false) => "i",
            (32, true) => "j",
            (64, false) => "l",
            _ => "m",
        }),
        _ => match Shaped::of(t, ctx).and_then(|s| s.shape) {
            Some(&[mlircontext::Dim::Static(n)]) => format!("Dv{n}_{}", type_mangling(ctx, ctx.elem(t), unsigned)),
            _ => String::new(),
        },
    }
}

/// 函数名改编（同上游 `mangle`）：非标量类型第二次出现写成替换 `S_` / `S<n>_`
fn mangle(ctx: &Context, base: &str, types: &[Ty], unsigned: &[bool]) -> String {
    let mut s = format!("_Z{}{base}", base.len());
    let mut subs: Vec<String> = Vec::new();
    for (i, t) in types.iter().enumerate() {
        let key = t.to_string();
        if let Some(k) = subs.iter().position(|x| *x == key) {
            s.push('S');
            if k > 0 {
                s.push_str(&format!("{}", k - 1));
            }
            s.push('_');
        } else {
            if !matches!(ctx.ty_data(*t), TypeData::Integer { .. } | TypeData::Float(_)) {
                subs.push(key);
            }
            s.push_str(&type_mangling(ctx, *t, unsigned.get(i).copied().unwrap_or(false)));
        }
    }
    s
}

/// 设备函数声明的属性（同上游 `LLVMFuncAttributeOptions`）
#[derive(Clone, Default)]
struct FuncAttrs {
    convergent: bool,
    no_unwind: bool,
    will_return: bool,
    /// 不读写任何内存（`memory_effects` 全为 none）
    no_mem: bool,
    /// 其他 `memory_effects`
    mem: Option<Attr>,
}

fn ext(ctx: &Context, name: &str, body: &str) -> Attr {
    crate::consts::raw_attr(ctx, &name, &body)
}

fn no_mem_effects(ctx: &Context) -> Attr {
    ext(ctx, "llvm.memory_effects", "<other = none, argMem = none, inaccessibleMem = none, errnoMem = none, targetMem0 = none, targetMem1 = none>")
}

/// `op` 最近的符号表（module / gpu.module）的顶层块
fn table_block(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<mlircontext::BlockId> {
    let t = ssa.op(op).ancestors().find(|&p| ssa.op(p).is::<builtin::ModuleOp>() || ssa.op(p).is::<gpu::GPUModuleOp>())?;
    let &r = ssa.op(t).regions().first()?;
    ssa.region(r).blocks().first().copied()
}

/// 调用设备函数 `name`（同上游 `createDeviceFunctionCall`）：没有声明就在符号表开头声明，调用带上声明的属性；
/// `param_attrs` 是（参数下标，属性名）的单元属性；`call_mem` 为真时调用另带全 none 的 `memory_effects`
#[allow(clippy::too_many_arguments)]
fn device_call(b: &mut Build<'_, '_>, op: OpId, name: &str, ret: Option<Ty>, arg_tys: &[Ty], args: Vec<ValueId>, param_attrs: &[(usize, &str)], fa: FuncAttrs, call_mem: bool) -> Option<OpId> {
    let ctx = &b.ssa.ctx().clone();
    let top = table_block(b.ssa, op)?;
    let fty = llvm::LlvmFunc { inputs: arg_tys.to_vec(), result: ret.clone(), variadic: false }.to_type(ctx);
    let arg_attrs = (!param_attrs.is_empty()).then(|| {
        let dicts: Vec<Attr> = (0..arg_tys.len())
            .map(|i| AttrData::Dict(param_attrs.iter().filter(|(k, _)| *k == i).map(|(_, n)| (ctx.sym(&*n), Attr::UNIT)).collect()))
            .collect();
        AttrData::Array(dicts.into())
    });
    let exists = b.ssa.block(top).ops().filter_map(|o| b.ssa.op(o).get::<llvm::LLVMFuncOp>()).any(|f| matches!(ctx.attr_data(f.sym_name), AttrData::Str { text: lit, .. } if *lit == *name));
    if !exists {
        let f = llvm::LLVMFuncOp {
            sym_name: ctx.str_attr(&name),
            function_type: ctx.attr(AttrData::Type(ctx.ty(fty.clone()))),
            c_conv: Some(ext(ctx, "llvm.cconv", "<spir_funccc>")),
            convergent: fa.convergent,
            no_unwind: fa.no_unwind,
            will_return: fa.will_return,
            memory_effects: fa.mem.clone().or_else(|| fa.no_mem.then(no_mem_effects)),
            arg_attrs: arg_attrs.clone(),
            ..Default::default()
        };
        b.op(&f, At::Start(top));
    }
    let c = llvm::CallOp {
        callee: Some(ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym(&name)]).into()))),
        callee_operands: args,
        c_conv: Some(ext(ctx, "llvm.cconv", "<spir_funccc>")),
        convergent: fa.convergent,
        no_unwind: fa.no_unwind,
        will_return: fa.will_return,
        memory_effects: fa.mem.clone().or_else(|| (fa.no_mem || call_mem).then(no_mem_effects)),
        arg_attrs,
        result: ret.iter().map(|t| t).copied().collect(),
        ..Default::default()
    };
    let call = b.op(&c, At::Before(op));
    // 声明自己的属性也照抄到调用上（上游 `callOp->setAttrs(funcOp->getAttrs())`）
    let extra = [
        ("function_type", AttrData::Type(ctx.ty(fty))),
        ("linkage", ext(ctx, "llvm.linkage", "<external>")),
        ("sym_name", ctx.str_attr(&name)),
        ("visibility_", ctx.attr(AttrData::int(0.into(), Some(Ty::I64)))),
    ];
    b.ssa.op_mut(call).edit(|o, ctx| o.extend_attrs(ctx, extra.into_iter().map(|(n, v)| (ctx.sym(&n), v))));
    Some(call)
}
