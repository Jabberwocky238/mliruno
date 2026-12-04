use crate::pass;
use crate::{encode_bind_attribute, llvm_target, spirv_types, LlvmConverter, LlvmOptions, SpirvToLlvm, SpirvToLlvmOptions};
use crate::{Body, ConversionConfig, ConversionPatterns, Converter, Mode, OpId, Run};
use mlirformat::Error;

/// ConvertSPIRVToLLVMPass (SPIRVToLLVMPass.cpp)
#[pass("convert-spirv-to-llvm", on = "builtin.module")]
pub struct ConvertSpirvToLlvm {
    #[opt("client-api", default = "Unknown".into())]
    client_api: alloc::string::String,
}

impl Run for ConvertSpirvToLlvm {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &mlirpass::Exec<'_>) -> Result<(), Error> {
        let opencl = self.client_api == "OpenCL";
        let options = SpirvToLlvmOptions { llvm: LlvmOptions::derived().at(body, op), opencl };
        let mut tc = LlvmConverter::build(options.llvm);
        encode_bind_attribute(body, op);
        spirv_types(&mut tc, opencl);
        let mut patterns = ConversionPatterns::default();
        let i = patterns.converter(&tc);
        SpirvToLlvm::populate(&mut patterns, i);
        SpirvToLlvm::populate_more(&mut patterns, i, options);
        let mut target = llvm_target();
        target.illegal_dialect("spirv");
        target.legal_op(mlirpass::op_key!(mlirformat::builtin::ModuleOp));
        Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
    }
}
