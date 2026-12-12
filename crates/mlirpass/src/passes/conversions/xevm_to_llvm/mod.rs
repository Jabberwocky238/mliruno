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

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Extended, NamedAttr, OpId, Str, Type, ValueId};
use mlirformat::dialects::{builtin, gpu, llvm};
use mlirformat::{At, Exec, SsaCfg};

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

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, exec: &dyn Exec) -> Result<(), PassError> {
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
fn type_mangling(t: &Type<'_>, unsigned: bool) -> String {
    match t {
        Type::Float(mlircontext::FloatKind::F16) => String::from("Dh"),
        Type::Float(mlircontext::FloatKind::F32) => String::from("f"),
        Type::Float(mlircontext::FloatKind::F64) => String::from("d"),
        Type::Integer { width, .. } => String::from(match (*width, unsigned) {
            (8, false) => "c",
            (8, true) => "h",
            (16, false) => "s",
            (16, true) => "t",
            (32, false) => "i",
            (32, true) => "j",
            (64, false) => "l",
            _ => "m",
        }),
        _ => match t.shape() {
            Some(&[mlircontext::Dim::Static(n)]) => format!("Dv{n}_{}", type_mangling(t.element_type(), unsigned)),
            _ => String::new(),
        },
    }
}

/// 函数名改编（同上游 `mangle`）：非标量类型第二次出现写成替换 `S_` / `S<n>_`
fn mangle(base: &str, types: &[Type<'_>], unsigned: &[bool]) -> String {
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
            if !matches!(t, Type::Integer { .. } | Type::Float(_)) {
                subs.push(key);
            }
            s.push_str(&type_mangling(t, unsigned.get(i).copied().unwrap_or(false)));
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
    mem: Option<Attribute<'static>>,
}

fn ext(name: &str, body: &str) -> Attribute<'static> {
    Attribute::Extended { ext: Box::new(Extended { name: Str::from(String::from(name)), body: Some(Str::from(String::from(body))), params: Vec::new() }), ty: None }
}

fn no_mem_effects() -> Attribute<'static> {
    ext("llvm.memory_effects", "<other = none, argMem = none, inaccessibleMem = none, errnoMem = none, targetMem0 = none, targetMem1 = none>")
}

/// `op` 最近的符号表（module / gpu.module）的顶层块
fn table_block(ssa: &SsaCfg<'_>, op: OpId) -> Option<mlircontext::BlockId> {
    let t = ssa.op(op).ancestors().find(|&p| ssa.op(p).get::<builtin::ModuleOp>().is_some() || ssa.op(p).get::<gpu::GPUModuleOp>().is_some())?;
    let &r = ssa.op(t).regions().first()?;
    ssa.region(r).blocks().first().copied()
}

/// 调用设备函数 `name`（同上游 `createDeviceFunctionCall`）：没有声明就在符号表开头声明，调用带上声明的属性；
/// `param_attrs` 是（参数下标，属性名）的单元属性；`call_mem` 为真时调用另带全 none 的 `memory_effects`
#[allow(clippy::too_many_arguments)]
fn device_call(b: &mut Build<'_, '_>, op: OpId, name: &str, ret: Option<Type<'static>>, arg_tys: &[Type<'static>], args: Vec<ValueId>, param_attrs: &[(usize, &str)], fa: FuncAttrs, call_mem: bool) -> Option<OpId> {
    let top = table_block(b.ssa, op)?;
    // llvm 方言类型里嵌套的 llvm 类型不带 `!llvm.` 前缀
    let inner = |t: &Type<'_>| {
        let s = t.to_string();
        s.strip_prefix("!llvm.").map_or(s.clone(), String::from)
    };
    let ret_s = ret.as_ref().map_or(String::from("void"), inner);
    let fty = mlirformat::Cursor::fixed_type(&format!("!llvm.func<{ret_s} ({})>", arg_tys.iter().map(inner).collect::<Vec<_>>().join(", ")));
    let arg_attrs = (!param_attrs.is_empty()).then(|| {
        let dicts: Vec<Attribute<'static>> = (0..arg_tys.len())
            .map(|i| Attribute::Dict(param_attrs.iter().filter(|(k, _)| *k == i).map(|(_, n)| NamedAttr { name: Str::from(String::from(*n)), value: None }).collect()))
            .collect();
        Attribute::Array(dicts)
    });
    let exists = b.ssa.block(top).ops().filter_map(|o| b.ssa.op(o).get::<llvm::LLVMFuncOp>()).any(|f| matches!(&f.sym_name, Attribute::Str { lit, .. } if **lit == *name));
    if !exists {
        let f = llvm::LLVMFuncOp {
            sym_name: Attribute::Str { lit: Str::from(String::from(name)), ty: None },
            function_type: Attribute::Type(fty.clone()),
            c_conv: Some(ext("llvm.cconv", "<spir_funccc>")),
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
        callee: Some(Attribute::SymbolRef(alloc::vec![Str::from(String::from(name))])),
        callee_operands: args,
        c_conv: Some(ext("llvm.cconv", "<spir_funccc>")),
        convergent: fa.convergent,
        no_unwind: fa.no_unwind,
        will_return: fa.will_return,
        memory_effects: fa.mem.clone().or_else(|| (fa.no_mem || call_mem).then(no_mem_effects)),
        arg_attrs,
        result: ret.into_iter().collect(),
        ..Default::default()
    };
    let call = b.op(&c, At::Before(op));
    // 声明自己的属性也照抄到调用上（上游 `callOp->setAttrs(funcOp->getAttrs())`）
    let extra = [
        ("function_type", Attribute::Type(fty)),
        ("linkage", ext("llvm.linkage", "<external>")),
        ("sym_name", Attribute::Str { lit: Str::from(String::from(name)), ty: None }),
        ("visibility_", Attribute::of_int(0.into(), Type::int(64))),
    ];
    for (n, v) in extra {
        b.ssa.op_mut(call).attrs_mut().push(NamedAttr { name: Str::from(n), value: Some(v) });
    }
    Some(call)
}
