use mlirformat::{arith, func, Error};

use crate::pass;
use crate::{AsyncRuntimeStorage, AsyncToLlvm, LlvmConverter, LlvmOptions};
use crate::{Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mode, OpId, Run};

/// ConvertAsyncToLLVMPass (AsyncToLLVM.cpp): the async runtime ops as calls of the Async Runtime
/// API, the coroutine ops LLVM coroutine intrinsics, the async types of functions pointers
#[pass("convert-async-to-llvm", on = "builtin.module")]
pub struct ConvertAsyncToLlvm;

impl Run for ConvertAsyncToLlvm {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &mlirpass::Exec<'_>) -> Result<(), Error> {
        AsyncToLlvm::declare_api(body, op);
        let llvm = LlvmOptions::derived().at(body, op);
        let mut llvm_tc = LlvmConverter::build(llvm);
        AsyncToLlvm::types(&mut llvm_tc);
        let async_tc = AsyncToLlvm::converter();
        let mut patterns = ConversionPatterns::default();
        let a = patterns.converter(&async_tc);
        let l = patterns.converter(&llvm_tc);
        AsyncToLlvm::populate(&mut patterns, a);
        AsyncRuntimeStorage::populate(&mut patterns, l);
        let mut target = ConversionTarget::default();
        target.legal_op(mlirpass::op_key!(arith::Constant)).legal_op(mlirpass::op_key!(func::Constant)).legal_op(mlirpass::op_key!(mlirformat::builtin::UnrealizedConversionCast));
        target.legal_dialect("llvm");
        target.illegal_dialect("async");
        let tc = &async_tc;
        target.dynamic_op(mlirpass::op_key!(func::FuncOp), move |b, o| {
            let f = b[o].typed::<func::FuncOp>()?;
            let mlirformat::Type::Function(fty) = &f.function_type else { return Some(true) };
            Some(fty.inputs.iter().chain(&fty.results).all(|t| tc.is_legal(t)))
        });
        target.dynamic_op(mlirpass::op_key!(func::Return), move |b, o| Some(tc.is_legal_op(b, o)));
        target.dynamic_op(mlirpass::op_key!(func::Call), move |b, o| Some(tc.is_legal_op(b, o)));
        Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
    }
}
