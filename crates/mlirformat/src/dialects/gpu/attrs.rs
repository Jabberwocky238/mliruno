//! gpu 方言的属性（上游 `GPUOps.td`、`GPUBase.td`、`GPUDeviceMappingAttr.td`、`CompilationAttrInterfaces.td`）；取值的名字与次序同 ODS。

use alloc::string::String;

use mlircontext::{Attr, Context};

use crate::{AffineMap, Cursor, ParseError, Printer, mlir};

/// 维度
#[mlir::attr(
    "gpu.dim",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Dimension {
    x,
    y,
    z,
}

/// 地址空间
#[mlir::attr(
    "gpu.address_space",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum AddressSpace {
    global = 1,
    workgroup,
    private,
    constant,
}

/// 屏障的作用域
#[mlir::attr(
    "gpu.barrier_scope",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum BarrierScope {
    subgroup = 1,
    workgroup,
    cluster,
}

/// 归约的运算
#[mlir::attr(
    "gpu.all_reduce_op",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum AllReduceOperation {
    add,
    mul,
    minui,
    minsi,
    minnumf,
    maxui,
    maxsi,
    maxnumf,
    and,
    or,
    xor,
    minimumf,
    maximumf,
}

/// `gpu.shuffle` 的方式
#[mlir::attr(
    "gpu.shuffle_mode",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ShuffleMode {
    xor,
    down,
    up,
    idx,
}

/// 子组广播的来源
#[mlir::attr(
    "gpu.broadcast",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum BroadcastType {
    first_active_lane,
    specific_lane,
}

/// 协作矩阵逐元素的运算
#[mlir::attr(
    "gpu.mma_element_wise",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MMAElementwiseOp {
    addf,
    mulf,
    subf,
    maxf,
    minf,
    divf,
    addi,
    muli,
    subi,
    divs,
    divu,
    negatef,
    negates,
    extf,
    truncf,
}

/// 稀疏矩阵的转置
#[mlir::attr(
    "gpu.mat_transpose_mode",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TransposeMode {
    NON_TRANSPOSE,
    TRANSPOSE,
    CONJUGATE_TRANSPOSE,
}

/// 2:4 稀疏化的方式
#[mlir::attr(
    "gpu.prune_2to4_spmat_flag",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Prune2To4SpMatFlag {
    NONE,
    PRUNE_ONLY,
    PRUNE_AND_CHECK,
}

/// SpGEMM 做到哪一步
#[mlir::attr(
    "gpu.spgemm_work_estimation_or_compute_kind",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum SpGEMMWorkEstimationOrComputeKind {
    WORK_ESTIMATION,
    COMPUTE,
}

/// 循环映射到的处理器（`#gpu.loop_dim_map` 的 `processor`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum Processor {
    block_x,
    block_y,
    block_z,
    thread_x,
    thread_y,
    thread_z,
    sequential,
}

/// 循环的一维怎么映射到处理器
#[mlir::attr(
    "gpu.loop_dim_map",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParallelLoopDimMapping {
    pub processor: Processor,
    pub map: AffineMap,
    pub bound: AffineMap,
}

/// 映射到的 id：三维之一，或线性编号
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum MappingId {
    x,
    y,
    z,
    linear_dim_0,
    linear_dim_1,
    linear_dim_2,
    linear_dim_3,
    linear_dim_4,
    linear_dim_5,
    linear_dim_6,
    linear_dim_7,
    linear_dim_8,
    linear_dim_9,
}

/// `scf.forall` 的一维映射到工作组
#[mlir::attr(
    "gpu.block",
    format = "`<` $id `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GPUBlockMapping {
    pub id: MappingId,
}

/// `scf.forall` 的一维映射到warp 组
#[mlir::attr(
    "gpu.warpgroup",
    format = "`<` $id `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GPUWarpgroupMapping {
    pub id: MappingId,
}

/// `scf.forall` 的一维映射到warp
#[mlir::attr(
    "gpu.warp",
    format = "`<` $id `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GPUWarpMapping {
    pub id: MappingId,
}

/// `scf.forall` 的一维映射到线程
#[mlir::attr(
    "gpu.thread",
    format = "`<` $id `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GPUThreadMapping {
    pub id: MappingId,
}

/// `scf.forall` 的一维映射到lane
#[mlir::attr(
    "gpu.lane",
    format = "`<` $id `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GPULaneMapping {
    pub id: MappingId,
}

/// `scf.forall` 的映射只用掩码里的那些处理单元
#[mlir::attr(
    "gpu.mask",
    format = "`<` $mask `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GPUMappingMask {
    pub mask: i64,
}

/// 映射到内存空间
#[mlir::attr(
    "gpu.memory_space",
    format = "$address_space"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GPUMemorySpaceMapping {
    pub address_space: AddressSpace,
}

/// 从 `gpu.binary` 的各个对象里选一个：按序号或按目标，不写为第一个
#[mlir::attr(
    "gpu.select_object",
    format = "(`<` $target^ `>`)?"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SelectObject {
    pub target: Option<Attr>,
}

/// 编译出的对象的种类；不写为 `fatbin`
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum CompilationTarget {
    offload = 1,
    assembly,
    bin,
    fatbin,
}

/// 为某个目标编译出的对象：`#gpu.object<#nvvm.target, properties = {..}, "..">`
#[mlir::attr(
    "gpu.object",
    format = custom
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Object {
    pub target: Attr,
    pub format: CompilationTarget,
    /// 内容，字符串
    pub object: Attr,
    pub properties: Option<Attr>,
    pub kernels: Option<Attr>,
}

impl Object {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let mut x = Object { target: p.attr()?, format: CompilationTarget::fatbin, object: Attr::UNIT, properties: None, kernels: None };
        p.expect(",")?;
        for (key, slot) in [("properties", &mut x.properties), ("kernels", &mut x.kernels)] {
            if p.eat_kw(key) {
                p.expect("=")?;
                *slot = Some(p.attr()?);
                p.expect(",")?;
            }
        }
        if !p.at_lit("\"") {
            let w = p.ident()?;
            let Some(f) = crate::Cases::from_word(w) else { return p.err("expected keyword to be one of: offload, assembly, bin, fatbin") };
            x.format = f;
            p.expect("=")?;
        }
        if !p.at_lit("\"") {
            return p.err("expected a string");
        }
        x.object = p.attr()?;
        p.expect(">")?;
        Ok(x)
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push('<');
        out.push_str(&Printer::attr_text(ctx, self.target));
        for (key, x) in [("properties", self.properties), ("kernels", self.kernels)] {
            if let Some(a) = x {
                out.push_str(&alloc::format!(", {key} = {}", Printer::attr_text(ctx, a)));
            }
        }
        out.push_str(", ");
        if self.format != CompilationTarget::fatbin {
            out.push_str(&alloc::format!("{} = ", crate::Cases::word(self.format)));
        }
        out.push_str(&Printer::attr_text(ctx, self.object));
        out.push('>');
    }
}
