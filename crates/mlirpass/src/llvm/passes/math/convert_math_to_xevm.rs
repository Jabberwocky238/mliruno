use crate::{Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, MathToXevm, MathXevmOptions, Mode, OpId};

#[crate::pass("convert-math-to-xevm")]
pub struct ConvertMathToXevm {
    #[opt("convert-arith", default = true)]
    convert_arith: bool,
    #[opt("convert-to-ocl")]
    convert_to_ocl: bool,
}

impl crate::Run for ConvertMathToXevm {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &mlirpass::Exec<'_>) -> Result<(), mlirformat::Error> {
        let mut patterns = ConversionPatterns::default();
        MathToXevm::populate(&mut patterns, MathXevmOptions { convert_arith: self.convert_arith, convert_to_ocl: self.convert_to_ocl });
        let mut target = ConversionTarget::default();
        target.legal_dialect("builtin").legal_dialect("llvm");
        Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
    }
}
