use core::sync::atomic::AtomicU32;

use mlirformat::{gpu, Error};

use crate::pass;
use crate::{AsyncStructural, DialectInterfaces, GpuRuntimeCalls, GpuRuntimeOptions, LlvmConverter, LlvmEnv, LlvmOptions, ToLlvmInterfaces};
use crate::{Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, GreedyConfig, Mode, OpId, Run};

/// GpuToLLVMConversionPass (GPUToLLVMConversion.cpp): the host code of a module of gpu kernels
/// into llvm, the gpu ops of the host as calls of the GPU runtime
#[pass("gpu-to-llvm", on = "builtin.module")]
pub struct GpuToLlvmConversion {
    #[opt("use-bare-pointers-for-host")]
    host_bare_ptr: bool,
    #[opt("use-bare-pointers-for-kernels")]
    kernel_bare_ptr: bool,
    #[opt("intersperse-sizes-for-kernels")]
    kernel_intersperse_size: bool,
    counter: AtomicU32,
    interfaces: ToLlvmInterfaces,
}

impl Run for GpuToLlvmConversion {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &mlirpass::Exec<'_>) -> Result<(), Error> {
        let pre = crate::vector_transfer_lowering_patterns();
        for r in body[op].regions().clone() {
            body.apply_greedily(r, &pre, &GreedyConfig::default());
        }
        let llvm = LlvmOptions { bare_ptr: self.host_bare_ptr, ..LlvmOptions::derived() }.at(body, op);
        let registry = LlvmConverter::identified_in(body, op);
        let mut tc = LlvmConverter::build(llvm);
        LlvmConverter::with_identified(&mut tc, llvm, &registry);
        GpuRuntimeCalls::types(&mut tc);
        AsyncStructural::types(&mut tc);
        let mut patterns = ConversionPatterns::default();
        let i = patterns.converter(&tc);
        let mut target = ConversionTarget::default();
        target.legal_dialect("llvm");
        let interfaces = ToLlvmInterfaces::of(body.ctx, &self.interfaces);
        let env = LlvmEnv { llvm, counter: &self.counter };
        for d in interfaces.dialects() {
            interfaces.populate(d, &mut patterns, i, &env);
            interfaces.target(d, &mut target);
        }
        target.legal_op(mlirpass::op_key!(gpu::GPUModuleOp)).legal_op(mlirpass::op_key!(gpu::BinaryOp));
        let tcr = &tc;
        target.dynamic_op(mlirpass::op_key!(gpu::LaunchFunc), move |b, o| Some(tcr.is_legal_op(b, o)));
        AsyncStructural::target(&mut target, &tc);
        AsyncStructural::populate(&mut patterns, i);
        GpuRuntimeCalls::populate(&mut patterns, i, GpuRuntimeOptions { llvm, kernel_bare_ptr: self.kernel_bare_ptr, kernel_intersperse_size: self.kernel_intersperse_size });
        Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
    }
}
