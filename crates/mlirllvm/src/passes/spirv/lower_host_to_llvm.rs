use crate::pass;
use crate::{encode_kernel_name, llvm_target, spirv_types, ArithToLlvm, FuncToLlvm, GpuLaunchLowering, LlvmConverter, LlvmOptions, MemrefOptions, MemrefToLlvm};
use crate::{Body, ConversionConfig, ConversionPatterns, Converter, Mode, OpId, Run};
use mlirformat::{func, gpu, spirv, Attribute, Error};

/// LowerHostCodeToLLVMPass (ConvertLaunchFuncToLLVMCalls.cpp)
#[pass("lower-host-to-llvm", on = "builtin.module")]
pub struct LowerHostToLlvm;

impl Run for LowerHostToLlvm {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &mlirpass::Exec<'_>) -> Result<(), Error> {
        let Some(&region) = body[op].regions().first() else { return Ok(()) };
        let Some(&blk) = body[region].blocks.first() else { return Ok(()) };
        for o in body.block_ops(blk) {
            if body[o].is::<gpu::GPUModuleOp>() {
                body.erase(o);
            } else if body[o].is::<func::FuncOp>() {
                body[o].set("llvm.emit_c_interface", Attribute::Unit);
            }
        }
        let llvm = LlvmOptions::derived().at(body, op);
        let mut tc = LlvmConverter::build(llvm);
        spirv_types(&mut tc, false);
        let mut patterns = ConversionPatterns::default();
        let i = patterns.converter(&tc);
        ArithToLlvm::populate(&mut patterns, i);
        MemrefToLlvm::populate(&mut patterns, i, MemrefOptions { llvm, aligned_alloc: false, generic: false });
        FuncToLlvm::populate(&mut patterns, i, llvm);
        patterns.add_with(i, GpuLaunchLowering { opts: llvm });
        let target = llvm_target();
        Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)?;
        for o in body.block_ops(blk) {
            if body[o].is::<spirv::ModuleOp>() && !encode_kernel_name(body, o) {
                return Err(Error(alloc::string::String::from("The module must contain exactly one entry point function")));
            }
        }
        Ok(())
    }
}
