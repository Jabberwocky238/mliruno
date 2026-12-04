use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::{Attribute, Error};

use crate::{Body, CConv, ConversionConfig, ConversionPatterns, Converter, DialectInterfaces, GpuLlvmOptions, GpuSpaces, GpuToLlvm, GpuToNvvm, LlvmConverter, LlvmEnv, LlvmOptions, Mode, OpId, Printf, ToLlvmInterfaces};

const NVVM_SPACES: GpuSpaces = GpuSpaces { global: 1, workgroup: 3, private: 0, constant: 4 };

/// The ops the conversion makes illegal
fn illegal_llvm() -> [core::any::TypeId; 17] {
    [
        mlirpass::op_key!(mlirformat::llvm::CopySignOp),
        mlirpass::op_key!(mlirformat::llvm::CosOp),
        mlirpass::op_key!(mlirformat::llvm::ExpOp),
        mlirpass::op_key!(mlirformat::llvm::Exp2Op),
        mlirpass::op_key!(mlirformat::llvm::FAbsOp),
        mlirpass::op_key!(mlirformat::llvm::FCeilOp),
        mlirpass::op_key!(mlirformat::llvm::FFloorOp),
        mlirpass::op_key!(mlirformat::llvm::FRemOp),
        mlirpass::op_key!(mlirformat::llvm::LogOp),
        mlirpass::op_key!(mlirformat::llvm::Log10Op),
        mlirpass::op_key!(mlirformat::llvm::Log2Op),
        mlirpass::op_key!(mlirformat::llvm::PowOp),
        mlirpass::op_key!(mlirformat::llvm::RoundEvenOp),
        mlirpass::op_key!(mlirformat::llvm::RoundOp),
        mlirpass::op_key!(mlirformat::llvm::SinOp),
        mlirpass::op_key!(mlirformat::llvm::SincosOp),
        mlirpass::op_key!(mlirformat::llvm::SqrtOp),
    ]
}

pub fn configure_nvvm<'p>(patterns: &mut ConversionPatterns<'p>, i: usize, llvm: LlvmOptions, target: &mut crate::ConversionTarget<'_>) {
    nvvm_patterns(patterns, i, llvm);
    target.illegal_op(mlirpass::op_key!(mlirformat::func::FuncOp)).illegal_op(mlirpass::op_key!(mlirformat::cf::Assert)).legal_dialect("llvm").legal_dialect("nvvm");
    target.dialect("gpu", crate::Action::Illegal);
    for o in illegal_llvm() {
        target.illegal_op(o);
    }
    target.op(mlirpass::op_key!(mlirformat::gpu::YieldOp), crate::Action::Legal).op(mlirpass::op_key!(mlirformat::gpu::GPUModuleOp), crate::Action::Legal);
}

/// `populateGpuToNVVMConversionPatterns`
pub fn nvvm_patterns<'p>(patterns: &mut ConversionPatterns<'p>, i: usize, llvm: LlvmOptions) {
    GpuToNvvm::populate(patterns, i, llvm);
    crate::AssertToNvvm::populate(patterns, i);
    let gpu = GpuLlvmOptions {
        llvm,
        alloca_space: 0,
        workgroup_space: NVVM_SPACES.workgroup,
        kernel_attr: Some("nvvm.kernel"),
        block_size_attr: Some("nvvm.maxntid"),
        cluster_size_attr: Some("nvvm.cluster_dim"),
        kernel_cconv: CConv::C,
        func_cconv: CConv::C,
        workgroup_args: false,
        printf: Some(Printf::VPrintf),
        dynamic_shmem_align: Some(128),
    };
    GpuToLlvm::populate(patterns, i, gpu);
}

/// `configureGpuToNVVMTypeConverter`: the NVVM address spaces, the MMA matrix types and the
/// named barrier type
pub fn nvvm_types(tc: &mut crate::TypeConverter<'_>, llvm: LlvmOptions) {
    let llvm = LlvmOptions { gpu_spaces: Some(NVVM_SPACES), ..llvm };
    tc.absorb(LlvmConverter::build(llvm));
    tc.set_extension(llvm);
    crate::convert_mma_types(tc);
    tc.conversion(|t| matches!(t, mlirformat::Type::Extended(e) if e.name == "gpu.named_barrier").then(|| Some(alloc::vec![mlirformat::llvm_types::LlvmType::literal(alloc::vec![mlirformat::Type::int(32), mlirformat::Type::int(32)])])));
}

pub const NVVM_GPU_SPACES: GpuSpaces = NVVM_SPACES;

#[crate::pass("convert-gpu-to-nvvm", on = "gpu.module")]
pub struct ConvertGpuToNvvm {
    #[opt("index-bitwidth")]
    index_bitwidth: u32,
    #[opt("has-redux")]
    has_redux: bool,
    #[opt("use-bare-ptr-memref-call-conv")]
    bare_ptr: bool,
    #[opt("allowed-dialects")]
    allowed: Vec<String>,
    #[opt("allow-pattern-rollback", default = true)]
    rollback: bool,
    counter: core::sync::atomic::AtomicU32,
    interfaces: ToLlvmInterfaces,
}

impl crate::Run for ConvertGpuToNvvm {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &mlirpass::Exec<'_>) -> Result<(), Error> {
        let blk = body.top_block(op);
        let funcs: Vec<OpId> = body.ops(blk).filter(|f| body[*f].is::<mlirformat::func::FuncOp>()).collect();
        for f in funcs {
            body[f].set("llvm.emit_c_interface", Attribute::Unit);
        }
        let mut set = crate::PatternSet::default();
        crate::GpuRewrite::patterns(&mut set);
        let config = crate::GreedyConfig { region_simplify: crate::RegionSimplify::Aggressive, ..crate::GreedyConfig::default() };
        for r in body[op].regions().clone() {
            body.apply_greedily(r, &set, &config);
        }
        let mut llvm = LlvmOptions { bare_ptr: self.bare_ptr, gpu_spaces: Some(NVVM_SPACES), ..LlvmOptions::derived() }.at(body, op);
        if self.index_bitwidth != 0 {
            llvm.index_bitwidth = self.index_bitwidth;
        }
        let mut tc = LlvmConverter::build(llvm);
        crate::convert_mma_types(&mut tc);
        tc.conversion(|t| matches!(t, mlirformat::Type::Extended(e) if e.name == "gpu.named_barrier").then(|| Some(alloc::vec![mlirformat::llvm_types::LlvmType::literal(alloc::vec![mlirformat::Type::int(32), mlirformat::Type::int(32)])])));
        let mut patterns = ConversionPatterns::default();
        let i = patterns.converter(&tc);
        if self.has_redux {
            crate::GpuReduxToNvvm::populate(&mut patterns, i);
        }
        let interfaces = ToLlvmInterfaces::of(body.ctx, &self.interfaces);
        let env = LlvmEnv { llvm, counter: &self.counter };
        let mut target = crate::llvm_target();
        for d in interfaces.dialects() {
            if d == "math" || (!self.allowed.is_empty() && !self.allowed.iter().any(|a| a == d)) {
                continue;
            }
            interfaces.populate(d, &mut patterns, i, &env);
        }
        if let Some(d) = self.allowed.iter().find(|d| !interfaces.knows(d)) {
            return Err(Error(format!("dialect does not implement ConvertToLLVMPatternInterface: {d}")));
        }
        configure_nvvm(&mut patterns, i, llvm, &mut target);
        crate::WmmaToNvvm::populate(&mut patterns, i, llvm);
        Converter::new(&target, &patterns, ConversionConfig { rollback: self.rollback, ..ConversionConfig::default() }).apply(body, &[op], Mode::Partial)
    }
}
