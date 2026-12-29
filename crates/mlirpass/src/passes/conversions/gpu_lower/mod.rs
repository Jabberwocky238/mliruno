//! `gpu.module` 里的 gpu 方言 op 转成厂商方言（rocdl / nvvm）与 llvm，同时把模块里其余各方言一起转到 llvm：
//! [`GpuToRocdl`]（MLIR `-convert-gpu-to-rocdl`，`LowerGpuOpsToROCDLOps.cpp`）与 [`GpuToNvvm`]（`-convert-gpu-to-nvvm`，
//! `LowerGpuOpsToNVVMOps.cpp`）。两者流程相同（[`Lower::module`]），差别在 [`Vendor`]。
//!
//! 每个 `gpu.module`：（rocdl）没有数据布局时补上 AMDGCN 的；`func.func` 要求 C 包装；先转 gpu 方言（本目录的规则），
//! （rocdl）再转 amdgpu，最后按 `allowed-dialects`（缺省为全部支持的方言）转其余方言。
//!
//! - `index`：rocdl 的索引类 op（thread_id、block_id、block_dim、grid_dim、lane_id、subgroup_size）、global_id
//! - `barrier`：rocdl 的 gpu.barrier → 栅栏 + 屏障
//! - `subgroup`：rocdl 的 subgroup_id、subgroup_broadcast、ballot、shuffle
//! - `nvvm`：nvvm 的索引类 op、lane_id、barrier、shuffle、ballot
//! - `wmma`：nvvm 的 subgroup_mma_* → nvvm.wmma.*（含 `!gpu.mma_matrix` 的类型转换）
//! - `shmem`：dynamic_shared_memory → 零长全局
//! - `printf`：gpu.printf（rocdl 按 HIP / OpenCL，nvvm 用 vprintf）
//! - `math`：math → `__ocml_*`（rocdl）/ `__nv_*`（nvvm）调用
//! - `gpu_func`：gpu.func → func.func（附属内存、kernel 属性），func-to-llvm 之后补参数属性

mod all_reduce;
mod barrier;
mod gpu_func;
mod index;
mod math;
mod nvvm;
mod printf;
mod shmem;
mod subgroup;
mod wmma;

use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Sym, OpId};
use mlirformat::dialects::{func, gpu};
use StaticSingleAssignment;

use super::{AmdgpuToRocdl, ConvertToLlvm, Lowering, LlvmTypes, ReconcileUnrealizedCasts};
use crate::{Canonicalize, Chipset, Pass, PassCx, PassError, RuleTable};

/// AMDGCN 的数据布局（同上游 `amdgcnDataLayout`）
const AMDGCN_DATA_LAYOUT: &str = "e-p:64:64-p1:64:64-p2:32:32-p3:32:32-p4:64:64-p5:32:32-p6:32:32-p7:160:256:256:32-p8:128:128:128:48-p9:192:256:256:32-i64:64-v16:16-v24:32-v32:32-v48:64-v96:128-v192:256-v256:256-v512:512-v1024:1024-v2048:2048-n32:64-S32-A5-G1-ni:7:8:9";

const DATA_LAYOUT: &str = "llvm.data_layout";
const EMIT_C_INTERFACE: &str = "llvm.emit_c_interface";

pub use printf::Runtime as GpuRuntime;
pub(super) use wmma::mma_llvm_type;
use printf::Runtime;

/// 目标厂商
#[derive(Debug, Clone, Copy)]
enum Vendor {
    Rocdl(Chipset),
    Nvvm,
}

/// 两个 pass 共用的选项与流程
#[derive(Debug, Clone, Default)]
struct Lower {
    /// `index-bitwidth`（0：取数据布局）
    index_bits: u32,
    /// `allowed-dialects`（空：全部）
    allowed: Vec<String>,
    /// `use-bare-ptr-memref-call-conv`
    bare_ptr: bool,
}

impl Lower {
    fn types(&self, v: Vendor) -> LlvmTypes {
        let t = LlvmTypes::new(self.index_bits);
        match v {
            Vendor::Rocdl(_) => t.rocdl_spaces(),
            Vendor::Nvvm => t.nvvm_spaces(),
        }
    }

    /// 模块 `m` 的准备：（rocdl）数据布局、C 包装
    fn prepare(ssa: &mut StaticSingleAssignment<'_>, m: OpId, v: Vendor) {
        if matches!(v, Vendor::Rocdl(_)) && !ssa.op(m).data().has_attr(ssa.cfg().interners(), DATA_LAYOUT) {
            let dl = AttrData::Str { lit: Str::from(AMDGCN_DATA_LAYOUT), ty: None };
            ssa.op_mut(m).edit_attrs(|o, itn| o.push_attr(itn, NamedAttr { name: Str::from(DATA_LAYOUT), value: Some(dl) }));
        }
        let Some(&r) = ssa.op(m).regions().first() else { return };
        let Some(&top) = ssa.region(r).blocks().first() else { return };
        let funcs: Vec<OpId> = ssa.block(top).ops().filter(|&o| ssa.op(o).is::<func::FuncOp>()).collect();
        for f in funcs {
            if !ssa.op(f).data().has_attr(ssa.cfg().interners(), EMIT_C_INTERFACE) {
                ssa.op_mut(f).edit_attrs(|o, itn| o.push_attr(itn, NamedAttr { name: Str::from(EMIT_C_INTERFACE), value: None }));
            }
        }
    }

    /// `root` 里的每个 `gpu.module` 转到 `v`
    #[allow(clippy::too_many_arguments)]
    fn run<'a>(&self, pass: &str, v: Vendor, runtime: Runtime, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let modules: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<gpu::GPUModuleOp>()).collect();
        let types = self.types(v);
        // 先贪心改写（同上游 `populateGpuRewritePatterns` + `applyPatternsGreedily`：展开 global_id，顺带折叠、合并常量）
        let mut pre = Canonicalize::new().top_down(false);
        let mut pre_rules = RuleTable::new();
        index::register_common(&mut pre_rules);
        all_reduce::register(&mut pre_rules);
        *pre.rules_mut() = pre_rules;
        for m in modules {
            Self::prepare(ssa, m, v);
            pre.run(cx, ssa, m, exec)?;
            if let Vendor::Rocdl(chipset) = v {
                barrier::lower_named(cx, ssa, m, chipset);
            }
            math::lower(cx, ssa, m, &types, v);
            let mut rules = RuleTable::new();
            match v {
                Vendor::Rocdl(chipset) => {
                    index::register(&mut rules, types, chipset);
                    barrier::register(&mut rules, chipset);
                    subgroup::register(&mut rules, types, chipset);
                }
                Vendor::Nvvm => {
                    nvvm::register(&mut rules, types);
                    wmma::register(&mut rules, types);
                }
            }
            Lowering::partial(rules, &["gpu"]).run(pass, cx, ssa, m, exec)?;
            if matches!(v, Vendor::Rocdl(_)) {
                index::declare(cx, ssa, m, &types);
            }
            let lowered = gpu_func::lower(cx, ssa, m, &types, v);
            shmem::lower(cx, ssa, m, &types, v);
            printf::lower(cx, ssa, m, &types, runtime, v);
            if let Vendor::Rocdl(chipset) = v {
                AmdgpuToRocdl::new(chipset).run(cx, ssa, m, exec)?;
            }
            let names: Vec<&str> = self.allowed.iter().map(String::as_str).collect();
            let all = ConvertToLlvm::new(types).bare_ptr_call_conv(self.bare_ptr);
            let rest = if names.is_empty() { all } else { all.filter_dialects(&names).map_err(|e| PassError::new(pass, e))? };
            rest.run(cx, ssa, m, exec)?;
            ReconcileUnrealizedCasts::new().run(cx, ssa, m, exec)?;
            if !self.bare_ptr {
                gpu_func::fix_arg_attrs(ssa, m, &types, &lowered);
            }
        }
        Ok(())
    }
}

/// convert-gpu-to-rocdl
pub struct GpuToRocdl {
    chipset: Chipset,
    opts: Lower,
    /// `runtime`（printf 的转法）
    runtime: Runtime,
}

impl GpuToRocdl {
    pub fn new(chipset: Chipset) -> Self {
        Self { chipset, opts: Lower::default(), runtime: Runtime::Unknown }
    }

    /// `index` 的位宽（`index-bitwidth`）
    pub fn index_bitwidth(mut self, bits: u32) -> Self {
        self.opts.index_bits = bits;
        self
    }

    /// memref 参数用 bare-ptr 调用约定（`use-bare-ptr-memref-call-conv`）
    pub fn bare_ptr_call_conv(mut self, on: bool) -> Self {
        self.opts.bare_ptr = on;
        self
    }

    /// printf 按哪个运行时转（`runtime`）
    pub fn runtime(mut self, r: Runtime) -> Self {
        self.runtime = r;
        self
    }

    /// 只转这些方言（`allowed-dialects`）
    pub fn allowed_dialects(mut self, names: &[&str]) -> Self {
        self.opts.allowed = names.iter().map(|&n| String::from(n)).collect();
        self
    }
}

impl Pass for GpuToRocdl {
    fn name(&self) -> &str {
        "convert-gpu-to-rocdl"
    }

    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.opts.run(self.name(), Vendor::Rocdl(self.chipset), self.runtime, cx, ssa, root, exec)
    }
}

/// convert-gpu-to-nvvm
#[derive(Default)]
pub struct GpuToNvvm {
    opts: Lower,
}

impl GpuToNvvm {
    pub fn new() -> Self {
        Self::default()
    }

    /// `index` 的位宽（`index-bitwidth`）
    pub fn index_bitwidth(mut self, bits: u32) -> Self {
        self.opts.index_bits = bits;
        self
    }

    /// memref 参数用 bare-ptr 调用约定（`use-bare-ptr-memref-call-conv`）
    pub fn bare_ptr_call_conv(mut self, on: bool) -> Self {
        self.opts.bare_ptr = on;
        self
    }

    /// 只转这些方言（`allowed-dialects`）
    pub fn allowed_dialects(mut self, names: &[&str]) -> Self {
        self.opts.allowed = names.iter().map(|&n| String::from(n)).collect();
        self
    }
}

impl Pass for GpuToNvvm {
    fn name(&self) -> &str {
        "convert-gpu-to-nvvm"
    }

    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.opts.run(self.name(), Vendor::Nvvm, Runtime::Unknown, cx, ssa, root, exec)
    }
}

/// convert-math-to-xevm（上游 `MathToXeVM.cpp`）：fastmath 含 `afn` 的 math（及 `arith.divf`）调 spirv 的 native 快速版；
/// `convert-to-ocl` 时其余 math 再调 OpenCL 扩展指令（`spir_funccc`，向量逐元素）
pub struct MathToXevm {
    /// `convert-arith`（缺省开）
    arith: bool,
    /// `convert-to-ocl`（缺省关）
    ocl: bool,
}

impl Default for MathToXevm {
    fn default() -> Self {
        Self { arith: true, ocl: false }
    }
}

impl MathToXevm {
    pub fn new() -> Self {
        Self::default()
    }

    /// 也转 `arith.divf`（`convert-arith`）
    pub fn convert_arith(mut self, on: bool) -> Self {
        self.arith = on;
        self
    }

    /// 其余 math 转 OpenCL 扩展指令（`convert-to-ocl`）
    pub fn convert_to_ocl(mut self, on: bool) -> Self {
        self.ocl = on;
        self
    }
}

impl Pass for MathToXevm {
    fn name(&self) -> &str {
        "convert-math-to-xevm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        math::lower_native(cx, ssa, root, self.arith);
        if self.ocl {
            let types = LlvmTypes::new(0).data_layout(ssa, root);
            math::lower_lib(cx, ssa, root, &types, math::Lib::Ocl);
        }
        Ok(())
    }
}
