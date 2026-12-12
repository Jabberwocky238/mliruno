//! `GpuToRocdl`：`gpu.module` 里的 gpu 方言 op 转成 rocdl / llvm，同时把模块里其余各方言一起转到 llvm
//! （MLIR 的 `-convert-gpu-to-rocdl`，`GPUToROCDL/LowerGpuOpsToROCDLOps.cpp`）。
//!
//! 每个 `gpu.module`：没有数据布局时补上 AMDGCN 的；`func.func` 要求 C 包装；先转 gpu 方言（本目录的规则），
//! 再转 amdgpu，最后按 `allowed-dialects`（缺省为全部支持的方言）转其余方言。
//!
//! - `index`：索引类 op（thread_id、block_id、block_dim、grid_dim、lane_id、subgroup_size）
//! - `barrier`：gpu.barrier → 栅栏 + 屏障
//! - `subgroup`：subgroup_id、subgroup_broadcast、ballot、shuffle
//! - `shmem`：dynamic_shared_memory → 零长全局
//! - `printf`：gpu.printf（HIP / OpenCL）
//! - `math`：math → `__ocml_*` 调用
//! - `gpu_func`：gpu.func → func.func（附属内存、kernel 属性），func-to-llvm 之后补参数属性

mod barrier;
mod gpu_func;
mod index;
mod math;
mod printf;
mod shmem;
mod subgroup;

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, NamedAttr, OpId, Str};
use mlirformat::dialects::{func, gpu};
use mlirformat::{Exec, SsaCfg};

use super::{AmdgpuToRocdl, ConvertToLlvm, Lowering, LlvmTypes, ReconcileUnrealizedCasts};
use crate::{Chipset, Pass, PassCx, PassError, RuleTable};

/// AMDGCN 的数据布局（同上游 `amdgcnDataLayout`）
const AMDGCN_DATA_LAYOUT: &str = "e-p:64:64-p1:64:64-p2:32:32-p3:32:32-p4:64:64-p5:32:32-p6:32:32-p7:160:256:256:32-p8:128:128:128:48-p9:192:256:256:32-i64:64-v16:16-v24:32-v32:32-v48:64-v96:128-v192:256-v256:256-v512:512-v1024:1024-v2048:2048-n32:64-S32-A5-G1-ni:7:8:9";

const DATA_LAYOUT: &str = "llvm.data_layout";
const EMIT_C_INTERFACE: &str = "llvm.emit_c_interface";

pub use printf::Runtime as GpuRuntime;
use printf::Runtime;

/// convert-gpu-to-rocdl
pub struct GpuToRocdl {
    chipset: Chipset,
    /// `index-bitwidth`（0：取数据布局）
    index_bits: u32,
    /// `allowed-dialects`（空：全部）
    allowed: Vec<String>,
    /// `use-bare-ptr-memref-call-conv`
    bare_ptr: bool,
    /// `runtime`（printf 的转法）
    runtime: Runtime,
}

impl GpuToRocdl {
    pub fn new(chipset: Chipset) -> Self {
        Self { chipset, index_bits: 0, allowed: Vec::new(), bare_ptr: false, runtime: Runtime::Unknown }
    }

    /// `index` 的位宽（`index-bitwidth`）
    pub fn index_bitwidth(mut self, bits: u32) -> Self {
        self.index_bits = bits;
        self
    }

    /// memref 参数用 bare-ptr 调用约定（`use-bare-ptr-memref-call-conv`）
    pub fn bare_ptr_call_conv(mut self, on: bool) -> Self {
        self.bare_ptr = on;
        self
    }

    /// printf 按哪个运行时转（`runtime`）
    pub fn runtime(mut self, r: Runtime) -> Self {
        self.runtime = r;
        self
    }

    /// 只转这些方言（`allowed-dialects`）
    pub fn allowed_dialects(mut self, names: &[&str]) -> Self {
        self.allowed = names.iter().map(|&n| String::from(n)).collect();
        self
    }

    fn types(&self) -> LlvmTypes {
        LlvmTypes::new(self.index_bits).rocdl_spaces()
    }

    /// 模块 `m` 的准备：数据布局、C 包装
    fn prepare(ssa: &mut SsaCfg<'_>, m: OpId) {
        if !ssa.op(m).attrs().iter().any(|a| a.name == DATA_LAYOUT) {
            let dl = Attribute::Str { lit: Str::from(AMDGCN_DATA_LAYOUT), ty: None };
            ssa.op_mut(m).attrs_mut().push(NamedAttr { name: Str::from(DATA_LAYOUT), value: Some(dl) });
        }
        let Some(&r) = ssa.op(m).regions().first() else { return };
        let Some(&top) = ssa.region(r).blocks().first() else { return };
        let funcs: Vec<OpId> = ssa.block(top).ops().filter(|&o| ssa.op(o).get::<func::FuncOp>().is_some()).collect();
        for f in funcs {
            if !ssa.op(f).attrs().iter().any(|a| a.name == EMIT_C_INTERFACE) {
                ssa.op_mut(f).attrs_mut().push(NamedAttr { name: Str::from(EMIT_C_INTERFACE), value: None });
            }
        }
    }
}

impl Pass for GpuToRocdl {
    fn name(&self) -> &str {
        "convert-gpu-to-rocdl"
    }

    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let modules: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).get::<gpu::GPUModuleOp>().is_some()).collect();
        let types = self.types();
        for m in modules {
            Self::prepare(ssa, m);
            math::lower(cx, ssa, m, &types);
            let mut rules = RuleTable::new();
            index::register(&mut rules, types, self.chipset);
            barrier::register(&mut rules, self.chipset);
            subgroup::register(&mut rules, types, self.chipset);
            Lowering::partial(rules, &["gpu"]).run(self.name(), cx, ssa, m, exec)?;
            index::declare(cx, ssa, m, &types);
            let lowered = gpu_func::lower(cx, ssa, m, &types);
            shmem::lower(cx, ssa, m, &types);
            printf::lower(cx, ssa, m, &types, self.runtime);
            AmdgpuToRocdl::new(self.chipset).run(cx, ssa, m, exec)?;
            let names: Vec<&str> = self.allowed.iter().map(String::as_str).collect();
            let all = ConvertToLlvm::new(types).bare_ptr_call_conv(self.bare_ptr);
            let rest = if names.is_empty() { all } else { all.filter_dialects(&names).map_err(|e| PassError::new(self.name(), e))? };
            rest.run(cx, ssa, m, exec)?;
            ReconcileUnrealizedCasts::new().run(cx, ssa, m, exec)?;
            if !self.bare_ptr {
                gpu_func::fix_arg_attrs(ssa, m, &types, &lowered);
            }
        }
        Ok(())
    }
}
