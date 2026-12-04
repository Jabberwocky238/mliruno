use alloc::format;
use alloc::string::String;

use mlirformat::Error;

use crate::{AmdChipset, Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, LlvmConverter, LlvmOptions, MathRocdlOptions, MathToRocdl, Mode, OpId};

/// The ops the conversion makes illegal
fn illegal_llvm() -> [core::any::TypeId; 13] {
    [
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
        mlirpass::op_key!(mlirformat::llvm::SinOp),
        mlirpass::op_key!(mlirformat::llvm::SqrtOp),
    ]
}

#[crate::pass("convert-math-to-rocdl", on = "builtin.module")]
pub struct ConvertMathToRocdl {
    #[opt("chipset")]
    chipset: String,
}

impl crate::Run for ConvertMathToRocdl {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &mlirpass::Exec<'_>) -> Result<(), Error> {
        let chipset = match &*self.chipset {
            "" => None,
            c => Some(AmdChipset::try_from(c).map_err(|_| Error(format!("invalid chipset name: {c}")))?),
        };
        let tc = LlvmConverter::build(LlvmOptions::derived().at(body, op));
        let mut patterns = ConversionPatterns::default();
        let i = patterns.converter(&tc);
        MathToRocdl::populate(&mut patterns, i, MathRocdlOptions::new(chipset));
        let mut target = ConversionTarget::default();
        for d in ["builtin", "func", "vector", "llvm", "rocdl"] {
            target.legal_dialect(d);
        }
        for o in illegal_llvm() {
            target.illegal_op(o);
        }
        Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
    }
}
