//! `uno-opt`：对应 mlir-opt。读入 IR 文字，按管线跑 pass，再打印。
//!
//! 选项见 `uno-opt --help`（clap 解析）。canonicalize 的选项：`region-simplify=normal|aggressive`。
//!
//! 管线写法同 mlir-opt：`builtin.module(func.func(canonicalize,cse))`，op 名带括号表示嵌套（对这类子 op 并行）。
//! 同 mlir-opt：输入顶层不是恰好一个 `module` 时（直接是 `func.func` 等，或 func 与嵌套 module 并列），顶层的 op 都套进一个
//! 隐式 module 再跑管线，跑完拆开。
//!
//! 出机器码（顶替 ulang 的 `.mlir` 路径）：`--target=<三元组> -march=<isa> -mabi=<abi>` 定目标机器（RISC-V 只注册 `-march`
//! 启用的扩展，ELF 的 e_flags 按 `-mabi` / `-march`），管线跑完后 `-c` 经 mlirtarget 的 `ElfObject` 写 `.o`、`-S` 经 `AsmText`
//! 写 `.s`（顶层的 `builtin.module` 先拆平）。如：
//! `uno-opt x.mlir --target=riscv32 -march=rv32imafdc -mabi=ilp32d -p 'builtin.module(convert-scf-to-cf,convert-arith-to-riscv{march=rv32imafdc abi=ilp32d},riscv-regalloc{march=rv32imafdc})' -c -o x.o`

// 一个架构方言都没开时没有目标机器可选
#![cfg_attr(not(any(feature = "dialect-x86", feature = "dialect-aarch64", feature = "dialect-riscv")), allow(unused_variables, unreachable_code))]

use core::num::NonZeroUsize;

use functable::{FnTable, MultiThreadExecutor};
use std::fs;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use clap::{ArgMatches, CommandFactory, FromArgMatches, Parser};

mod diag;
mod machine;

use machine::Machine;

#[cfg(feature = "dialect-riscv")]
use mliruno::format::dialects::riscv::{FloatAbi as RiscvFloatAbi, Rv32, Rv64};
use mliruno::pass::{P32, P64};
use mliruno::context::{Context, ControlFlowGraph, Op, OpId, StaticSingleAssignment};
use mliruno::format::dialects::builtin;
use mliruno::context::At;
use mliruno::format::{dialect, Dialects, PrintFlags};
use mliruno::target::{AsmText, ElfObject, Memory, Module, ObjectBuilder, Target};
use mliruno::pass::{
    AffineToScf, ArithToLlvm, Behaviors, Canonicalize, CfToLlvm, DiScopeForLlvmFunc, ConstraintElimination, ConstantCopyElim, DivByConstant, FloatConstantPool, PoolTarget, RematerializeConstants, StackColoring, SwitchToTable, CommonSubexpressionElimination, BufferLoopHoisting, BufferResultsToOutParams, DropEquivalentBufferResults, EliminateEmptyTensors, EmptyTensorToAllocTensor, ExpandRealloc, LowerDeallocations, BufferDeallocationSimplification, ForToWhileLoop, ForallToForLoop, ForallToParallelLoop, ParallelForToNestedFors, StaticMemoryPlanner, MemoryPlannerAlgorithm, ArenaMode, ComplexRange, ComplexToLlvm, ComplexToStandard, TosaToLinalg, TosaToMLProgram, VectorToGpu, VectorToXeGPU, AttachTarget, TargetKind, GpuMapParallelLoops, MappingPolicy, XeGPUBlocking, XeGPUPeepholeOptimizer, XeGPUVectorLinearize, XeGPUWgToSgDistribute, TosaToTensor, TosaArithConstantToTosaConst, TosaConvertIntegerTypeToSignless, TosaDowngrade1p1To1p0, TosaLayerwiseConstantFold, TosaOptionalDecompositions, ConvertToLlvm, TrivialDeadCodeElimination, ExpandStridedMetadata, Inline, FuncToLlvm, IndexToLlvm, LoopInvariantCodeMotion, IndVarSimplify, LoopHoist, LoopRotate, LoopUnroll, LlvmTypes, Sccp, ArithExpand, ExpandOptions, ArithToEmitC, ConvertToEmitC, FuncToEmitC, MemRefToEmitC, LowerQuantOps, LiftControlFlowToScf, LowerVectorToFromElementsToShuffleTree, LowerVectorMultiReduction, MultiReductionLowering, WrapFuncInClass, ElementwiseToLinalg, MathToFuncs, MathToLibm, MathToLlvm,
    AmdgpuEmulateAtomics, AmdgpuMaskedloadToLoad, AmdgpuResolveStridedMetadata, NvgpuOptimizeSharedMemory, AmdgpuToRocdl, GpuRuntime, GpuToLlvm, GpuToNvvm, GpuToRocdl, MathToXevm, XegpuToXevm, XevmToLlvm, ArithToAmdgpu, Chipset, PromoteBuffersToStack, RemoveDeadValues, ResolveShapedTypeResultDims, ScfForLoopCanonicalization, GlobalValueNumbering, InstCombine, Mem2Reg, Sroa, MemRefToLlvm, ScalarReplacementOfAggregates, Pass, PassRewriter, PassManager, ReconcileUnrealizedCasts, RequestCWrappers, RegionSimplify, AffineFoldMemRefAliasOps, FoldMemRefAliasOps, MathExpandOps, BufferizeOptions, Heuristic, LayoutMap, MemorySpace, OneShotBufferize, AffineLoopInvariantCodeMotion, AffineLoopNormalize, AffineLoopUnroll, ControlFlowSink, AsyncFuncToAsyncRuntime, AsyncParallelFor, AsyncToAsyncRuntime, ConvertAsyncToLlvm, DuplicateFunctionElimination, ForLoopPeeling, ShapeToShapeLowering, SetLlvmModuleDataLayout, ForLoopRangeFolding, ForLoopSpecialization, ParallelLoopSpecialization, AffineExpandIndexOps, AffineSimplifyWithBounds, ScfParallelLoopTiling, AffineVectorize, LinalgFoldIntoElementwise, LinalgFoldUnitExtentDims, LinalgFuseElementwise, LinalgGeneralize, LinalgInlineScalarOperands, LinalgMorph, MorphDirections, ScfToCf, SymbolDce, TailCallElim, UbToLlvm, Verifier, VectorToLlvm, VectorToLlvmOptions, BlockPackOptions, LinalgBlockPackMatmul, ScalarizeSingleElementTensorReturn, MemRefExpand, OptimizeAllocationLiveness, BufferHoisting, ArithEmulateUnsupportedFloats, MathExtendToSupportedTypes, MathSincosFusion, MathUpliftToFma, SimplifyDepthwiseConv, LinalgToLoops, LoopKind, LinalgToStandard, ReifyResultShapes, SparseAssembler, SparseBufferRewrite, GenerateRuntimeVerification, BufferDeallocationPipeline, OwnershipBasedBufferDeallocation, ElideReinterpretCast, ArithEmulateWideInt, IntRangeNarrowing, IntRangeOptimizations, UnsignedWhenEquivalent, LegalizeForExport, UseDefaultVisibility, TensorToLinalg, MathToEmitC, ComplexToLibm, BufferizationToMemRef, FoldTensorSubsetOps, FlattenMemRefs, NormalizeMemRefs, ArithToApFloat, MathToApFloat,
};
use mliruno::pass::{DeadSlotElim, PostRaForward, PreRegAlloc, RegAllocOnly};
#[cfg(feature = "dialect-x86")]
use mliruno::pass::{LlvmToX86, X86ExtElim, X86RegAlloc, X86Sched};
#[cfg(feature = "dialect-aarch64")]
use mliruno::pass::{Aarch64ExtElim, Aarch64Peephole, Aarch64PostRa, Aarch64PostRaPeephole, Aarch64RegAlloc, Aarch64Sched, LlvmToAarch64};
#[cfg(feature = "dialect-riscv")]
use mliruno::pass::{ArithToRiscv, LlvmToRiscv, RiscvConstPool, RiscvRegAlloc, RiscvSched};
#[cfg(any(feature = "dialect-x86", feature = "dialect-aarch64"))]
use mliruno::pass::LoopVectorize;

const SPLIT_MARKER: &str = "// -----";

/// 整个工具用的执行器：入口在这里定，管线按它的类型建
type Exec = MultiThreadExecutor;

/// 命令行
#[derive(Parser)]
#[command(name = "uno-opt", about = "读入 IR 文字，按管线运行 pass 并打印（对应 mlir-opt）")]
struct Cli {
    /// 输入文件（缺省或 `-` 为 stdin）
    input: Option<String>,
    /// 输出文件（缺省或 `-` 为 stdout）
    #[arg(short = 'o', value_name = "文件")]
    output: Option<String>,
    /// pass 管线，如 "builtin.module(func.func(canonicalize,cse))"（`-p` 同 mlir-opt）
    #[arg(long, short = 'p', value_name = "管线")]
    pass_pipeline: Option<String>,
    /// 用通用格式打印
    #[arg(long = "mlir-print-op-generic")]
    generic: bool,
    /// 打印位置：每个 op 后写 `loc(#locN)`，别名定义在末尾；没写 `loc(..)` 的 op 用它在输入里的行列
    #[arg(long = "mlir-print-debuginfo")]
    debuginfo: bool,
    /// 值与块参数的名字优先取位置里的名字（`loc("name")`）
    #[arg(long = "mlir-use-nameloc-as-prefix")]
    nameloc_as_prefix: bool,
    /// 不用属性 / 类型别名，就地打印（`--mlir-print-local-scope`）
    #[arg(long = "mlir-print-local-scope")]
    local_scope: bool,
    /// region 只写 `{...}`（`--mlir-print-skip-regions`）
    #[arg(long = "mlir-print-skip-regions")]
    skip_regions: bool,
    /// 顶层的 op 不套进隐式的 `builtin.module`（`--no-implicit-module`）
    #[arg(long = "no-implicit-module")]
    no_implicit_module: bool,
    /// 按 `// -----` 切成多段分别处理
    #[arg(long = "split-input-file")]
    split: bool,
    /// 单线程执行（缺省线程池）
    #[arg(long = "mlir-disable-threading")]
    single_thread: bool,
    /// 在 stderr 打印各阶段耗时（解析 / 各管线 / 打印）
    #[arg(long = "mlir-timing")]
    timing: bool,
    /// 按输入里的 `expected-error@..` 等声明核对诊断（mlir-opt 的 `--verify-diagnostics`）
    #[arg(long = "verify-diagnostics")]
    verify: bool,
    /// 解析后、管线跑完后各做一次全局校验（支配、符号引用；`--verify-diagnostics` 时也做）
    #[arg(long = "verify")]
    verify_ir: bool,
    /// mlir-opt 的 `--verify-each`（每个 pass 后校验）：这里同 `--verify`，在管线前后各校验一次；`=false` 不校验
    #[arg(long = "verify-each", value_name = "bool", num_args = 0..=1, default_missing_value = "true", value_parser = clap::value_parser!(bool))]
    verify_each: Option<bool>,
    /// 为兼容 mlir-opt 的命令行而接受；不放开未注册的 op（仍然报错）
    #[arg(long = "allow-unregistered-dialect")]
    _allow_unregistered: bool,
    /// 输出（custom 与通用两种格式）再读一遍、再打印，须与第一次一致（mlir-opt 的 `--verify-roundtrip`）
    #[arg(long = "verify-roundtrip")]
    verify_roundtrip: bool,
    /// 目标三元组（只看架构部分）：aarch64、riscv64、riscv32、x86_64、i386；`-c` / `-S` 时必须给
    #[arg(long = "target", value_name = "三元组")]
    target: Option<String>,
    /// RISC-V 扩展（同 clang），如 rv32imafdc、rv64gc_zba_zbb：只注册启用的扩展；也定 e_flags 里的 RVC 与缺省的浮点调用约定
    #[arg(long = "march", value_name = "isa")]
    march: Option<String>,
    /// RISC-V 浮点调用约定（同 clang）：ilp32、ilp32f、ilp32d、lp64、lp64f、lp64d，写进 e_flags
    #[arg(long = "mabi", value_name = "abi")]
    mabi: Option<String>,
    /// 管线跑完后写 ELF 目标文件（`.o`）
    #[arg(short = 'c', conflicts_with = "asm")]
    object: bool,
    /// 管线跑完后写汇编（`.s`）
    #[arg(short = 'S')]
    asm: bool,
}

/// 可以单独作为选项给出的 pass：（名字，说明）。名字也是 clap 的参数名，选项写在 `=` 后（`k=v` 以空格分隔），
/// 如 `--canonicalize="region-simplify=aggressive"`、`--convert-func-to-llvm="index-bitwidth=32"`
const PASSES: &[(&str, &str)] = &[
    ("canonicalize", "规范化（选项 region-simplify=normal|aggressive、top-down、max-iterations=N、cse-between-iterations）"),
    ("cse", "公共子表达式消除"),
    ("trivial-dce", "删显然死的 op 与走不到的块（选项 recursive、remove-blocks）"),
    ("mem2reg", "内存槽提升为 SSA 值"),
    ("sroa", "按类型字段拆聚合的内存槽（上游 memory-slot 接口）"),
    #[cfg(feature = "dialect-aarch64")]
    ("aarch64-sched", "aarch64 指令调度（寄存器分配前、块内表调度；延迟照 LLVM generic = Cortex-A510、读内存 4 拍）"),
    #[cfg(feature = "dialect-x86")]
    ("x86-sched", "x86 指令调度（寄存器分配前、块内自底向上表调度；延迟照 LLVM x86-64 generic = SandyBridge、读内存 5 拍）"),
    #[cfg(feature = "dialect-riscv")]
    ("riscv-sched", "riscv 指令调度（寄存器分配前、块内表调度；延迟照 LLVM generic-rv64 = SpacemitX60）"),
    ("pre-regalloc", "寄存器分配之前的机器层优化（归纳变量、块参数、常量与地址重算、拷贝次序）；选项 target=aarch64|x86|riscv，其余同那个目标的分配器"),
    ("regalloc-only", "只分配、建栈帧（各目标的 *-regalloc 还包括它前后的优化）；选项同 pre-regalloc"),
    ("dead-slot-elim", "分配后删掉死的写栈槽；选项同 pre-regalloc"),
    ("post-ra-forward", "分配后的复制传播与栈槽读写转发；选项同 pre-regalloc"),
    #[cfg(feature = "dialect-aarch64")]
    ("aarch64-post-ra-peephole", "aarch64-post-ra 的最后一步：配对读写、变址、拷贝换成 mov"),
    #[cfg(feature = "dialect-riscv")]
    ("riscv-const-pool", "模块级常量池（分配前优化之前跑）；选项 march、xlen、abi、bases=gp,tp"),
    #[cfg(feature = "dialect-riscv")]
    ("riscv-regalloc", "riscv 寄存器分配（unoalloc）与栈帧；选项 march、xlen、abi、const-pool=gp,tp（常量池）、fpr-spill（整数溢出进浮点寄存器）、fast（Fastalloc，O0 用）"),
    #[cfg(feature = "dialect-aarch64")]
    ("aarch64-regalloc", "aarch64 寄存器分配（unoalloc）与栈帧；选项 fast（Fastalloc，O0 用）"),
    #[cfg(feature = "dialect-x86")]
    ("x86-regalloc", "x86-64 寄存器分配（unoalloc）与栈帧；选项 fast（Fastalloc，O0 用）"),
    ("convert-arith-to-llvm", "arith → llvm（选项 index-bitwidth=N）"),
    ("convert-cf-to-llvm", "cf → llvm（选项 index-bitwidth=N）"),
    ("convert-complex-to-llvm", "complex → llvm（选项 complex-range=improved|basic|none）"),
    ("convert-complex-to-standard", "complex → arith / math（选项 complex-range=improved|basic|none，缺省 improved）"),
    ("convert-func-to-llvm", "func → llvm（选项 index-bitwidth=N、use-bare-ptr-memref-call-conv=true|false）"),
    ("convert-index-to-llvm", "index → llvm（选项 index-bitwidth=N）"),
    ("convert-math-to-llvm", "math → llvm（选项 approximate-log1p=true|false）"),
    ("convert-math-to-libm", "math → libm 调用"),
    ("convert-scf-to-cf", "scf → cf"),
    ("convert-ub-to-llvm", "ub → llvm（选项 index-bitwidth=N）"),
    ("convert-arith-to-amdgpu", "arith 浮点扩展 / 截断换成 amdgpu / rocdl 打包转换（选项 chipset、saturate-fp8-truncf、allow-packed-f16-round-to-zero）"),
    ("amdgpu-maskedload-to-load", "vector.maskedload / maskedstore 换成 load / store（fat raw buffer 上按越界情况分支）"),
    ("amdgpu-resolve-strided-metadata", "extract_strided_metadata 取 fat_raw_buffer_cast 时改取 cast 的源"),
    ("nvgpu-optimize-shared-memory", "共享内存读写的最内维下标异或次内维的位，避开 bank 冲突"),
    ("convert-amdgpu-to-rocdl", "amdgpu → rocdl / llvm（选项 chipset=gfxNNN）"),
    ("convert-gpu-to-rocdl", "gpu.module 里的 gpu 及其余方言 → rocdl / llvm（选项 chipset、index-bitwidth、allowed-dialects）"),
    ("convert-gpu-to-nvvm", "gpu.module 里的 gpu 及其余方言 → nvvm / llvm（选项 index-bitwidth、allowed-dialects、use-bare-ptr-memref-call-conv）"),
    ("convert-math-to-xevm", "fastmath afn 的 math → spirv native 调用；convert-to-ocl 时其余 math → OpenCL 扩展指令（选项 convert-arith、convert-to-ocl）"),
    ("convert-xevm-to-llvm", "xevm → 调 OpenCL / SPIR-V 设备函数的 llvm.call"),
    ("gpu-to-llvm", "主机侧 gpu 运行时 op → mgpu* 调用（launch_func 实参换成 llvm 值）"),
    ("convert-nvgpu-to-nvvm", "nvgpu.truncf / extf → nvvm 打包转换"),
    ("convert-nvvm-to-llvm", "nvvm 中走 PTX 的 op → llvm.inline_asm"),
    ("convert-xegpu-to-xevm", "xegpu → xevm 块读写 / dpas 等（tensor_desc 换成 vector<8xi32> 载荷）"),
    #[cfg(feature = "dialect-x86")]
    ("convert-vector-to-amx", "VNNI 布局的 vector.contract 换成 x86.amx 瓦片乘（操作数经 transfer_read 来的直接从 memref 装瓦片）"),
    ("arm-sme-vector-legalization", "比一个 SME 瓦片大的可伸缩二维向量拆成多个瓦片（函数签名、外积、transfer 读写）"),
    ("llvm-add-comdats", "linkonce / linkonce_odr 的 llvm.func 加上 comdat（模块里建 @__llvm_comdat）"),
    ("lower-vector-mask", "vector.mask 包着的 transfer_read / transfer_write / gather 改成自带掩码的形式，并去掉空的 / 全真的 vector.mask"),
    ("arm-sve-legalize-vector-storage", "SVE 存取合法化：可伸缩维后带定长维的 transfer_read 折叠 memref 最内几维后读一维可伸缩向量"),
    ("arm-sme-outer-product-fusion", "串在累加器上的加宽 arm.sme.outerproduct 合成 2 路 / 4 路加宽外积"),
    ("enable-arm-streaming", "func.func 标上 SME 流模式 / ZA 属性（选项 streaming-mode、za-mode、if-required-by-ops、if-scalable-and-supported）"),
    ("amdgpu-emulate-atomics", "芯片不支持的 amdgpu 原子操作换成 cmpswap 循环（选项 chipset=gfxNNN）"),
    ("convert-to-llvm", "各方言一起转到 llvm（选项 filter-dialects=a,b,..、index-bitwidth=N；dynamic、allow-pattern-rollback 接受但不影响结果）"),
    ("convert-vector-to-llvm", "vector → llvm（选项 reassociate-fp-reductions、force-32bit-vector-indices、use-vector-alignment、enable-gep-inbounds-nuw、vector-contract-lowering=dot|llvmintr、vector-transpose-lowering=eltwise|llvmintr）"),
    ("expand-strided-metadata", "展开 memref 的 strided 元数据"),
    ("finalize-memref-to-llvm", "memref → llvm（选项 index-bitwidth=N、use-aligned-alloc、use-generic-functions）"),
    ("lower-affine", "affine → scf / arith"),
    ("reconcile-unrealized-casts", "消掉成对的 unrealized_conversion_cast"),
    ("llvm-const-copy-elim", "只从常量全局量整块复制来、之后只读的 alloca 换成全局量（同 LLVM isOnlyCopiedFromConstantMemory）"),
    ("llvm-div-by-constant", "常量除数的无符号除法 / 取余改成乘法加移位（≤32 位；同 LLVM BuildUDIV）"),
    #[cfg(any(feature = "dialect-x86", feature = "dialect-aarch64"))]
    ("llvm-loop-vectorize", "循环向量化（同 LLVM LoopVectorize 最小子集；v1 只读整数归约）；target=aarch64|x86"),
    ("llvm-switch-to-table", "switch 各去向只给合流块传常量时换成按下标读常量数组（同 LLVM SwitchToLookupTable）"),
    ("llvm-remat-constants", "选指令前把便宜的常量复制到每个用到它的块里（缩短活跃区间）"),
    ("llvm-float-const-pool", "选指令前把目标不能便宜生成的浮点常量放进每函数一个的常量池（选项 target=aarch64|x86）"),
    ("llvm-constraint-elim", "用支配条件推出无符号比较的结果（删越界检查；仿 LLVM ConstraintElimination）"),
    ("llvm-request-c-wrappers", "给每个 func.func 加 llvm.emit_c_interface"),
    #[cfg(feature = "dialect-riscv")]
    ("convert-llvm-to-riscv", "llvm → riscv 选指令（选项 march=<isa>、xlen=32|64、abi=ilp32|ilp32f|ilp32d|lp64|lp64f|lp64d，abi 缺省按 march 的 F / D）"),
    #[cfg(feature = "dialect-riscv")]
    ("convert-arith-to-riscv", "arith / index / cf / func / memref → riscv 直接选指令（选项 march、xlen、abi，同 convert-llvm-to-riscv）"),
    #[cfg(feature = "dialect-aarch64")]
    ("convert-llvm-to-aarch64", "llvm → aarch64 选指令（选项 darwin=true：按 Apple arm64 调用约定）"),
    #[cfg(feature = "dialect-x86")]
    ("convert-llvm-to-x86", "llvm → x86-64 选指令（SysV 调用约定）"),
    ("ensure-debug-info-scope-on-llvm-func", "给 llvm.func 补调试信息作用域（#llvm.di_subprogram 融合进位置；选项 emission-kind=None|Full|LineTablesOnly|DebugDirectivesOnly）"),
    ("shard-partition", "按 shard.shard 标注把函数改写成单设备上的 SPMD 形式（上游 -shard-partition）"),
    ("tosa-layerwise-constant-fold", "常量输入的 tosa.transpose / reciprocal / reduce_* 算成 tosa.const（选项 aggressive-reduce-constant）"),
    ("tosa-to-linalg", "tosa.resize → linalg.generic"),
    ("gpu-map-parallel-loops", "给 scf.parallel 各维标上 block / thread / sequential 映射（选项 mapping-policy=outermost-first|innermost-first）"),
    ("nvvm-attach-target", "给名字匹配的 gpu.module 加 #nvvm.target（选项 module、triple、chip、features、O、fast、ftz、l 等）"),
    ("rocdl-attach-target", "给名字匹配的 gpu.module 加 #rocdl.target（选项 module、triple、chip、features、abi、O、wave64、fast、daz、finite-only 等）"),
    ("xevm-attach-target", "给名字匹配的 gpu.module 加 #xevm.target（选项 module、triple、chip、O、l、cmd-options）"),
    ("xegpu-blocking", "按布局的 inst_data 把子组级 xegpu / vector op 拆成指令大小的块"),
    ("xegpu-wg-to-sg-distribute", "按布局的 sg_layout / sg_data 把工作组级 xegpu / vector op 分到各子组"),
    ("xegpu-vector-linearize", "秩 ≥ 2 的向量摊平成一维（先降 broadcast/二维 transpose、按最内维展开 load/store）"),
    ("xegpu-optimize-peephole", "xegpu 窥孔：数组长优化、转置块读改成整数元素块读、两维归约拆成两步（仅 pvc/bmg/cri）"),
    ("convert-vector-to-gpu", "vector.contract 一组 op → gpu.subgroup_mma_*；use-nvgpu 时 → nvgpu.ldmatrix / mma.sync（选项 use-nvgpu）"),
    ("convert-vector-to-xegpu", "vector 的 transfer_read/write、load/store、gather/scatter、contract → xegpu"),
    ("tosa-to-mlprogram", "tosa.variable / variable_read / variable_write → ml_program 全局量与读写"),
    ("tosa-to-tensor", "tosa.reshape / slice / pad / concat → tensor"),
    ("tosa-arith-const-to-tosa-const", "静态形状张量的 arith.constant → tosa.const"),
    ("tosa-convert-integer-type-to-signless", "张量的有/无符号整数元素 → 无符号位"),
    ("tosa-downgrade-1-1-to-1-0", "TOSA 1.1 写法改成 1.0（bool cast/gather/scatter 经 i8，matmul_t → matmul）"),
    ("tosa-optional-decompositions", "tosa.depthwise_conv2d / transpose_conv2d 拆成基本 op"),
    ("symbol-dce", "删掉没人引用的可丢弃符号"),
    ("drop-equivalent-buffer-results", "去掉与参数等价的缓冲区返回值（选项 modify-public-functions）"),
    ("eliminate-empty-tensors", "能写进插入目的的 tensor.empty 换成目的里取出的子集"),
    ("empty-tensor-to-alloc-tensor", "tensor.empty → bufferization.alloc_tensor"),
    ("bufferization-lower-deallocations", "bufferization.dealloc → memref.dealloc + scf.if（一般情形调 @dealloc_helper）"),
    ("buffer-deallocation-simplification", "用缓冲区来源分析化简 bufferization.dealloc"),
    ("scf-for-to-while", "scf.for 改写成 scf.while"),
    ("scf-forall-to-for", "没有 shared_outs 的 scf.forall 改写成嵌套 scf.for"),
    ("scf-forall-to-parallel", "没有 shared_outs 的 scf.forall 改写成 scf.parallel"),
    ("scf-parallel-for-to-nested-fors", "没有结果的 scf.parallel 改写成嵌套 scf.for"),
    ("static-memory-planner-analysis", "同块分配 / 释放对合进静态竞技场（algorithm=trivial|best-fit，arena-mode=allocate|arg）"),
    ("expand-realloc", "memref.realloc 展开成 scf.if + 分配 / 拷贝（emit-deallocs）"),
    ("buffer-loop-hoisting", "把循环里的分配提到循环外"),
    ("buffer-results-to-out-params", "memref 返回值改成出参（选项 add-result-attribute、hoist-static-allocs、hoist-dynamic-allocs、modify-public-functions）"),
    ("inline", "内联函数调用（选项 default-pipeline=canonicalize|空、max-iterations=N、inlining-threshold=N、callee-limit=N 被调者 op 数上限）"),
    ("loop-invariant-code-motion", "把循环里与循环无关的纯 op 提到循环前面"),
    ("sccp", "稀疏条件常量传播"),
    ("linalg-generalize-named-ops", "linalg 命名 op 改写成 linalg.generic"),
    ("linalg-specialize-generic-ops", "linalg.generic 认出命名 op 时改写成命名 op"),
    ("affine-expand-index-ops", "affine.delinearize_index / linearize_index 展开成 arith"),
    ("affine-expand-index-ops-as-affine", "affine.delinearize_index / linearize_index 展开成 affine.apply"),
    ("scf-for-loop-range-folding", "归纳变量只被一个 addi / muli 用时折进 scf.for 的界与步长"),
    ("scf-for-loop-specialization", "scf.for 上界是带常量的 affine.min 时，按上界 == 常量复制一份常量上界的循环"),
    ("scf-parallel-loop-specialization", "scf.parallel 各维上界是带常量的 affine.min 时，按上界 == 常量复制一份常量上界的循环"),
    ("set-llvm-module-datalayout", "在 builtin.module 上设 llvm.data_layout（选项 data-layout）"),
    ("shape-to-shape-lowering", "shape.num_elements 改写成 shape.reduce（各维长连乘）"),
    ("scf-for-loop-peeling", "scf.for 剥出第一次迭代（peel-front）或不满一步的尾部（选项 peel-front、skip-partial）"),
    ("duplicate-function-elimination", "函数体等价的 func.func 只留第一个，引用改指它"),
    ("convert-async-to-llvm", "async 运行时 / 协程 op 降成运行时 API 调用与 llvm.intr.coro.*"),
    ("async-parallel-for", "scf.parallel 拆块交给 async 任务并行（选项 async-dispatch、num-workers、min-task-size）"),
    ("async-to-async-runtime", "async.execute 外提成协程函数，await / group 等降成 async 运行时与协程 op"),
    ("async-func-to-async-runtime", "async.func / call / return 降成带协程骨架的 func.func 与运行时 op"),
    ("control-flow-sink", "只在至多执行一次的 region 里用到的无副作用 op 下沉进去"),
    ("affine-loop-unroll", "展开最内层 affine.for（选项 unroll-factor、unroll-up-to-factor、unroll-num-reps、unroll-full-threshold、cleanup-unroll）"),
    ("affine-loop-normalize", "affine.for 规范成下界 0、步长 1（选项 promote-single-iter）"),
    ("affine-loop-invariant-code-motion", "affine.for 内不变 op 外提"),
    ("affine-fold-memref-alias-ops", "仿射读写折过 memref 别名 op"),
    ("fold-memref-alias-ops", "读写、vector 传输折过 memref 别名 op，合并嵌套 subview"),
    ("promote-buffers-to-stack", "小的 memref.alloc 改成 memref.alloca（选项 max-alloc-size-in-bytes、max-rank-of-allocated-memref）"),
    ("arith-expand", "arith 展开成更基本的 op：ceil/floor 除法、max/min、scaling_extf/truncf（选项 include-bf16、include-f8e8m0、include-f4e2m1、include-flush-denormals）"),
    ("linalg-block-pack-matmul", "矩阵乘分块打包成高维 linalg.generic（选项 block-factors、allow-padding、mnk-padded-multiples、mnk-order、lhs/rhs-transpose-outer/inner-blocks）"),
    ("scalarize-single-element-tensor-return", "私有函数返回单元素静态张量时改成返回标量，调用处按需包回张量"),
    ("memref-expand", "memref.reshape（静态长度的形状）展开成逐维 load 与 memref.reinterpret_cast"),
    ("optimize-allocation-liveness", "释放挪到缓冲区（含别名）最后一次使用之后"),
    ("buffer-hoisting", "分配往外提到支配块（不越过循环）"),
    ("arith-emulate-unsupported-floats", "不支持的浮点类型上的 arith 运算扩到目标类型上算（选项 source-types、target-type）"),
    ("math-extend-to-supported-types", "math 运算里 f32、f64 以外的浮点类型扩到目标类型上算（选项 extra-types、target-type）"),
    ("math-uplift-to-fma", "带 contract 的 addf(mulf) 合成 math.fma"),
    ("math-sincos-fusion", "同块里操作数相同的 math.sin / math.cos 合成 math.sincos"),
    ("simplify-depthwise-conv", "乘数为 1 的 depthwise_conv_2d_nhwc_hwcm(_q) 换成 _hwc(_q)"),
    ("convert-linalg-to-loops", "缓冲区语义的 linalg 结构化 op 下降成 scf.for 循环"),
    ("convert-linalg-to-affine-loops", "缓冲区语义的 linalg 结构化 op 下降成 affine.for 循环"),
    ("convert-linalg-to-parallel-loops", "缓冲区语义的 linalg 结构化 op 下降成 scf.parallel（并行维）与 scf.for（归约维）"),
    ("convert-linalg-to-std", "缓冲区语义的 linalg 结构化 op 换成对库函数的 func.call"),
    ("reify-result-shapes", "tensor.pad / tensor.concat 的结果类型按推出的形状补成更静态的，再 cast 回去"),
    ("sparse-assembler", "公开函数的稀疏张量参数 / 结果换成各存储数组（选项 direct-out）"),
    ("sparse-buffer-rewrite", "稀疏缓冲区辅助 op（push_back 等）改写成 memref / scf（选项 enable-buffer-initialization）"),
    ("generate-runtime-verification", "在可运行时检查的 op（memref 访存与视图、linalg 结构化 op）前插入 cf.assert 检查（选项 verbose-level）"),
    ("ownership-based-buffer-deallocation", "按所有权插入 bufferization.dealloc（选项 private-function-dynamic-ownership）"),
    ("buffer-deallocation-pipeline", "expand-realloc、按所有权释放、化简并降低 dealloc 的整条管线（选项 private-function-dynamic-ownership）"),
    ("memref-elide-reinterpret-cast", "去掉只增删单位维 / 取一段的 memref.reinterpret_cast：copy 改逐元素 load/store，load 改读源"),
    ("arith-emulate-wide-int", "用两半 N 位整数模拟 2N 位整数（选项 widest-int-supported，缺省 32）"),
    ("int-range-optimizations", "按整数范围分析把定值换成常量、删平凡的取余"),
    ("arith-int-range-narrowing", "按整数范围分析把运算缩到更窄的位宽（选项 int-bitwidths-supported=逗号分隔的位宽）"),
    ("arith-unsigned-when-equivalent", "能证明不为负时把有符号的除、取余、比较等换成无符号的"),
    ("llvm-use-default-visibility", "可见性是 default 的 llvm 函数 / 全局 / ifunc / alias 改成给定的（选项 visibility=default|hidden|protected）"),
    ("llvm-legalize-for-export", "导出 LLVM IR 前的合法化：同一带参后继出现多次时插中转块"),
    ("convert-tensor-to-linalg", "tensor.pad 拆成 tensor.empty + linalg.fill（或 tensor.generate）+ tensor.insert_slice"),
    ("convert-math-to-emitc", "math 的 floor / exp / sin 等换成调 libm 的 emitc.call_opaque（选项 language-target=c99|cpp11）"),
    ("convert-complex-to-libm", "complex 的 pow / sqrt / sin 等换成调 libm（cpowf、csqrt 等）的 func.call"),
    ("memref-emulate-wide-int", "用两半 N 位整数模拟 2N 位整数，连同 memref 的元素类型与 alloc / load / store（选项 widest-int-supported，缺省 32）"),
    ("convert-bufferization-to-memref", "bufferization.clone 换成 memref.alloc + memref.copy，bufferization.dealloc 降到 memref.dealloc（辅助函数建在模块开头）"),
    ("fold-tensor-subset-ops", "张量切片折进相邻的切片与 vector.transfer_read / transfer_write"),
    ("flatten-memref", "多维 memref 的访问改成对一维 memref 的访问（reinterpret_cast + 线性化下标）"),
    ("normalize-memrefs", "带仿射映射布局的 memref 改成按映射展开的恒等布局（目前只改外部函数签名）"),
    ("convert-arith-to-apfloat", "arith 的浮点运算改成调软件浮点库 _mlir_apfloat_*"),
    ("convert-math-to-apfloat", "math 的 absf / fma / isnan 等改成调软件浮点库 _mlir_apfloat_*"),
    ("convert-arith-to-emitc", "arith → emitc（index → !emitc.size_t；整数按 C 语义调整有无符号）"),
    ("convert-func-to-emitc", "func.func / call / return → emitc（选项 lower-to-cpp，缺省真：多结果的不转；假时打包成结构体）"),
    ("convert-memref-to-emitc", "静态形状的 memref → emitc 数组 / 指针，alloc / copy 调 C 库函数（选项 lower-to-cpp：补 C++ 头文件）"),
    ("convert-to-emitc", "arith / func / memref 一起转到 emitc（选项 filter-dialects=a,b、lower-to-cpp）"),
    ("lift-cf-to-scf", "函数里的 CFG 提升成 scf.while / scf.if / scf.index_switch（可处理不可规约的控制流）"),
    ("lower-vector-to-from-elements-to-shuffle-tree", "只由 to_elements 结果拼成的 from_elements 换成 vector.shuffle 二叉树"),
    ("lower-vector-multi-reduction", "vector.multi_reduction 展开成 vector.reduction / arith（选项 lowering-strategy=inner-parallel|inner-reduction）"),
    ("lower-quant-ops", "quant.qcast / dcast 展开成 arith（每通道、sub-channel 用 linalg.generic；无秩张量经 shape 方言摊平）"),
    ("wrap-emitc-func-in-class", "emitc.func 包成 emitc.class：参数与用到的全局变量变成字段（选项 func-name，缺省 operator()）"),
    ("convert-elementwise-to-linalg", "有秩张量上的逐元素 op 换成 linalg.generic"),
    ("convert-math-to-funcs", "math.ipowi / fpowi / ctlz 换成调用模块里新建的软件实现（选项 min-width-of-fpowi-exponent、convert-ctlz）"),
    ("scf-parallel-loop-tiling", "最内层 scf.parallel 分块成两层（选项 parallel-loop-tile-sizes=a,b,..、no-min-max-bounds）"),
    ("affine-simplify-with-bounds", "用基数乘积相等化简 affine.delinearize_index / linearize_index 对"),
    ("remove-dead-values", "按活性分析删掉没用的值、函数参数与返回值（选项 canonicalize）"),
    ("scf-for-loop-canonicalization", "结合循环范围化简 affine.min / max，dim 的源是保形状的 scf.for 迭代参数 / 结果时改成 init"),
    ("resolve-shaped-type-result-dims", "tensor.dim / memref.dim 换成由定义 op 推出的大小"),
    ("resolve-ranked-shaped-type-result-dims", "同 resolve-shaped-type-result-dims"),
    ("linalg-fold-unit-extent-dims", "去掉 linalg / tensor op 里长度为 1 的维（选项 use-rank-reducing-slices）"),
    ("math-expand-ops", "math op 展开成更基本的 arith / math op；选项 ops（逗号分隔的助记符，空为全部）"),
    ("one-shot-bufferize", "张量 op 改写成 memref 上的 op（选项 copy-before-write、dialect-filter=a,b、unknown-type-conversion=..、buffer-alignment=N 等）"),
    ("affine-super-vectorize", "affine 循环超向量化（virtual-vector-size、test-fastest-varying、vectorize-reductions）"),
    ("linalg-inline-scalar-operands", "linalg.generic 中常量 map 的输入内联进函数体"),
    ("linalg-fold-into-elementwise", "linalg.transpose / broadcast 折进使用它的 linalg.elementwise"),
    ("linalg-fuse-elementwise-ops", "逐元素 linalg.generic 的生产者—消费者融合"),
    ("linalg-morph-ops", "linalg op 形态互换（选项 named-to-category、category-to-named、named-to-generic、category-to-generic、generic-to-named、generic-to-category）"),
];

/// 各 pass 的名字（`--pass-pipeline` 与它们互斥）
const PASS_NAMES: [&str; PASSES.len()] = {
    let mut out = [""; PASSES.len()];
    let mut i = 0;
    while i < PASSES.len() {
        out[i] = PASSES[i].0;
        i += 1;
    }
    out
};

/// 命令行：`Cli` 加上每个 pass 一个参数
fn command() -> clap::Command {
    PASSES.iter().fold(Cli::command(), |c, (name, help)| {
        c.arg(
            clap::Arg::new(*name)
                .long(*name)
                .help(*help)
                .value_name("选项")
                .num_args(0..=1)
                .require_equals(true)
                .default_missing_value("")
                .action(clap::ArgAction::Append)
                .conflicts_with("pass_pipeline"),
        )
    })
}

/// 整理好的选项
struct Options {
    input: Option<String>,
    output: Option<String>,
    /// 单独给出的 pass，按命令行顺序：（名字，选项）
    passes: Vec<(String, String)>,
    pipeline: Option<String>,
    generic: bool,
    debuginfo: bool,
    nameloc_as_prefix: bool,
    local_scope: bool,
    skip_regions: bool,
    no_implicit_module: bool,
    split: bool,
    single_thread: bool,
    timing: bool,
    verify: bool,
    /// 解析后、管线跑完后做全局校验
    verify_ir: bool,
    verify_roundtrip: bool,
    /// `--target` 定的机器
    machine: Option<Machine>,
    /// 出机器码：`-c` / `-S`
    emit: Option<Emit>,
}

/// 管线跑完后写什么
#[derive(Clone, Copy, PartialEq, Eq)]
enum Emit {
    Object,
    Asm,
}

impl Options {
    /// 单独给出的 pass 按它们在命令行上的位置排序
    fn new(cli: Cli, m: &ArgMatches) -> Result<Self, String> {
        let mut passes: Vec<(usize, String, String)> = Vec::new();
        for id in PASS_NAMES {
            let (Some(idx), Some(vals)) = (m.indices_of(id), m.get_many::<String>(id)) else { continue };
            passes.extend(idx.zip(vals).map(|(i, v)| (i, id.to_string(), v.trim_matches('"').to_string())));
        }
        passes.sort_by_key(|p| p.0);
        let machine = match &cli.target {
            Some(t) => Some(Machine::new(t, cli.march.as_deref(), cli.mabi.as_deref())?),
            None if cli.march.is_some() || cli.mabi.is_some() => return Err("-march / -mabi 要和 --target 一起给".to_string()),
            None => None,
        };
        let emit = match (cli.object, cli.asm) {
            (true, _) => Some(Emit::Object),
            (_, true) => Some(Emit::Asm),
            _ => None,
        };
        if emit.is_some() && machine.is_none() {
            return Err("-c / -S 要用 --target 给出目标".to_string());
        }
        if emit.is_some() && (cli.split || cli.verify) {
            return Err("-c / -S 不能与 --split-input-file、--verify-diagnostics 同用".to_string());
        }
        Ok(Options {
            input: cli.input,
            output: cli.output,
            passes: passes.into_iter().map(|(_, n, o)| (n, o)).collect(),
            pipeline: cli.pass_pipeline,
            generic: cli.generic,
            debuginfo: cli.debuginfo,
            nameloc_as_prefix: cli.nameloc_as_prefix,
            local_scope: cli.local_scope,
            skip_regions: cli.skip_regions,
            no_implicit_module: cli.no_implicit_module,
            split: cli.split,
            single_thread: cli.single_thread,
            timing: cli.timing,
            verify: cli.verify,
            verify_ir: cli.verify_ir || cli.verify || cli.verify_each == Some(true),
            verify_roundtrip: cli.verify_roundtrip,
            machine,
            emit,
        })
    }
}

/// 按名字建 pass 的构造函数：名字、`k=v` 选项
type Ctor = for<'k> fn(&str, Vec<(&'k str, &'k str)>) -> Result<Box<dyn Pass<Exec>>, String>;

/// 没有选项的 pass 收到选项时报错
fn no_opts(name: &str, kv: &[(&str, &str)]) -> Result<(), String> {
    match kv.first() {
        Some((k, _)) => Err(format!("{name} 没有选项 {k}")),
        None => Ok(()),
    }
}

/// pass 注册表：名字 → 构造函数（每个 pass 一个小函数，代替一整个按名字分派的大 `match`）
fn registry<'n>() -> FnTable<&'n str, Ctor> {
    let mut t: FnTable<&'n str, Ctor> = FnTable::new();
    t.insert("canonicalize", |_, kv| {
        let mut level = RegionSimplify::default();
        let mut top_down = true;
        let mut cse = false;
        let mut max = None;
        for (k, v) in kv {
            match (k, v) {
                ("top-down", "true" | "1") => top_down = true,
                ("top-down", "false" | "0") => top_down = false,
                ("region-simplify", "normal") => level = RegionSimplify::Normal,
                ("region-simplify", "aggressive") => level = RegionSimplify::Aggressive,
                ("region-simplify", "disabled") => level = RegionSimplify::Disabled,
                ("cse-between-iterations", "true" | "1") => cse = true,
                ("cse-between-iterations", "false" | "0") => cse = false,
                ("max-iterations", "-1") => max = Some(usize::MAX),
                ("max-iterations", n) => max = Some(n.parse::<usize>().map_err(|_| format!("canonicalize 的 max-iterations 应是非负整数：{n}"))?),
                // 只是要求收敛（不收敛时报错）；这里的规范化总是跑到不动点
                ("test-convergence", "true" | "1" | "false" | "0") => {}
                _ => return Err(format!("canonicalize 不认识选项 {k}={v}")),
            }
        }
        let mut c = Canonicalize::new().region_simplify(level).top_down(top_down).cse_between_iterations(cse);
        if let Some(n) = max {
            c = c.max_iterations(n);
        }
        Ok(Box::new(c))
    });
    t.insert("cse", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(CommonSubexpressionElimination::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("trivial-dce", |name, kv| {
        let mut p = TrivialDeadCodeElimination::new();
        for (k, v) in &kv {
            p = match (*k, v.as_ref()) {
                ("recursive", "true" | "1") => p.recursive(true),
                ("recursive", "false" | "0") => p.recursive(false),
                ("remove-blocks", "true" | "1") => p.remove_blocks(true),
                ("remove-blocks", "false" | "0") => p.remove_blocks(false),
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：recursive=true|false、remove-blocks=true|false）")),
            };
        }
        Ok(Box::new(p))
    });
    t.insert("mem2reg", |_, kv| {
        for (k, v) in kv {
            match (k, v) {
                // 这里的 mem2reg 本来就不做 region 化简：只接受关掉
                ("region-simplify", "false" | "0") => {}
                _ => return Err(format!("mem2reg 不认识选项 {k}={v}（可用：region-simplify=false）")),
            }
        }
        Ok(Box::new(Mem2Reg::new()))
    });
    t.insert("sroa", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(Sroa::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("instcombine", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(InstCombine::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("gvn", |_, kv| {
        match kv.as_slice() {
            [] | [("ptr-bits", "64")] => Ok(Box::new(GlobalValueNumbering::<P64>::new()) as Box<dyn Pass<Exec>>),
            [("ptr-bits", "32")] => Ok(Box::new(GlobalValueNumbering::<P32>::new()) as Box<dyn Pass<Exec>>),
            _ => Err(String::from("gvn 只认选项 ptr-bits=32|64")),
        }
    });
    t.insert("llvm-const-copy-elim", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ConstantCopyElim::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("llvm-div-by-constant", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(DivByConstant::new()) as Box<dyn Pass<Exec>>)
    });
    #[cfg(any(feature = "dialect-x86", feature = "dialect-aarch64"))]
    t.insert("llvm-loop-vectorize", |_, kv| {
        match kv.as_slice() {
        #[cfg(feature = "dialect-aarch64")]
        [("target", "aarch64")] | [] => Ok(Box::new(LoopVectorize::aarch64()) as Box<dyn Pass<Exec>>),
        #[cfg(feature = "dialect-x86")]
        [("target", "x86")] => Ok(Box::new(LoopVectorize::x86()) as Box<dyn Pass<Exec>>),
        _ => Err(String::from("llvm-loop-vectorize 只认 target=aarch64|x86")),
    }
    });
    t.insert("llvm-switch-to-table", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(SwitchToTable::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("llvm-remat-constants", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(RematerializeConstants::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("llvm-stack-coloring", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(StackColoring::<P64>::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("llvm-float-const-pool", |_, kv| {
        match kv.as_slice() {
        [("target", "x86")] => Ok(Box::new(FloatConstantPool::new(PoolTarget::X86)) as Box<dyn Pass<Exec>>),
        [] | [("target", "aarch64")] => Ok(Box::new(FloatConstantPool::new(PoolTarget::Aarch64)) as Box<dyn Pass<Exec>>),
        _ => Err(String::from("llvm-float-const-pool 只认选项 target=aarch64|x86")),
    }
    });
    t.insert("llvm-constraint-elim", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ConstraintElimination::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("llvm-indvars", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(IndVarSimplify::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("llvm-licm", |_, kv| {
        match kv.as_slice() {
            [] | [("ptr-bits", "64")] => Ok(Box::new(LoopHoist::<P64>::new()) as Box<dyn Pass<Exec>>),
            [("ptr-bits", "32")] => Ok(Box::new(LoopHoist::<P32>::new()) as Box<dyn Pass<Exec>>),
            _ => Err(String::from("llvm-licm 只认选项 ptr-bits=32|64")),
        }
    });
    t.insert("llvm-tailcallelim", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(TailCallElim::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("llvm-loop-rotate", |_, kv| {
        let mut p = LoopRotate::new();
        for (k, v) in kv {
            p = match k {
                "max-header" => p.max_header(v.parse().map_err(|_| format!("llvm-loop-rotate 的 max-header 应是整数：{v}"))?),
                _ => return Err(format!("llvm-loop-rotate 不认识选项 {k}={v}")),
            };
        }
        Ok(Box::new(p) as Box<dyn Pass<Exec>>)
    });
    // 流水线最后那遍只改出口用处的 LoopRotate（rustc 后端 target.rs 的 `LoopRotate::new().exit_uses_only()`）
    t.insert("llvm-loop-exit-iv", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(LoopRotate::new().exit_uses_only()) as Box<dyn Pass<Exec>>)
    });
    t.insert("llvm-loop-unroll", |_, kv| {
        let mut p = LoopUnroll::new();
        for (k, v) in kv {
            p = match k {
                "max-trip" => p.max_trip(v.parse().map_err(|_| format!("llvm-loop-unroll 的 max-trip 应是整数：{v}"))?),
                "threshold" => p.threshold(v.parse().map_err(|_| format!("llvm-loop-unroll 的 threshold 应是整数：{v}"))?),
                "trial-threshold" => p.trial_threshold(v.parse().map_err(|_| format!("llvm-loop-unroll 的 trial-threshold 应是整数：{v}"))?),
                _ => return Err(format!("llvm-loop-unroll 不认识选项 {k}={v}")),
            };
        }
        Ok(Box::new(p) as Box<dyn Pass<Exec>>)
    });
    t.insert("llvm-sroa", |_, kv| {
        match kv.as_slice() {
            [] | [("ptr-bits", "64")] => Ok(Box::new(ScalarReplacementOfAggregates::<P64>::new()) as Box<dyn Pass<Exec>>),
            [("ptr-bits", "32")] => Ok(Box::new(ScalarReplacementOfAggregates::<P32>::new()) as Box<dyn Pass<Exec>>),
            _ => Err(String::from("llvm-sroa 只认选项 ptr-bits=32|64")),
        }
    });
    #[cfg(feature = "dialect-aarch64")]
    t.insert("aarch64-sched", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(Aarch64Sched::new()) as Box<dyn Pass<Exec>>)
    });
    #[cfg(feature = "dialect-x86")]
    t.insert("x86-sched", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(X86Sched::new()) as Box<dyn Pass<Exec>>)
    });
    #[cfg(feature = "dialect-aarch64")]
    t.insert("aarch64-peephole", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(Aarch64Peephole::new()) as Box<dyn Pass<Exec>>)
    });
    #[cfg(feature = "dialect-aarch64")]
    t.insert("aarch64-ext-elim", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(Aarch64ExtElim::new()) as Box<dyn Pass<Exec>>)
    });
    #[cfg(feature = "dialect-x86")]
    t.insert("x86-ext-elim", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(X86ExtElim::new()) as Box<dyn Pass<Exec>>)
    });
    #[cfg(feature = "dialect-aarch64")]
    t.insert("aarch64-post-ra", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(Aarch64PostRa::new()) as Box<dyn Pass<Exec>>)
    });
    #[cfg(feature = "dialect-aarch64")]
    t.insert("aarch64-post-ra-peephole", |name, kv| no_opts(name, &kv).map(|()| Box::new(Aarch64PostRaPeephole::new()) as Box<dyn Pass<Exec>>));
    #[cfg(feature = "dialect-riscv")]
    t.insert("riscv-sched", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(RiscvSched::new()) as Box<dyn Pass<Exec>>)
    });
    #[cfg(feature = "dialect-riscv")]
    t.insert("riscv-regalloc", |name, kv| riscv_alloc(name, &kv, AllocPass::Alloc));
    #[cfg(feature = "dialect-aarch64")]
    t.insert("aarch64-regalloc", |name, kv| fast_only(name, &kv).map(|fast| AllocPass::Alloc.of(|| Aarch64RegAlloc::new().fast(fast))));
    #[cfg(feature = "dialect-x86")]
    t.insert("x86-regalloc", |name, kv| fast_only(name, &kv).map(|fast| AllocPass::Alloc.of(|| X86RegAlloc::new().fast(fast))));
    t.insert("pre-regalloc", |name, kv| around_alloc(name, &kv, AllocPass::Pre));
    t.insert("regalloc-only", |name, kv| around_alloc(name, &kv, AllocPass::Only));
    t.insert("dead-slot-elim", |name, kv| around_alloc(name, &kv, AllocPass::DeadSlots));
    t.insert("post-ra-forward", |name, kv| around_alloc(name, &kv, AllocPass::Forward));
    #[cfg(feature = "dialect-riscv")]
    t.insert("riscv-const-pool", |name, kv| {
        let (mut bases, mut rest) = (Vec::new(), Vec::new());
        for &(k, v) in &kv {
            if k != "bases" {
                rest.push((k, v));
                continue;
            }
            bases = pool_bases(name, k, v)?;
        }
        riscv_target(name, &rest).map(|(rv32, _, _)| if rv32 { Box::new(RiscvConstPool::<Rv32>::new(&bases)) as Box<dyn Pass<Exec>> } else { Box::new(RiscvConstPool::<Rv64>::new(&bases)) as Box<dyn Pass<Exec>> })
    });
    t.insert("convert-arith-to-amdgpu", |name, kv| {
        let (mut sat, mut rtz) = (false, false);
        let mut rest = Vec::new();
        for &(k, v) in &kv {
            match (k, flag(v)) {
                ("saturate-fp8-truncf", Some(b)) => sat = b,
                ("allow-packed-f16-round-to-zero", Some(b)) => rtz = b,
                _ => rest.push((k, v)),
            }
        }
        chipset(name, &rest).map(|c| Box::new(ArithToAmdgpu::new(c, sat, rtz)) as Box<dyn Pass<Exec>>)
    });
    t.insert("amdgpu-maskedload-to-load", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(AmdgpuMaskedloadToLoad::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("amdgpu-resolve-strided-metadata", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(AmdgpuResolveStridedMetadata::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("nvgpu-optimize-shared-memory", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(NvgpuOptimizeSharedMemory::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-amdgpu-to-rocdl", |name, kv| {
        chipset(name, &kv).map(|c| Box::new(AmdgpuToRocdl::new(c)) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-gpu-to-rocdl", |name, kv| {
        gpu_to_rocdl(name, &kv).map(|p| Box::new(p) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-gpu-to-nvvm", |name, kv| {
        gpu_to_nvvm(name, &kv).map(|p| Box::new(p) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-math-to-xevm", |name, kv| {
        math_to_xevm(name, &kv).map(|p| Box::new(p) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-xevm-to-llvm", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(XevmToLlvm::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("gpu-to-llvm", |name, kv| {
        gpu_to_llvm(name, &kv).map(|p| Box::new(p) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-nvgpu-to-nvvm", |_, _| {
        Ok(Box::new(mlirpass::NvgpuToNvvm::new(LlvmTypes::default())) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-nvvm-to-llvm", |_, _| {
        Ok(Box::new(mlirpass::NvvmToLlvm::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-xegpu-to-xevm", |name, kv| {
        xegpu_to_xevm(name, &kv).map(|p| Box::new(p) as Box<dyn Pass<Exec>>)
    });
    #[cfg(feature = "dialect-x86")]
    t.insert("convert-vector-to-amx", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(mlirpass::VectorToAmx::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("arm-sme-vector-legalization", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(mlirpass::ArmSmeVectorLegalization::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("llvm-add-comdats", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(mlirpass::AddComdats::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("lower-vector-mask", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(mlirpass::LowerVectorMask::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("arm-sve-legalize-vector-storage", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(mlirpass::ArmSveLegalizeVectorStorage::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("arm-sme-outer-product-fusion", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(mlirpass::ArmSmeOuterProductFusion::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("enable-arm-streaming", |name, kv| {
        enable_arm_streaming(name, &kv).map(|p| Box::new(p) as Box<dyn Pass<Exec>>)
    });
    t.insert("amdgpu-emulate-atomics", |name, kv| {
        chipset(name, &kv).map(|c| Box::new(AmdgpuEmulateAtomics::new(c)) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-arith-to-llvm", |name, kv| {
        llvm_types(name, &kv, &[]).map(|(t, _)| Box::new(ArithToLlvm::new(t)) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-cf-to-llvm", |name, kv| {
        llvm_types(name, &kv, &[]).map(|(t, _)| Box::new(CfToLlvm::new(t)) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-complex-to-llvm", |name, kv| {
        let mut range = ComplexRange::default();
        for (k, v) in kv {
            range = match (k, v) {
                ("complex-range", "improved") => ComplexRange::Improved,
                ("complex-range", "basic") => ComplexRange::Basic,
                ("complex-range", "none") => ComplexRange::None,
                _ => return Err(format!("{name} 不认识选项 {k}={v}")),
            };
        }
        Ok(Box::new(ComplexToLlvm::new(LlvmTypes::default(), range)) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-complex-to-standard", |name, kv| {
        let mut range = ComplexRange::Improved;
        for (k, v) in kv {
            range = match (k, v) {
                ("complex-range", "improved") => ComplexRange::Improved,
                ("complex-range", "basic") => ComplexRange::Basic,
                ("complex-range", "none") => ComplexRange::None,
                _ => return Err(format!("{name} 不认识选项 {k}={v}")),
            };
        }
        Ok(Box::new(ComplexToStandard::new(range)) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-func-to-llvm", |name, kv| {
        llvm_types(name, &kv, &["use-bare-ptr-memref-call-conv"]).map(|(t, f)| Box::new(FuncToLlvm::new(t).bare_ptr_call_conv(f.contains(&"use-bare-ptr-memref-call-conv"))) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-index-to-llvm", |name, kv| {
        llvm_types(name, &kv, &[]).map(|(t, _)| Box::new(IndexToLlvm::new(t)) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-math-to-llvm", |name, kv| {
        let mut approximate = true;
        for (k, v) in kv {
            match (k, flag(v)) {
                ("approximate-log1p", Some(b)) => approximate = b,
                _ => return Err(format!("{name} 不认识选项 {k}={v}")),
            }
        }
        Ok(Box::new(MathToLlvm::with_options(LlvmTypes::default(), approximate)))
    });
    t.insert("convert-math-to-libm", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(MathToLibm::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-scf-to-cf", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ScfToCf::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-ub-to-llvm", |name, kv| {
        llvm_types(name, &kv, &[]).map(|(t, _)| Box::new(UbToLlvm::new(t)) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-to-llvm", |name, kv| {
        let mut filter: Vec<&str> = Vec::new();
        let mut rest = Vec::new();
        for &(k, v) in &kv {
            match k {
                "filter-dialects" => filter.extend(v.split(',').map(str::trim).filter(|s| !s.is_empty())),
                "dynamic" | "allow-pattern-rollback" => {
                    flag(v).ok_or_else(|| format!("{name} 的 {k} 应是 true / false：{v}"))?;
                }
                _ => rest.push((k, v)),
            }
        }
        let (t, _) = llvm_types(name, &rest, &[])?;
        ConvertToLlvm::new(t).filter_dialects(&filter).map(|p| Box::new(p) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-vector-to-llvm", |name, kv| {
        let names = ["reassociate-fp-reductions", "force-32bit-vector-indices", "use-vector-alignment", "enable-gep-inbounds-nuw", "vector-contract-lowering", "vector-transpose-lowering"];
        let mut o = VectorToLlvmOptions::default();
        for (k, v) in &kv {
            match (*k, *v) {
                ("vector-contract-lowering", "dot") => o.contract_to_llvm_intr = false,
                ("vector-contract-lowering", "llvmintr") => o.contract_to_llvm_intr = true,
                ("vector-transpose-lowering", "eltwise") => o.transpose_to_llvm_intr = false,
                ("vector-transpose-lowering", "llvmintr") => o.transpose_to_llvm_intr = true,
                ("vector-contract-lowering" | "vector-transpose-lowering", _) => return Err(format!("{name} 的 {k}={v} 还没实现（可用：dot / eltwise、llvmintr）")),
                _ => {}
            }
            if matches!(*k, "vector-contract-lowering" | "vector-transpose-lowering") {
                continue;
            }
            let Some(on) = flag(v) else { return Err(format!("{name} 的 {k} 应是 true / false：{v}")) };
            match *k {
                "reassociate-fp-reductions" => o.reassociate_fp_reductions = on,
                "force-32bit-vector-indices" => o.force_32bit_vector_indices = on,
                "use-vector-alignment" => o.use_vector_alignment = on,
                "enable-gep-inbounds-nuw" => o.enable_gep_inbounds_nuw = on,
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：{}）", names.join("、"))),
            }
        }
        Ok(Box::new(VectorToLlvm::new(LlvmTypes::default(), o)) as Box<dyn Pass<Exec>>)
    });
    t.insert("expand-strided-metadata", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ExpandStridedMetadata::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("finalize-memref-to-llvm", |name, kv| {
        llvm_types(name, &kv, &["use-aligned-alloc", "use-generic-functions"]).map(|(t, f)| {
        Box::new(MemRefToLlvm::new(t).use_aligned_alloc(f.contains(&"use-aligned-alloc")).use_generic_functions(f.contains(&"use-generic-functions"))) as Box<dyn Pass<Exec>>
    })
    });
    t.insert("lower-affine", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(AffineToScf::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("reconcile-unrealized-casts", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ReconcileUnrealizedCasts::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("llvm-request-c-wrappers", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(RequestCWrappers::new()) as Box<dyn Pass<Exec>>)
    });
    #[cfg(feature = "dialect-riscv")]
    t.insert("convert-llvm-to-riscv", |name, kv| {
        riscv_target(name, &kv).map(|(rv32, abi, fpu)| {
        if rv32 { Box::new(LlvmToRiscv::rv32_with(abi).fpu(fpu)) as Box<dyn Pass<Exec>> } else { Box::new(LlvmToRiscv::rv64_with(abi).fpu(fpu)) as Box<dyn Pass<Exec>> }
    })
    });
    #[cfg(feature = "dialect-riscv")]
    t.insert("convert-arith-to-riscv", |name, kv| {
        riscv_target(name, &kv).map(|(rv32, abi, _)| {
        if rv32 { Box::new(ArithToRiscv::rv32_with(abi)) as Box<dyn Pass<Exec>> } else { Box::new(ArithToRiscv::rv64_with(abi)) as Box<dyn Pass<Exec>> }
    })
    });
    #[cfg(feature = "dialect-aarch64")]
    t.insert("convert-llvm-to-aarch64", |name, kv| {
        let mut darwin = false;
        for (k, v) in kv {
            match k {
                "darwin" => darwin = flag(v).ok_or_else(|| format!("{name} 的 {k} 应是 true / false：{v}"))?,
                _ => return Err(format!("{name} 没有选项 {k}")),
            }
        }
        Ok(if darwin { Box::new(LlvmToAarch64::darwin()) as Box<dyn Pass<Exec>> } else { Box::new(LlvmToAarch64::new()) })
    });
    #[cfg(feature = "dialect-x86")]
    t.insert("convert-llvm-to-x86", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(LlvmToX86::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("shard-partition", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(mliruno::pass::ShardPartition::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("tosa-layerwise-constant-fold", |name, kv| {
        let mut aggressive = false;
        for &(k, v) in &kv {
            match k {
                "aggressive-reduce-constant" => aggressive = flag(v).ok_or_else(|| format!("{name} 的 {k} 应是 true / false：{v}"))?,
                _ => return Err(format!("{name} 不认识选项 {k}")),
            }
        }
        Ok(Box::new(TosaLayerwiseConstantFold::new(aggressive)) as Box<dyn Pass<Exec>>)
    });
    t.insert("gpu-map-parallel-loops", |name, kv| {
        let mut policy = MappingPolicy::OutermostFirst;
        for &(k, v) in &kv {
            match k {
                "mapping-policy" => policy = MappingPolicy::parse(v).ok_or_else(|| format!("{name} 的 mapping-policy 不认识 {v}"))?,
                _ => return Err(format!("{name} 不认识选项 {k}（可用：mapping-policy）")),
            }
        }
        Ok(Box::new(GpuMapParallelLoops::new(policy)) as Box<dyn Pass<Exec>>)
    });
    let ctor_nvvm_attach_target: Ctor = |name, kv| {
        let kind = match name {
            "nvvm-attach-target" => TargetKind::Nvvm,
            "rocdl-attach-target" => TargetKind::Rocdl,
            _ => TargetKind::Xevm,
        };
        let mut p = AttachTarget::new(kind);
        for (k, v) in &kv {
            p = p.option(k, v.as_ref())?;
        }
        Ok(Box::new(p) as Box<dyn Pass<Exec>>)
    };
    t.insert("nvvm-attach-target", ctor_nvvm_attach_target);
    t.insert("rocdl-attach-target", ctor_nvvm_attach_target);
    t.insert("xevm-attach-target", ctor_nvvm_attach_target);
    t.insert("xegpu-blocking", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(XeGPUBlocking::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("xegpu-wg-to-sg-distribute", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(XeGPUWgToSgDistribute::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("xegpu-vector-linearize", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(XeGPUVectorLinearize::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("xegpu-optimize-peephole", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(XeGPUPeepholeOptimizer::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-vector-to-gpu", |name, kv| {
        let mut nv = false;
        for &(k, v) in &kv {
            match k {
                "use-nvgpu" => nv = flag(v).ok_or_else(|| format!("{name} 的 use-nvgpu 要 true / false"))?,
                _ => return Err(format!("{name} 不认识选项 {k}（可用：use-nvgpu）")),
            }
        }
        Ok(Box::new(VectorToGpu::new(nv)) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-vector-to-xegpu", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(VectorToXeGPU::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("tosa-to-mlprogram", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(TosaToMLProgram::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("tosa-to-linalg", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(TosaToLinalg::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("tosa-to-tensor", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(TosaToTensor::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("tosa-arith-const-to-tosa-const", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(TosaArithConstantToTosaConst::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("tosa-convert-integer-type-to-signless", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(TosaConvertIntegerTypeToSignless::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("tosa-downgrade-1-1-to-1-0", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(TosaDowngrade1p1To1p0::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("tosa-optional-decompositions", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(TosaOptionalDecompositions::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("symbol-dce", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(SymbolDce::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("ensure-debug-info-scope-on-llvm-func", |name, kv| {
        let mut p = DiScopeForLlvmFunc::new();
        for (k, v) in &kv {
            p = match (*k, *v) {
                ("emission-kind", "None") => p.emission_kind("None"),
                ("emission-kind", "Full") => p.emission_kind("Full"),
                ("emission-kind", "LineTablesOnly") => p.emission_kind("LineTablesOnly"),
                ("emission-kind", "DebugDirectivesOnly") => p.emission_kind("DebugDirectivesOnly"),
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：emission-kind=None|Full|LineTablesOnly|DebugDirectivesOnly）")),
            };
        }
        Ok(Box::new(p))
    });
    t.insert("drop-equivalent-buffer-results", |name, kv| {
        let mut modify = false;
        for (k, v) in kv {
            match k {
                "modify-public-functions" => modify = flag(v).ok_or_else(|| format!("{name} 的 {k} 应是 true / false：{v}"))?,
                _ => return Err(format!("{name} 没有选项 {k}")),
            }
        }
        Ok(Box::new(DropEquivalentBufferResults::new(modify)) as Box<dyn Pass<Exec>>)
    });
    t.insert("eliminate-empty-tensors", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(EliminateEmptyTensors::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("bufferization-lower-deallocations", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(LowerDeallocations::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("buffer-deallocation-simplification", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(BufferDeallocationSimplification::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("scf-forall-to-for", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ForallToForLoop::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("scf-forall-to-parallel", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ForallToParallelLoop::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("scf-parallel-for-to-nested-fors", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ParallelForToNestedFors::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("scf-for-to-while", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ForToWhileLoop::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("static-memory-planner-analysis", |name, kv| {
        let (mut algorithm, mut arena) = (MemoryPlannerAlgorithm::Trivial, ArenaMode::Allocate);
        for (k, v) in &kv {
            match *k {
                "algorithm" => algorithm = MemoryPlannerAlgorithm::parse(v)?,
                "arena-mode" => arena = ArenaMode::parse(v)?,
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：algorithm、arena-mode）")),
            }
        }
        Ok(Box::new(StaticMemoryPlanner::new(algorithm, arena)) as Box<dyn Pass<Exec>>)
    });
    t.insert("expand-realloc", |name, kv| {
        let mut emit = true;
        for (k, v) in &kv {
            match *k {
                "emit-deallocs" => emit = flag(v).ok_or_else(|| format!("{name} 的 {k} 应是 true / false：{v}"))?,
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：emit-deallocs）")),
            }
        }
        Ok(Box::new(ExpandRealloc::new(emit)) as Box<dyn Pass<Exec>>)
    });
    t.insert("empty-tensor-to-alloc-tensor", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(EmptyTensorToAllocTensor::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("buffer-loop-hoisting", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(BufferLoopHoisting::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("buffer-results-to-out-params", |name, kv| {
        let mut p = BufferResultsToOutParams::default();
        for (k, v) in kv {
            let on = flag(v).ok_or_else(|| format!("{name} 的 {k} 应是 true / false：{v}"))?;
            match k {
                "add-result-attribute" => p.add_result_attribute = on,
                "hoist-static-allocs" => p.hoist_static_allocs = on,
                "hoist-dynamic-allocs" => p.hoist_dynamic_allocs = on,
                "modify-public-functions" => p.modify_public_functions = on,
                _ => return Err(format!("{name} 没有选项 {k}")),
            }
        }
        Ok(Box::new(p) as Box<dyn Pass<Exec>>)
    });
    t.insert("linalg-generalize-named-ops", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(LinalgGeneralize::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("linalg-specialize-generic-ops", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(LinalgMorph::specialize()) as Box<dyn Pass<Exec>>)
    });
    t.insert("linalg-inline-scalar-operands", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(LinalgInlineScalarOperands::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("linalg-fold-into-elementwise", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(LinalgFoldIntoElementwise::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("affine-expand-index-ops", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(AffineExpandIndexOps::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("affine-expand-index-ops-as-affine", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(AffineExpandIndexOps::as_affine()) as Box<dyn Pass<Exec>>)
    });
    t.insert("scf-for-loop-range-folding", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ForLoopRangeFolding::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("scf-for-loop-specialization", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ForLoopSpecialization::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("scf-parallel-loop-specialization", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ParallelLoopSpecialization::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("set-llvm-module-datalayout", |name, kv| {
        let mut layout = String::new();
        for &(k, v) in &kv {
            match k {
                "data-layout" => layout = v.to_string(),
                _ => return Err(format!("{name} 不认识选项 {k}（可用：data-layout）")),
            }
        }
        Ok(Box::new(SetLlvmModuleDataLayout::new(layout)) as Box<dyn Pass<Exec>>)
    });
    t.insert("shape-to-shape-lowering", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ShapeToShapeLowering::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("scf-for-loop-peeling", |name, kv| {
        let (mut front, mut skip) = (false, true);
        for &(k, v) in &kv {
            match k {
                "peel-front" => front = flag(v).ok_or_else(|| format!("{name} 的 peel-front 要 true / false"))?,
                "skip-partial" => skip = flag(v).ok_or_else(|| format!("{name} 的 skip-partial 要 true / false"))?,
                _ => return Err(format!("{name} 不认识选项 {k}（可用：peel-front、skip-partial）")),
            }
        }
        Ok(Box::new(ForLoopPeeling::new(front, skip)) as Box<dyn Pass<Exec>>)
    });
    t.insert("duplicate-function-elimination", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(DuplicateFunctionElimination::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-async-to-llvm", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ConvertAsyncToLlvm::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("async-parallel-for", |name, kv| {
        let (mut dispatch, mut workers, mut min_task) = (true, 8i32, 1000i32);
        for &(k, v) in &kv {
            let bad = || format!("{name} 的 {k} 取值不对：{v}");
            match k {
                "async-dispatch" => dispatch = flag(v).ok_or_else(bad)?,
                "num-workers" => workers = v.parse().map_err(|_| bad())?,
                "min-task-size" => min_task = v.parse().map_err(|_| bad())?,
                _ => return Err(format!("{name} 不认识选项 {k}（可用：async-dispatch、num-workers、min-task-size）")),
            }
        }
        Ok(Box::new(AsyncParallelFor::new(dispatch, workers, min_task)) as Box<dyn Pass<Exec>>)
    });
    t.insert("async-to-async-runtime", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(AsyncToAsyncRuntime::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("async-func-to-async-runtime", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(AsyncFuncToAsyncRuntime::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("control-flow-sink", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ControlFlowSink::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("affine-loop-unroll", |name, kv| {
        let mut p = AffineLoopUnroll::new();
        for &(k, v) in &kv {
            let bad = || format!("{name} 的 {k} 取值不对：{v}");
            p = match k {
                "unroll-factor" => p.factor(v.parse().map_err(|_| bad())?),
                "unroll-up-to-factor" => p.up_to_factor(flag(v).ok_or_else(bad)?),
                "unroll-num-reps" => p.reps(v.parse().map_err(|_| bad())?),
                "unroll-full-threshold" => p.full_threshold(v.parse().map_err(|_| bad())?),
                "cleanup-unroll" => p.cleanup(flag(v).ok_or_else(bad)?),
                _ => return Err(format!("{name} 不认识选项 {k}（可用：unroll-factor、unroll-up-to-factor、unroll-num-reps、unroll-full-threshold、cleanup-unroll）")),
            };
        }
        Ok(Box::new(p) as Box<dyn Pass<Exec>>)
    });
    t.insert("affine-loop-normalize", |name, kv| {
        let mut promote = false;
        for &(k, v) in &kv {
            match k {
                "promote-single-iter" => promote = flag(v).ok_or_else(|| format!("{name} 的 promote-single-iter 要 true / false"))?,
                _ => return Err(format!("{name} 不认识选项 {k}（可用：promote-single-iter）")),
            }
        }
        Ok(Box::new(AffineLoopNormalize::new().promote_single_iter(promote)) as Box<dyn Pass<Exec>>)
    });
    t.insert("affine-loop-invariant-code-motion", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(AffineLoopInvariantCodeMotion::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("affine-fold-memref-alias-ops", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(AffineFoldMemRefAliasOps::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("fold-memref-alias-ops", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(FoldMemRefAliasOps::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("promote-buffers-to-stack", |name, kv| {
        let mut p = PromoteBuffersToStack::new();
        for (k, v) in &kv {
            p = match (*k, v.parse::<u64>()) {
                ("max-alloc-size-in-bytes", Ok(n)) => p.max_alloc_size_in_bytes(n),
                ("max-rank-of-allocated-memref", Ok(n)) => p.max_rank_of_allocated_memref(n as usize),
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：max-alloc-size-in-bytes=N、max-rank-of-allocated-memref=N）")),
            };
        }
        Ok(Box::new(p))
    });
    t.insert("arith-expand", |name, kv| {
        let mut o = ExpandOptions::default();
        for (k, v) in &kv {
            let on = flag(v).ok_or_else(|| format!("{name} 的 {k} 应是 true / false：{v}"))?;
            match *k {
                "include-bf16" => o.bf16 = on,
                "include-f8e8m0" => o.f8e8m0 = on,
                "include-f4e2m1" => o.f4e2m1 = on,
                "include-flush-denormals" => o.flush_denormals = on,
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：include-bf16、include-f8e8m0、include-f4e2m1、include-flush-denormals）")),
            }
        }
        Ok(Box::new(ArithExpand::new(o)))
    });
    t.insert("linalg-block-pack-matmul", |name, kv| {
        let mut o = BlockPackOptions::default();
        let list = |k: &str, v: &str| v.split(',').map(|x| x.trim().parse::<i64>()).collect::<Result<Vec<_>, _>>().map_err(|_| format!("{name} 的 {k} 应是逗号分隔的整数：{v}"));
        for (k, v) in &kv {
            let on = || flag(v).ok_or_else(|| format!("{name} 的 {k} 应是 true / false：{v}"));
            match *k {
                "block-factors" => o.block_factors = list(k, v)?,
                "mnk-padded-multiples" => o.mnk_padded_multiples = list(k, v)?,
                "mnk-order" => o.mnk_order = list(k, v)?,
                "allow-padding" => o.allow_padding = on()?,
                "lhs-transpose-outer-blocks" => o.lhs_transpose_outer_blocks = on()?,
                "lhs-transpose-inner-blocks" => o.lhs_transpose_inner_blocks = on()?,
                "rhs-transpose-outer-blocks" => o.rhs_transpose_outer_blocks = on()?,
                "rhs-transpose-inner-blocks" => o.rhs_transpose_inner_blocks = on()?,
                _ => return Err(format!("{name} 不认识选项 {k}={v}")),
            }
        }
        Ok(Box::new(LinalgBlockPackMatmul::new(o)))
    });
    t.insert("scalarize-single-element-tensor-return", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ScalarizeSingleElementTensorReturn::default()) as Box<dyn Pass<Exec>>)
    });
    t.insert("memref-expand", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(MemRefExpand) as Box<dyn Pass<Exec>>)
    });
    t.insert("optimize-allocation-liveness", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(OptimizeAllocationLiveness::default()) as Box<dyn Pass<Exec>>)
    });
    t.insert("buffer-hoisting", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(BufferHoisting::default()) as Box<dyn Pass<Exec>>)
    });
    t.insert("arith-emulate-unsupported-floats", |name, kv| {
        let (mut sources, mut target) = (Vec::new(), "");
        for (k, v) in &kv {
            match *k {
                "source-types" => sources.extend(v.split(',').map(str::trim).filter(|s| !s.is_empty())),
                "target-type" => target = v,
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：source-types、target-type）")),
            }
        }
        ArithEmulateUnsupportedFloats::new(&sources, target).map(|p| Box::new(p) as Box<dyn Pass<Exec>>).map_err(|e| format!("{name}：{e}"))
    });
    t.insert("math-extend-to-supported-types", |name, kv| {
        let (mut extra, mut target) = (Vec::new(), "f32");
        for (k, v) in &kv {
            match *k {
                "extra-types" => extra.extend(v.split(',').map(str::trim).filter(|s| !s.is_empty())),
                "target-type" => target = v,
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：extra-types、target-type）")),
            }
        }
        MathExtendToSupportedTypes::new(&extra, target).map(|p| Box::new(p) as Box<dyn Pass<Exec>>).map_err(|e| format!("{name}：{e}"))
    });
    t.insert("math-uplift-to-fma", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(MathUpliftToFma::default()) as Box<dyn Pass<Exec>>)
    });
    t.insert("math-sincos-fusion", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(MathSincosFusion::default()) as Box<dyn Pass<Exec>>)
    });
    t.insert("simplify-depthwise-conv", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(SimplifyDepthwiseConv::default()) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-linalg-to-loops", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(LinalgToLoops::new(LoopKind::For)) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-linalg-to-affine-loops", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(LinalgToLoops::new(LoopKind::Affine)) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-linalg-to-parallel-loops", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(LinalgToLoops::new(LoopKind::Parallel)) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-linalg-to-std", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(LinalgToStandard::default()) as Box<dyn Pass<Exec>>)
    });
    t.insert("reify-result-shapes", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ReifyResultShapes::default()) as Box<dyn Pass<Exec>>)
    });
    t.insert("sparse-assembler", |name, kv| {
        let mut direct = false;
        for (k, v) in &kv {
            match *k {
                "direct-out" => direct = matches!(v.to_ascii_lowercase().as_str(), "true" | "1"),
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：direct-out）")),
            }
        }
        Ok(Box::new(SparseAssembler::new(direct)) as Box<dyn Pass<Exec>>)
    });
    t.insert("sparse-buffer-rewrite", |name, kv| {
        let mut init = false;
        for (k, v) in &kv {
            match *k {
                "enable-buffer-initialization" => init = matches!(v.to_ascii_lowercase().as_str(), "true" | "1"),
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：enable-buffer-initialization）")),
            }
        }
        Ok(Box::new(SparseBufferRewrite::new(init)) as Box<dyn Pass<Exec>>)
    });
    t.insert("generate-runtime-verification", |name, kv| {
        let mut verbose = 1;
        for (k, v) in &kv {
            match *k {
                "verbose-level" => verbose = v.parse().map_err(|_| format!("{name} 的 verbose-level 应是整数：{v}"))?,
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：verbose-level）")),
            }
        }
        Ok(Box::new(GenerateRuntimeVerification::new(verbose)) as Box<dyn Pass<Exec>>)
    });
    let ctor_ownership_based_buffer_deallocation: Ctor = |name, kv| {
        let mut private = false;
        for (k, v) in &kv {
            match *k {
                "private-function-dynamic-ownership" => private = flag(v).ok_or_else(|| format!("{name} 的 {k} 应是 true / false：{v}"))?,
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：private-function-dynamic-ownership）")),
            }
        }
        Ok(if name == "buffer-deallocation-pipeline" { Box::new(BufferDeallocationPipeline::new(private)) as Box<dyn Pass<Exec>> } else { Box::new(OwnershipBasedBufferDeallocation::new(private)) })
    };
    t.insert("ownership-based-buffer-deallocation", ctor_ownership_based_buffer_deallocation);
    t.insert("buffer-deallocation-pipeline", ctor_ownership_based_buffer_deallocation);
    t.insert("memref-elide-reinterpret-cast", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ElideReinterpretCast::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("arith-emulate-wide-int", |name, kv| {
        let mut widest = 32;
        for (k, v) in &kv {
            match *k {
                "widest-int-supported" => widest = v.parse().map_err(|_| format!("{name} 的 {k} 应是正整数：{v}"))?,
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：widest-int-supported）")),
            }
        }
        Ok(Box::new(ArithEmulateWideInt::new(widest)) as Box<dyn Pass<Exec>>)
    });
    t.insert("memref-emulate-wide-int", |name, kv| {
        let mut widest = 32;
        for (k, v) in &kv {
            match *k {
                "widest-int-supported" => widest = v.parse().map_err(|_| format!("{name} 的 {k} 应是正整数：{v}"))?,
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：widest-int-supported）")),
            }
        }
        Ok(Box::new(ArithEmulateWideInt::memref(widest)) as Box<dyn Pass<Exec>>)
    });
    t.insert("int-range-optimizations", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(IntRangeOptimizations::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("arith-unsigned-when-equivalent", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(UnsignedWhenEquivalent::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("arith-int-range-narrowing", |name, kv| {
        let mut widths = Vec::new();
        for (k, v) in &kv {
            match *k {
                "int-bitwidths-supported" => {
                    for w in v.split(',').filter(|w| !w.is_empty()) {
                        widths.push(w.trim().parse::<u32>().map_err(|_| format!("{name} 的 {k} 应是逗号分隔的位宽：{v}"))?);
                    }
                }
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：int-bitwidths-supported）")),
            }
        }
        Ok(Box::new(IntRangeNarrowing::new(widths)) as Box<dyn Pass<Exec>>)
    });
    t.insert("llvm-legalize-for-export", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(LegalizeForExport::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("llvm-use-default-visibility", |name, kv| {
        use mliruno::format::dialects::llvm::Visibility;
        let mut vis = Visibility::Default;
        for (k, v) in &kv {
            match (*k, *v) {
                ("visibility", "default") => vis = Visibility::Default,
                ("visibility", "hidden") => vis = Visibility::Hidden,
                ("visibility", "protected") => vis = Visibility::Protected,
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：visibility=default|hidden|protected）")),
            }
        }
        Ok(Box::new(UseDefaultVisibility::new(vis)) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-tensor-to-linalg", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(TensorToLinalg::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-math-to-emitc", |name, kv| {
        let mut target = mliruno::pass::LanguageTarget::C99;
        for (k, v) in &kv {
            match (*k, *v) {
                ("language-target", "c99") => target = mliruno::pass::LanguageTarget::C99,
                ("language-target", "cpp11") => target = mliruno::pass::LanguageTarget::Cpp11,
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：language-target=c99|cpp11）")),
            }
        }
        Ok(Box::new(MathToEmitC::new(target)) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-complex-to-libm", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ComplexToLibm::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-bufferization-to-memref", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(BufferizationToMemRef::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("fold-tensor-subset-ops", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(FoldTensorSubsetOps::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("flatten-memref", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(FlattenMemRefs::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("normalize-memrefs", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(NormalizeMemRefs::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-arith-to-apfloat", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ArithToApFloat::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-math-to-apfloat", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(MathToApFloat::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-arith-to-emitc", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ArithToEmitC::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-func-to-emitc", |name, kv| {
        let mut p = FuncToEmitC::new();
        for (k, v) in &kv {
            p = match *k {
                "lower-to-cpp" => p.lower_to_cpp(flag(v).ok_or_else(|| format!("{name} 的 lower-to-cpp 要 true / false"))?),
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：lower-to-cpp=true|false）")),
            };
        }
        Ok(Box::new(p))
    });
    t.insert("convert-memref-to-emitc", |name, kv| {
        let mut p = MemRefToEmitC::new();
        for (k, v) in &kv {
            p = match *k {
                "lower-to-cpp" => p.lower_to_cpp(flag(v).ok_or_else(|| format!("{name} 的 lower-to-cpp 要 true / false"))?),
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：lower-to-cpp=true|false）")),
            };
        }
        Ok(Box::new(p))
    });
    t.insert("convert-to-emitc", |name, kv| {
        let mut filter = Vec::new();
        let mut cpp = None;
        for (k, v) in &kv {
            match *k {
                "filter-dialects" => filter.extend(v.split(',').map(str::trim).filter(|d| !d.is_empty()).map(String::from)),
                "lower-to-cpp" => cpp = Some(flag(v).ok_or_else(|| format!("{name} 的 lower-to-cpp 要 true / false"))?),
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：filter-dialects=a,b、lower-to-cpp=true|false）")),
            }
        }
        ConvertToEmitC::new(&filter, cpp).map(|p| Box::new(p) as Box<dyn Pass<Exec>>)
    });
    t.insert("lift-cf-to-scf", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(LiftControlFlowToScf::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("lower-vector-to-from-elements-to-shuffle-tree", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(LowerVectorToFromElementsToShuffleTree::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("lower-vector-multi-reduction", |name, kv| {
        let mut s = MultiReductionLowering::InnerParallel;
        for (k, v) in &kv {
            s = match (*k, *v) {
                ("lowering-strategy", "inner-parallel") => MultiReductionLowering::InnerParallel,
                ("lowering-strategy", "inner-reduction") => MultiReductionLowering::InnerReduction,
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：lowering-strategy=inner-parallel|inner-reduction）")),
            };
        }
        Ok(Box::new(LowerVectorMultiReduction::new(s)))
    });
    t.insert("lower-quant-ops", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(LowerQuantOps::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("wrap-emitc-func-in-class", |name, kv| {
        let mut p = WrapFuncInClass::new();
        for (k, v) in &kv {
            p = match *k {
                "func-name" => p.func_name(v),
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：func-name=名字）")),
            };
        }
        Ok(Box::new(p))
    });
    t.insert("convert-elementwise-to-linalg", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ElementwiseToLinalg::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("convert-math-to-funcs", |name, kv| {
        let mut p = MathToFuncs::new();
        for (k, v) in &kv {
            p = match (*k, v.as_ref()) {
                ("min-width-of-fpowi-exponent", n) if n.parse::<u32>().is_ok() => p.min_width_of_fpowi_exponent(n.parse().unwrap_or(1)),
                ("convert-ctlz", "true" | "1") => p.convert_ctlz(true),
                ("convert-ctlz", "false" | "0") => p.convert_ctlz(false),
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：min-width-of-fpowi-exponent=N、convert-ctlz=true|false）")),
            };
        }
        Ok(Box::new(p))
    });
    t.insert("scf-parallel-loop-tiling", |name, kv| {
        let mut p = ScfParallelLoopTiling::new();
        for (k, v) in &kv {
            p = match (*k, v.as_ref()) {
                ("parallel-loop-tile-sizes", l) => match l.split(',').map(|x| x.trim().parse::<i64>()).collect::<Result<Vec<_>, _>>() {
                    Ok(sizes) => p.tile_sizes(sizes),
                    Err(_) => return Err(format!("{name} 的 parallel-loop-tile-sizes 要逗号分隔的整数：{l}")),
                },
                ("no-min-max-bounds", "true" | "1") => p.no_min_max_bounds(true),
                ("no-min-max-bounds", "false" | "0") => p.no_min_max_bounds(false),
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：parallel-loop-tile-sizes=a,b,..、no-min-max-bounds=true|false）")),
            };
        }
        Ok(Box::new(p))
    });
    t.insert("affine-simplify-with-bounds", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(AffineSimplifyWithBounds::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("remove-dead-values", |name, kv| {
        let mut p = RemoveDeadValues::new();
        for (k, v) in &kv {
            p = match (*k, v.as_ref()) {
                ("canonicalize", "true" | "1") => p.canonicalize(true),
                ("canonicalize", "false" | "0") => p.canonicalize(false),
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：canonicalize=true|false）")),
            };
        }
        Ok(Box::new(p))
    });
    t.insert("scf-for-loop-canonicalization", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ScfForLoopCanonicalization::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("resolve-shaped-type-result-dims", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ResolveShapedTypeResultDims::new(false)) as Box<dyn Pass<Exec>>)
    });
    t.insert("resolve-ranked-shaped-type-result-dims", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(ResolveShapedTypeResultDims::new(true)) as Box<dyn Pass<Exec>>)
    });
    t.insert("linalg-fold-unit-extent-dims", |name, kv| {
        let mut slices = false;
        for &(k, v) in &kv {
            match k {
                "use-rank-reducing-slices" => slices = flag(v).ok_or_else(|| format!("{name} 的 {k} 应是 true / false：{v}"))?,
                _ => return Err(format!("{name} 不认识选项 {k}")),
            }
        }
        Ok(Box::new(LinalgFoldUnitExtentDims::new(slices)) as Box<dyn Pass<Exec>>)
    });
    t.insert("math-expand-ops", |name, kv| {
        let mut ops: Vec<&str> = Vec::new();
        for &(k, v) in &kv {
            match k {
                "ops" => ops.extend(v.split(',').map(str::trim).filter(|s| !s.is_empty())),
                _ => return Err(format!("{name} 不认识选项 {k}")),
            }
        }
        Ok(Box::new(MathExpandOps::new(&ops)) as Box<dyn Pass<Exec>>)
    });
    t.insert("one-shot-bufferize", |_, kv| {
        let flag = |v: &str| matches!(v, "true" | "1");
        let layout = |v: &str| match v {
            "fully-dynamic-layout-map" => Ok(LayoutMap::FullyDynamic),
            "identity-layout-map" => Ok(LayoutMap::Identity),
            "infer-layout-map" => Ok(LayoutMap::Infer),
            _ => Err(format!("one-shot-bufferize 不认识布局 {v}")),
        };
        let mut o = BufferizeOptions::default();
        for (k, v) in kv {
            match k {
                "copy-before-write" => o.copy_before_write = flag(v),
                "dialect-filter" => o.dialect_filter = v.split(',').filter(|d| !d.is_empty()).map(String::from).collect(),
                "no-analysis-func-filter" => o.no_analysis_funcs = v.split(',').filter(|d| !d.is_empty()).map(String::from).collect(),
                "bufferize-function-boundaries" => o.function_boundaries = flag(v),
                "unknown-type-conversion" => o.unknown_layout = layout(v)?,
                "function-boundary-type-conversion" => o.function_layout = layout(v)?,
                "allow-unknown-ops" => o.allow_unknown_ops = flag(v),
                "allow-return-allocs-from-loops" => o.allow_return_allocs_from_loops = flag(v),
                "buffer-alignment" => o.alignment = v.parse().map_err(|_| format!("buffer-alignment 不是整数：{v}"))?,
                "must-infer-memory-space" if flag(v) => o.memory_space = MemorySpace::MustInfer,
                "use-encoding-for-memory-space" if flag(v) => o.memory_space = MemorySpace::Encoding,
                "must-infer-memory-space" | "use-encoding-for-memory-space" => {}
                "test-analysis-only" => o.test_analysis_only = flag(v),
                "dump-alias-sets" => o.dump_alias_sets = flag(v),
                "check-parallel-regions" => o.check_parallel_regions = flag(v),
                "analysis-fuzzer-seed" => o.fuzzer_seed = v.parse().map_err(|_| format!("analysis-fuzzer-seed 不是整数：{v}"))?,
                "analysis-heuristic" => {
                    o.heuristic = match v {
                        "bottom-up" => Heuristic::BottomUp,
                        "top-down" => Heuristic::TopDown,
                        "bottom-up-from-terminators" => Heuristic::BottomUpFromTerminators,
                        "fuzzer" => Heuristic::Fuzzer,
                        _ => return Err(format!("one-shot-bufferize 不支持分析顺序 {v}")),
                    }
                }
                _ => return Err(format!("one-shot-bufferize 不认识选项 {k}={v}")),
            }
        }
        if o.unknown_layout == LayoutMap::Infer {
            return Err(String::from("Invalid option: 'infer-layout-map' is not a valid value for 'unknown-type-conversion'"));
        }
        Ok(Box::new(OneShotBufferize::new(o)) as Box<dyn Pass<Exec>>)
    });
    t.insert("affine-super-vectorize", |name, kv| {
        let ints = |v: &str| v.split(',').filter(|x| !x.is_empty()).map(|x| x.trim().parse::<i64>().map_err(|_| format!("{name} 的选项应是整数列表：{v}"))).collect::<Result<Vec<i64>, String>>();
        let (mut sizes, mut fastest, mut red) = (Vec::new(), Vec::new(), false);
        for (k, v) in &kv {
            match *k {
                "virtual-vector-size" => sizes = ints(v)?,
                "test-fastest-varying" => fastest = ints(v)?,
                "vectorize-reductions" => red = flag(v).ok_or_else(|| format!("{name} 的 {k} 应是 true / false：{v}"))?,
                _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：virtual-vector-size、test-fastest-varying、vectorize-reductions）")),
            }
        }
        Ok(Box::new(AffineVectorize::new(sizes).fastest_varying(fastest).reductions(red)) as Box<dyn Pass<Exec>>)
    });
    t.insert("linalg-fuse-elementwise-ops", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(LinalgFuseElementwise::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("linalg-morph-ops", |name, kv| {
        let mut d = MorphDirections::default();
        for (k, v) in &kv {
            let on = matches!(*v, "true" | "1");
            match *k {
                "named-to-category" => d.named_to_category = on,
                "category-to-named" => d.category_to_named = on,
                "named-to-generic" => d.named_to_generic = on,
                "category-to-generic" => d.category_to_generic = on,
                "generic-to-named" => d.generic_to_named = on,
                "generic-to-category" => d.generic_to_category = on,
                _ => return Err(format!("{name} 不认识选项 {k}={v}")),
            }
        }
        Ok(Box::new(LinalgMorph::new(d)) as Box<dyn Pass<Exec>>)
    });
    t.insert("inline", |_, kv| {
        let mut p = Inline::new();
        for (k, v) in kv {
            p = match k {
                // 空管线可以写成 `default-pipeline=` 或 `default-pipeline=''`
                "default-pipeline" => match v.trim_matches(|c| c == '\'' || c == '"') {
                    "" => p.canonicalize(false),
                    "canonicalize" => p.canonicalize(true),
                    other => return Err(format!("inline 的 default-pipeline 只支持 canonicalize 或空：{other}")),
                },
                "max-iterations" => p.max_iterations(v.parse().map_err(|_| format!("inline 的 max-iterations 应是整数：{v}"))?),
                "inlining-threshold" => p.threshold(Some(v.parse().map_err(|_| format!("inline 的 inlining-threshold 应是整数：{v}"))?)),
                "callee-limit" => p.callee_limit(Some(v.parse().map_err(|_| format!("inline 的 callee-limit 应是整数：{v}"))?)),
                _ => return Err(format!("inline 不认识选项 {k}={v}")),
            };
        }
        Ok(Box::new(p))
    });
    t.insert("loop-invariant-code-motion", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(LoopInvariantCodeMotion::new()) as Box<dyn Pass<Exec>>)
    });
    t.insert("sccp", |name, kv| {
        no_opts(name, &kv).map(|()| Box::new(Sccp::new()) as Box<dyn Pass<Exec>>)
    });
    t
}

/// 按名字建一个 pass；`opts` 是 `k=v` 以空格分隔的选项
fn pass_by_name(name: &str, opts: &str) -> Result<Box<dyn Pass<Exec>>, String> {
    let kv: Vec<(&str, &str)> = opts
        .split_whitespace()
        // 同 MLIR：只写名字的布尔选项即为 true（`canonicalize{test-convergence}`）
        .map(|s| s.split_once('=').unwrap_or((s, "true")))
        .collect();
    match registry().get(name) {
        Some(ctor) => ctor(name, kv),
        None => Err(format!("未知 pass {name}")),
    }
}

/// `true` / `false`（MLIR 的布尔选项）
/// riscv 目标的选项（同 clang 的 `-march` / `-mabi`）：
/// - `march=<isa>`：如 `rv32imafdc`、`rv64gc`；定 XLEN 与硬件浮点（有 D 为双精度、只有 F 为单精度、都没有为软件浮点）
/// - `xlen=32|64`：不给 `march` 时用（缺省 64）
/// - `abi=ilp32|ilp32f|ilp32d|lp64|lp64f|lp64d`：浮点调用约定，缺省按硬件浮点
///
/// 返回（是否 RV32，浮点调用约定，硬件浮点）
#[cfg(feature = "dialect-riscv")]
fn riscv_target(name: &str, kv: &[(&str, &str)]) -> Result<(bool, RiscvFloatAbi, RiscvFloatAbi), String> {
    let (mut rv32, mut abi, mut fpu) = (false, None, RiscvFloatAbi::Double);
    for &(k, v) in kv {
        match (k, v) {
            ("xlen", "32") => rv32 = true,
            ("xlen", "64") => rv32 = false,
            ("march", m) => {
                let Some(rest) = m.strip_prefix("rv32").or_else(|| m.strip_prefix("rv64")) else {
                    return Err(format!("{name} 的 march 应以 rv32 / rv64 开头：{m}"));
                };
                rv32 = m.starts_with("rv32");
                // 单字母扩展在第一个 `_` 之前；`g` = `imafd`
                let base = rest.split('_').next().unwrap_or("");
                let (f, d) = (base.contains(['f', 'g']), base.contains(['d', 'g']));
                fpu = match (f, d) {
                    (_, true) => RiscvFloatAbi::Double,
                    (true, false) => RiscvFloatAbi::Single,
                    _ => RiscvFloatAbi::Soft,
                };
            }
            ("abi", a) => {
                abi = Some(match a.trim_start_matches("ilp32").trim_start_matches("lp64") {
                    "" => RiscvFloatAbi::Soft,
                    "f" => RiscvFloatAbi::Single,
                    "d" => RiscvFloatAbi::Double,
                    _ => return Err(format!("{name} 的 abi 不认识：{v}")),
                });
                rv32 = a.starts_with("ilp32");
            }
            _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：march、xlen、abi）")),
        }
    }
    Ok((rv32, abi.unwrap_or(fpu), fpu))
}

/// `enable-arm-streaming` 的选项
fn enable_arm_streaming(name: &str, kv: &[(&str, &str)]) -> Result<mlirpass::EnableArmStreaming, String> {
    let mut p = mlirpass::EnableArmStreaming::default();
    for &(k, v) in kv {
        let bad = || format!("{name} 的 {k} 不认识值 {v}");
        match k {
            "streaming-mode" => p.streaming = mlirpass::ArmStreamingMode::parse(v).ok_or_else(bad)?,
            "za-mode" => p.za = mlirpass::ArmZaMode::parse(v).ok_or_else(bad)?,
            "if-required-by-ops" => p.if_required_by_ops = flag(v).ok_or_else(bad)?,
            "if-scalable-and-supported" => p.if_scalable_and_supported = flag(v).ok_or_else(bad)?,
            _ => return Err(format!("{name} 不认识选项 {k}={v}（可用：streaming-mode、za-mode、if-required-by-ops、if-scalable-and-supported）")),
        }
    }
    Ok(p)
}

/// AMD GPU 的 pass 共有的 `chipset=gfxNNN` 选项（MLIR 缺省 `gfx000`）
fn chipset(name: &str, kv: &[(&str, &str)]) -> Result<Chipset, String> {
    let mut c = "gfx000";
    for &(k, v) in kv {
        match k {
            "chipset" => c = v,
            _ => return Err(format!("{name} 不认识选项 {k}={v}")),
        }
    }
    Chipset::parse(c).ok_or_else(|| format!("Invalid chipset name: {c}"))
}

/// convert-gpu-to-rocdl 的选项：`chipset`（缺省 gfx000）、`index-bitwidth`、`allowed-dialects`（逗号分隔）、
/// `use-bare-ptr-memref-call-conv`、`runtime`（Unknown / HIP / OpenCL）
fn gpu_to_rocdl(name: &str, kv: &[(&str, &str)]) -> Result<GpuToRocdl, String> {
    let mut c = "gfx000";
    let (mut bits, mut allowed, mut bare, mut runtime) = (0u32, Vec::new(), false, GpuRuntime::Unknown);
    for &(k, v) in kv {
        match k {
            "chipset" => c = v,
            "index-bitwidth" => bits = v.parse().map_err(|_| format!("{name} 的 index-bitwidth 应是整数：{v}"))?,
            "allowed-dialects" => allowed = v.split(',').map(str::trim).filter(|d| !d.is_empty()).collect(),
            "use-bare-ptr-memref-call-conv" => bare = flag(v).ok_or_else(|| format!("{name} 的 use-bare-ptr-memref-call-conv 应是布尔值：{v}"))?,
            "runtime" => {
                runtime = match v {
                    "HIP" => GpuRuntime::Hip,
                    "OpenCL" => GpuRuntime::OpenCl,
                    "Unknown" => GpuRuntime::Unknown,
                    _ => return Err(format!("{name} 的 runtime 应是 Unknown / HIP / OpenCL：{v}")),
                }
            }
            _ => return Err(format!("{name} 不认识选项 {k}={v}")),
        }
    }
    let chipset = Chipset::parse(c).ok_or_else(|| format!("Invalid chipset name: {c}"))?;
    Ok(GpuToRocdl::new(chipset).index_bitwidth(bits).allowed_dialects(&allowed).bare_ptr_call_conv(bare).runtime(runtime))
}

/// convert-gpu-to-nvvm 的选项：`index-bitwidth`、`allowed-dialects`（逗号分隔）、`use-bare-ptr-memref-call-conv`；
/// `has-redux`、`allow-pattern-rollback` 暂只接受
fn gpu_to_nvvm(name: &str, kv: &[(&str, &str)]) -> Result<GpuToNvvm, String> {
    let (mut bits, mut allowed, mut bare) = (0u32, Vec::new(), false);
    for &(k, v) in kv {
        match k {
            "index-bitwidth" => bits = v.parse().map_err(|_| format!("{name} 的 index-bitwidth 应是整数：{v}"))?,
            "allowed-dialects" => allowed = v.split(',').map(str::trim).filter(|d| !d.is_empty()).collect(),
            "use-bare-ptr-memref-call-conv" => bare = flag(v).ok_or_else(|| format!("{name} 的 use-bare-ptr-memref-call-conv 应是布尔值：{v}"))?,
            "has-redux" | "allow-pattern-rollback" => {}
            _ => return Err(format!("{name} 不认识选项 {k}={v}")),
        }
    }
    Ok(GpuToNvvm::new().index_bitwidth(bits).allowed_dialects(&allowed).bare_ptr_call_conv(bare))
}

/// gpu-to-llvm 的选项：`use-bare-pointers-for-host`、`use-bare-pointers-for-kernels`、`intersperse-sizes-for-kernels`
fn gpu_to_llvm(name: &str, kv: &[(&str, &str)]) -> Result<GpuToLlvm, String> {
    let mut p = GpuToLlvm::new(LlvmTypes::default());
    for &(k, v) in kv {
        let on = flag(v).ok_or_else(|| format!("{name} 的 {k} 应是布尔值：{v}"))?;
        p = match k {
            "use-bare-pointers-for-host" => p.host_bare_ptr(on),
            "use-bare-pointers-for-kernels" => p.kernel_bare_ptr(on),
            "intersperse-sizes-for-kernels" => p.intersperse_sizes(on),
            _ => return Err(format!("{name} 不认识选项 {k}={v}")),
        };
    }
    Ok(p)
}

/// convert-xegpu-to-xevm 的选项：`use-64bit-index`
fn xegpu_to_xevm(name: &str, kv: &[(&str, &str)]) -> Result<XegpuToXevm, String> {
    let mut p = XegpuToXevm::new();
    for &(k, v) in kv {
        let on = flag(v).ok_or_else(|| format!("{name} 的 {k} 应是布尔值：{v}"))?;
        p = match k {
            "use-64bit-index" => p.use_64bit_index(on),
            _ => return Err(format!("{name} 不认识选项 {k}={v}")),
        };
    }
    Ok(p)
}

fn math_to_xevm(name: &str, kv: &[(&str, &str)]) -> Result<MathToXevm, String> {
    let mut p = MathToXevm::new();
    for &(k, v) in kv {
        let on = flag(v).ok_or_else(|| format!("{name} 的 {k} 应是布尔值：{v}"))?;
        p = match k {
            "convert-arith" => p.convert_arith(on),
            "convert-to-ocl" => p.convert_to_ocl(on),
            _ => return Err(format!("{name} 不认识选项 {k}={v}")),
        };
    }
    Ok(p)
}

fn flag(v: &str) -> Option<bool> {
    match v {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}

/// 转到 llvm 的 pass 的选项：`index-bitwidth=N`（缺省 64），以及 `bools` 里列出的布尔选项（返回为真的那些）
fn llvm_types<'k>(name: &str, kv: &[(&'k str, &str)], bools: &[&'static str]) -> Result<(LlvmTypes, Vec<&'k str>), String> {
    let mut types = LlvmTypes::default();
    let mut on = Vec::new();
    for &(k, v) in kv {
        if k == "index-bitwidth" {
            let bits: u32 = v.parse().map_err(|_| format!("{name} 的 index-bitwidth 应是整数：{v}"))?;
            types = LlvmTypes::new(bits);
        } else if bools.contains(&k) {
            match flag(v) {
                Some(true) => on.push(k),
                Some(false) => {}
                None => return Err(format!("{name} 的 {k} 应是 true / false：{v}")),
            }
        } else {
            return Err(format!("{name} 不认识选项 {k}={v}"));
        }
    }
    Ok((types, on))
}

/// 把 `Box<dyn Pass<Exec>>` 加进管线
struct Boxed(Box<dyn Pass<Exec>>);

impl Pass<Exec> for Boxed {
    fn name(&self) -> &str {
        self.0.name()
    }

    fn anchor(&self) -> Option<&str> {
        self.0.anchor()
    }

    fn needs_symbol_table(&self) -> bool {
        self.0.needs_symbol_table()
    }

    fn run(&self, exec: &Exec, rw: &mut PassRewriter<'_, '_>, op: mliruno::context::OpId) -> Result<(), mliruno::pass::PassError> {
        self.0.run(exec, rw, op)
    }
}

/// 管线文字的读游标：`元素 (',' 元素)*`，元素是 `op名(子管线)` 或 `pass名{选项}`
struct PipelineCursor<'s> {
    src: &'s str,
    pos: usize,
}

/// 管线里的一项
enum Item {
    Pass(Box<dyn Pass<Exec>>),
    /// 嵌套：锚点 op 名与它的子管线
    Nest(String, Vec<Item>),
}

impl<'s> PipelineCursor<'s> {
    fn ws(&mut self) {
        while self.src[self.pos..].starts_with(char::is_whitespace) {
            self.pos += 1;
        }
    }

    fn eat(&mut self, c: char) -> bool {
        self.ws();
        if self.src[self.pos..].starts_with(c) {
            self.pos += c.len_utf8();
            true
        } else {
            false
        }
    }

    fn err<T>(&self, msg: &str) -> Result<T, String> {
        Err(format!("管线第 {} 个字符：{msg}", self.pos + 1))
    }

    fn list(&mut self) -> Result<Vec<Item>, String> {
        let mut items = Vec::new();
        self.ws();
        if self.pos == self.src.len() || self.src[self.pos..].starts_with(')') {
            return Ok(items);
        }
        loop {
            items.push(self.item()?);
            if !self.eat(',') {
                return Ok(items);
            }
        }
    }

    fn item(&mut self) -> Result<Item, String> {
        self.ws();
        let start = self.pos;
        let len = self.src[start..].find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))).unwrap_or(self.src.len() - start);
        if len == 0 {
            return self.err("这里应是 op 名或 pass 名");
        }
        self.pos += len;
        let name = &self.src[start..self.pos];
        if self.eat('(') {
            let inner = self.list()?;
            if !self.eat(')') {
                return self.err("缺少 `)`");
            }
            return Ok(Item::Nest(name.to_string(), inner));
        }
        let mut opts = "";
        if self.eat('{') {
            let Some(end) = self.src[self.pos..].find('}') else {
                return self.err("缺少 `}`");
            };
            opts = &self.src[self.pos..self.pos + end];
            self.pos += end + 1;
        }
        Ok(Item::Pass(pass_by_name(name, opts)?))
    }
}

/// 把管线项装进 `pm`
fn fill(mut pm: PassManager<Exec>, items: Vec<Item>) -> PassManager<Exec> {
    for it in items {
        pm = match it {
            Item::Pass(p) => pm.add(Boxed(p)),
            Item::Nest(anchor, inner) => pm.nest(anchor, fill(PassManager::new(), inner)),
        };
    }
    pm
}

/// 建整条管线，返回依次运行的若干条。
///
/// 最外层的 `op名(..)` 是根锚点（输入顶层总是恰好一个 module，见 [`implicit_module`]）。
fn build_pipeline(o: &Options) -> Result<Vec<PassManager<Exec>>, String> {
    let Some(text) = &o.pipeline else {
        let mut pm = PassManager::new();
        for (name, opts) in &o.passes {
            pm = pm.add(Boxed(pass_by_name(name, opts)?));
        }
        return Ok(vec![pm]);
    };
    let mut c = PipelineCursor { src: text.trim_matches('"'), pos: 0 };
    let items = c.list()?;
    c.ws();
    if c.pos != c.src.len() {
        return c.err("多余的内容");
    }
    match <[Item; 1]>::try_from(items) {
        // 同 mlir-opt：根总是 `builtin.module`（隐式 module 也是），顶层嵌套到别的 op 上是错误
        Ok([Item::Nest(anchor, _)]) if anchor != "builtin.module" && anchor != "any" => Err(format!("can't run '{anchor}' pass manager on 'builtin.module' op")),
        Ok([Item::Nest(anchor, inner)]) => Ok(vec![fill(PassManager::on(anchor), inner)]),
        Ok([p]) => Ok(vec![fill(PassManager::new(), vec![p])]),
        Err(items) => Ok(vec![fill(PassManager::new(), items)]),
    }
}

/// 字节偏移 → `行:列`（从 1 数）
fn line_col(src: &str, offset: usize) -> (usize, usize) {
    let before = &src[..offset.min(src.len())];
    let line = before.matches('\n').count() + 1;
    let col = before.len() - before.rfind('\n').map_or(0, |i| i + 1) + 1;
    (line, col)
}

/// 一段输入处理失败：带位置的诊断（行、列从 1 数，行相对这一段），或没有位置的错误
enum Failure {
    /// 一条或几条：（行，列，文字）
    At(Vec<(usize, usize, String)>),
    Plain(String),
}

impl Failure {
    /// 报给用户的文字
    fn text(&self, name: &str, line0: usize) -> String {
        match self {
            Failure::At(at) => at.iter().map(|(line, col, message)| format!("{name}:{}:{col}: error: {message}", line + line0)).collect::<Vec<_>>().join("\n"),
            Failure::Plain(m) => format!("{name}: error: {m}"),
        }
    }
}

impl From<String> for Failure {
    fn from(m: String) -> Self {
        Failure::Plain(m)
    }
}

/// 处理一段输入，返回打印结果
fn process((exec, ctx): (&Exec, &Context), o: &Options, (dialects, behaviors): (&Dialects, &Behaviors), src: &str) -> Result<Vec<u8>, Failure> {
    let t = std::time::Instant::now();
    let report = |what: &str, t: std::time::Instant| {
        if o.timing {
            eprintln!("{:>10.3} ms  {what}", t.elapsed().as_secs_f64() * 1e3);
        }
    };
    let mut cfg: ControlFlowGraph = dialects.parse((exec, ctx), src).map_err(|e| {
        let (l, c) = line_col(src, e.offset());
        Failure::At(vec![(l, c, e.message().to_string())])
    })?;
    report("parse", t);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    // 同 mlir-opt：顶层只有一个 `builtin.module` 时它就是根；否则顶层的 op 都套进一个隐式 module，
    // 管线在它上面跑，打印时也照 mlir-opt 带上这层 `module {..}`
    if !o.no_implicit_module {
        implicit_module(dialects, &mut ssa);
    }
    let verifier = o.verify_ir.then(Verifier::new);
    // 全局校验：错误报在 op 的源位置上（新建的 op 没有源位置时不带位置）
    let check = |ssa: &mut StaticSingleAssignment<'_>| -> Result<(), Failure> {
        let Some(v) = &verifier else { return Ok(()) };
        let roots: Vec<_> = ssa.block(ssa.cfg().top()).ops().collect();
        for root in roots {
            // op 自己的约束（op 定义里的 traits），再做全局校验
            if let Err((op, m)) = dialects.verify((exec, ctx), ssa, root) {
                let message = m.line(ssa.op(op).name());
                return Err(match ssa.op(op).source_offset() {
                    Some(offset) => {
                        let (line, col) = line_col(src, offset);
                        Failure::At(vec![(line, col, message)])
                    }
                    None => Failure::Plain(message),
                });
            }
            if let Err(e) = v.verify(ctx, ssa, root) {
                return Err(match ssa.op(e.op()).source_offset() {
                    Some(offset) => {
                        let (line, col) = line_col(src, offset);
                        Failure::At(vec![(line, col, e.message().to_string())])
                    }
                    None => Failure::Plain(e.message().to_string()),
                });
            }
        }
        Ok(())
    };
    check(&mut ssa)?;
    let ran = (|| {
        for pm in build_pipeline(o)? {
            let t = std::time::Instant::now();
            if let Err(e) = pm.run(exec, dialects, behaviors, &mut ssa) {
                // 各条错误的 op 都是读入的：报它们在源文本里的行列（同 mlir-opt 的 `file:line:col: error:`）
                let at: Option<Vec<(usize, usize, String)>> = e
                    .errors()
                    .iter()
                    .map(|(op, m)| {
                        let offset = op.filter(|&op| ssa.op(op).exists()).and_then(|op| ssa.op(op).source_offset())?;
                        let (line, col) = line_col(src, offset);
                        Some((line, col, format!("{}: {m}", e.pass())))
                    })
                    .collect();
                return Err(match at {
                    Some(at) => Failure::At(at),
                    None => Failure::Plain(e.to_string()),
                });
            }
            report(pm.name(), t);
        }
        Ok::<(), Failure>(())
    })();
    ran?;
    check(&mut ssa)?;
    if let (Some(emit), Some(machine)) = (o.emit, o.machine) {
        let t = std::time::Instant::now();
        let out = emit_machine((exec, ctx), emit, machine, dialects, &mut ssa)?;
        report("emit", t);
        core::mem::forget(cfg);
        return Ok(out);
    }
    let t = std::time::Instant::now();
    let file = o.input.as_deref().filter(|f| *f != "-").unwrap_or("<stdin>");
    let flags = PrintFlags { generic: o.generic, debuginfo: o.debuginfo, source: Some((file, src)), nameloc_as_prefix: o.nameloc_as_prefix, local_scope: o.local_scope, skip_regions: o.skip_regions };
    let out = dialects.print_with((exec, ctx), &ssa, &flags);
    report("print", t);
    if o.verify_roundtrip {
        for generic in [false, true] {
            // 两次打印用同样的选项（局部作用域等），不带位置
            let same = PrintFlags { generic, debuginfo: false, source: None, nameloc_as_prefix: o.nameloc_as_prefix, local_scope: o.local_scope, skip_regions: false };
            let first = dialects.print_with((exec, ctx), &ssa, &same);
            let mut again = dialects.parse((exec, ctx), &first).map_err(|e| Failure::Plain(format!("--verify-roundtrip：{}格式的输出读不回来：{}", if generic { "通用" } else { "custom " }, e.message())))?;
            if dialects.print_with((exec, ctx), &StaticSingleAssignment::new(&mut again), &same) != first {
                return Err(Failure::Plain(format!("--verify-roundtrip：{}格式的输出读回后再打印不一致", if generic { "通用" } else { "custom " })));
            }
        }
    }
    // 进程随后就结束：不逐个释放 IR（同 LLVM 工具缺省的 -disable-free），省下几十毫秒
    core::mem::forget(cfg);
    Ok(out.into_bytes())
}

/// 管线跑完的 IR 写成机器码：顶层的 `builtin.module` 先拆平，再经 `ElfObject`（`.o`）或 `AsmText`（`.s`）写进内存
fn emit_machine((exec, ctx): (&Exec, &Context), emit: Emit, machine: Machine, dialects: &Dialects, ssa: &mut StaticSingleAssignment<'_>) -> Result<Vec<u8>, Failure> {
    flatten_modules(ssa);
    let module = Module::new(dialects, ctx, ssa, ssa.cfg().top());
    let mut out = Memory::new();
    let r = match emit {
        Emit::Object => ElfObject::new(machine.writer(), &ObjectBuilder::new(), module).emit(exec, &mut out),
        Emit::Asm => AsmText::new(module).emit(exec, &mut out),
    };
    r.map_err(|e| Failure::Plain(e.to_string()))?;
    Ok(out.into_bytes())
}

/// 顶层的 `builtin.module` 拆掉，内容放到顶层（目标文件里没有 module 这一层）
fn flatten_modules(ssa: &mut StaticSingleAssignment<'_>) {
    let top = ssa.cfg().top();
    let modules: Vec<OpId> = ssa.block(top).ops().filter(|&op| ssa.op(op).name() == "builtin.module").collect();
    for m in modules {
        if let Some(&body) = ssa.op(m).regions().first().and_then(|&r| ssa.region(r).blocks().first()) {
            ssa.block_mut(body).splice(At::Before(m));
        }
        ssa.op_mut(m).erase();
    }
}

/// 顶层不是恰好一个 `builtin.module` 时，把顶层的 op 都套进新建的 `builtin.module`（mlir-opt 的隐式 module），返回它
fn implicit_module(dialects: &Dialects, ssa: &mut StaticSingleAssignment<'_>) -> Option<OpId> {
    let top = ssa.cfg().top();
    let first = ssa.block(top).first_op();
    if first.is_some_and(|o| ssa.op(o).next().is_none() && ssa.op(o).is::<builtin::ModuleOp>()) {
        return None;
    }
    let module = builtin::ModuleOp::default();
    let mut state = module.to_op(ssa.ctx());
    state.set_kind(dialects.kind_of(ssa.ctx().sym_str(state.name())));
    let m = ssa.create(state);
    let r = ssa.op(m).regions()[0];
    let body = ssa.region_mut(r).add_block();
    ssa.block_mut(top).splice(At::End(body));
    ssa.op_mut(m).insert(At::End(top));
    Some(m)
}

fn run(o: &Options) -> Result<(), String> {
    let t_run = std::time::Instant::now();
    let (name, src) = match o.input.as_deref() {
        None | Some("-") => {
            let mut s = String::new();
            io::stdin().read_to_string(&mut s).map_err(|e| format!("读 stdin 失败：{e}"))?;
            ("<stdin>".to_string(), s)
        }
        Some(path) => (path.to_string(), fs::read_to_string(path).map_err(|e| format!("读 {path} 失败：{e}"))?),
    };
    let t = std::time::Instant::now();
    let dialects = registered(o.machine);
    let behaviors = Behaviors::upstream(&dialects);
    let mut ctx = Context::new();
    dialects.declare(&mut ctx);
    if o.timing {
        eprintln!("{:>10.3} ms  register", t.elapsed().as_secs_f64() * 1e3);
    }
    // 管线写错时尽早报错
    build_pipeline(o)?;

    // 入口选择执行器（SPEC 第 3 节）
    let exec = &if o.single_thread { Exec::from(NonZeroUsize::MIN) } else { Exec::default() };

    let mut out: Vec<u8> = Vec::new();
    let mut failed = Vec::new();
    if o.split {
        let mut line0 = 0;
        let chunks: Vec<&str> = split_chunks(&src);
        for (i, chunk) in chunks.iter().enumerate() {
            if i > 0 {
                out.extend_from_slice(SPLIT_MARKER.as_bytes());
                out.push(b'\n');
            }
            match finish(o, &name, chunk, line0, process((exec, &ctx), o, (&dialects, &behaviors), chunk)) {
                Ok(s) => out.extend_from_slice(&s),
                Err(e) => failed.extend(e),
            }
            line0 += chunk.matches('\n').count() + 1;
        }
    } else {
        match finish(o, &name, &src, 0, process((exec, &ctx), o, (&dialects, &behaviors), &src)) {
            Ok(s) => out = s,
            Err(e) => failed.extend(e),
        }
    }

    let t = std::time::Instant::now();
    match o.output.as_deref() {
        None | Some("-") => io::stdout().write_all(&out).map_err(|e| format!("写 stdout 失败：{e}"))?,
        Some(path) => fs::write(path, out).map_err(|e| format!("写 {path} 失败：{e}"))?,
    }
    if o.timing {
        eprintln!("{:>10.3} ms  write", t.elapsed().as_secs_f64() * 1e3);
        eprintln!("{:>10.3} ms  total (run)", t_run.elapsed().as_secs_f64() * 1e3);
    }
    if failed.is_empty() { Ok(()) } else { Err(failed.join("\n")) }
}

/// 一段的结果：不核对诊断时原样报错；`--verify-diagnostics` 时与段里的 `expected-*` 声明核对，
/// 对上了就算成功（这一段不输出）
fn finish(o: &Options, name: &str, src: &str, line0: usize, r: Result<Vec<u8>, Failure>) -> Result<Vec<u8>, Vec<String>> {
    if !o.verify {
        return r.map_err(|f| vec![f.text(name, line0)]);
    }
    let (out, diags) = match r {
        Ok(s) => (s, Vec::new()),
        Err(Failure::At(at)) => (Vec::new(), at.into_iter().map(|(line, _, message)| diag::Diag { line, severity: diag::Severity::Error, message }).collect()),
        // 没有位置的错误对不上任何声明
        Err(f @ Failure::Plain(_)) => return Err(vec![f.text(name, line0)]),
    };
    diag::verify(name, src, line0, &diags).map(|()| out)
}

/// 按独占一行的 `// -----` 切段（标记所在行不属于任何一段）
fn split_chunks(src: &str) -> Vec<&str> {
    let mut chunks = Vec::new();
    let mut start = 0;
    let mut pos = 0;
    for line in src.split_inclusive('\n') {
        if line.trim_end() == SPLIT_MARKER {
            chunks.push(&src[start..pos]);
            start = pos + line.len();
        }
        pos += line.len();
    }
    chunks.push(&src[start..]);
    chunks
}

/// mlir-opt 的长选项也可以只写一个 `-`（`-split-input-file`、`-canonicalize`、`-pass-pipeline=..`）：
/// 换成 clap 认的 `--`；单字母的 `-o`、单独的 `-`（stdin）不动
fn mlir_style_args(args: impl Iterator<Item = std::ffi::OsString>) -> Vec<std::ffi::OsString> {
    args.map(|a| match a.to_str() {
        Some(s) if s.len() > 2 && s.starts_with('-') && !s.starts_with("--") && s.as_bytes()[1].is_ascii_alphabetic() && s.as_bytes()[2] != b'=' => format!("-{s}").into(),
        _ => a,
    })
    .collect()
}

/// 全局分配器用 mimalloc（缺省开，`--no-default-features` 关；SPEC 12.27）。Miri 调不了 C，Miri 下用系统分配器
#[cfg(all(feature = "mimalloc", not(miri)))]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    let t_main = std::time::Instant::now();
    let m = command().get_matches_from(mlir_style_args(std::env::args_os()));
    let cli = Cli::from_arg_matches(&m).unwrap_or_else(|e| e.exit());
    let o = match Options::new(cli, &m) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("uno-opt: {e}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(e) = o.passes.iter().try_for_each(|(n, opts)| pass_by_name(n, opts).map(drop)) {
        eprintln!("uno-opt: {e}");
        return ExitCode::FAILURE;
    }
    let r = run(&o);
    if o.timing {
        eprintln!("{:>10.3} ms  total (main)", t_main.elapsed().as_secs_f64() * 1e3);
    }
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// 已登记的全部方言：每个方言经 `dialect!` 取注册了全部 op 的版本；给了目标机器时，它的指令方言按目标注册
/// （RISC-V 只注册 `-march` 启用的扩展：压缩指令等由此而定）
fn registered(machine: Option<Machine>) -> Dialects {
    let mut d = Dialects::new();
    let ns = machine.map(Machine::ns);
    if let Some(m) = machine {
        m.add_dialect(&mut d);
    }
    #[cfg(feature = "dialect-aarch64")]
    if ns != Some("aarch64") {
        d.add(dialect!(Aarch64));
    }
    #[cfg(feature = "dialect-riscv")]
    if ns != Some("riscv") {
        d.add(dialect!(Riscv));
    }
    #[cfg(feature = "dialect-x86")]
    if ns != Some("x86") {
        d.add(dialect!(X86));
    }
    d.add(dialect!(Affine));
    d.add(dialect!(Amdgpu));
    d.add(dialect!(Arm));
    d.add(dialect!(Arith));
    d.add(dialect!(Bufferization));
    d.add(dialect!(Builtin));
    d.add(dialect!(Cf));
    d.add(dialect!(Complex));
    d.add(dialect!(Dlti));
    d.add(dialect!(Func));
    d.add(dialect!(Gpu));
    d.add(dialect!(Index));
    d.add(dialect!(Linalg));
    d.add(dialect!(Llvm));
    d.add(dialect!(Math));
    d.add(dialect!(Memref));
    d.add(dialect!(MlProgram));
    d.add(dialect!(Scf));
    d.add(dialect!(SparseTensor));
    d.add(dialect!(Tensor));
    d.add(dialect!(Tosa));
    d.add(dialect!(Transform));
    d.add(dialect!(Rocdl));
    d.add(dialect!(Nvgpu));
    d.add(dialect!(Nvvm));
    d.add(dialect!(Xevm));
    d.add(dialect!(Emitc));
    d.add(dialect!(Quant));
    d.add(dialect!(Shape));
    d.add(dialect!(Shard));
    d.add(dialect!(Mpi));
    d.add(dialect!(Async));
    d.add(dialect!(Xegpu));
    d.add(dialect!(Ub));
    d.add(dialect!(Vector));
    d
}

/// 由分配器的配置构造的 pass：分配器自己，或它前后的通用 pass
#[derive(Clone, Copy)]
enum AllocPass {
    Alloc,
    Pre,
    Only,
    DeadSlots,
    Forward,
}

impl AllocPass {
    fn of<A: Pass<Exec> + 'static>(self, alloc: impl Fn() -> A) -> Box<dyn Pass<Exec>>
    where
        PreRegAlloc<A>: From<A> + Pass<Exec>,
        RegAllocOnly<A>: From<A> + Pass<Exec>,
        DeadSlotElim<A>: From<A> + Pass<Exec>,
        PostRaForward<A>: From<A> + Pass<Exec>,
    {
        match self {
            Self::Alloc => Box::new(alloc()),
            Self::Pre => Box::new(PreRegAlloc::from(alloc())),
            Self::Only => Box::new(RegAllocOnly::from(alloc())),
            Self::DeadSlots => Box::new(DeadSlotElim::from(alloc())),
            Self::Forward => Box::new(PostRaForward::from(alloc())),
        }
    }
}

/// 分配前后的通用 pass：target= 选目标，其余选项给那个目标的分配器
fn around_alloc(name: &str, kv: &[(&str, &str)], pass: AllocPass) -> Result<Box<dyn Pass<Exec>>, String> {
    let rest: Vec<_> = kv.iter().copied().filter(|x| x.0 != "target").collect();
    match kv.iter().find(|x| x.0 == "target").map(|x| x.1) {
        #[cfg(feature = "dialect-aarch64")]
        Some("aarch64") => fast_only(name, &rest).map(|fast| pass.of(|| Aarch64RegAlloc::new().fast(fast))),
        #[cfg(feature = "dialect-x86")]
        Some("x86") => fast_only(name, &rest).map(|fast| pass.of(|| X86RegAlloc::new().fast(fast))),
        #[cfg(feature = "dialect-riscv")]
        Some("riscv") => riscv_alloc(name, &rest, pass),
        _ => Err(format!("{name} 要选项 target=aarch64|x86|riscv（编进来的目标）")),
    }
}

/// 只认 fast（Fastalloc，O0 用）
fn fast_only(name: &str, kv: &[(&str, &str)]) -> Result<bool, String> {
    kv.iter().try_fold(false, |_, &(k, v)| match k {
        "fast" => flag(v).ok_or_else(|| format!("{name} 的 fast 要 true / false")),
        _ => Err(format!("{name} 不认识选项 {k}（可用：fast）")),
    })
}

/// 常量池的基址寄存器，如 `gp,tp`
#[cfg(feature = "dialect-riscv")]
fn pool_bases(name: &str, k: &str, v: &str) -> Result<Vec<u8>, String> {
    v.split(',')
        .map(|r| match r {
            "gp" => Ok(3),
            "tp" => Ok(4),
            _ => Err(format!("{name} 的 {k} 只能用 gp、tp：{r}")),
        })
        .collect()
}

/// riscv 分配器的选项：const-pool（只有完整的那一趟认，拆开的用 riscv-const-pool）、fast、fpr-spill（整数溢出进浮点寄存器），其余同选指令
#[cfg(feature = "dialect-riscv")]
fn riscv_alloc(name: &str, kv: &[(&str, &str)], pass: AllocPass) -> Result<Box<dyn Pass<Exec>>, String> {
    let (mut fast, mut spill, mut pool, mut rest) = (false, false, Vec::new(), Vec::new());
    for &(k, v) in kv {
        let to = match k {
            "fast" => &mut fast,
            "fpr-spill" => &mut spill,
            "const-pool" if matches!(pass, AllocPass::Alloc) => {
                pool = pool_bases(name, k, v)?;
                continue;
            }
            _ => {
                rest.push((k, v));
                continue;
            }
        };
        *to = flag(v).ok_or_else(|| format!("{name} 的 {k} 要 true / false"))?;
    }
    riscv_target(name, &rest).map(|(rv32, _, _)| if rv32 { pass.of(|| RiscvRegAlloc::<Rv32>::new().const_pool(&pool).fpr_spill(spill).fast(fast)) } else { pass.of(|| RiscvRegAlloc::<Rv64>::new().const_pool(&pool).fpr_spill(spill).fast(fast)) })
}
