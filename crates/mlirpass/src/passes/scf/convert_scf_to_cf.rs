use crate::{ScfToCf};
use mlirformat::Error;
use crate::pass;
use crate::{Action, Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mode, OpId};

#[pass("convert-scf-to-cf", extra = ["allow-pattern-rollback"], local)]
pub fn convert_scf_to_cf<'a>(body: &mut Body<'a>, op: OpId) -> Result<(), Error> {
    let mut patterns = ConversionPatterns::default();
    ScfToCf::populate(&mut patterns);
    let mut target = ConversionTarget::default();
    for o in [crate::op_key!(mlirformat::scf::ForallOp), crate::op_key!(mlirformat::scf_hand::For), crate::op_key!(mlirformat::scf_hand::If), crate::op_key!(mlirformat::scf_hand::IndexSwitch), crate::op_key!(mlirformat::scf::ParallelOp), crate::op_key!(mlirformat::scf_hand::While), crate::op_key!(mlirformat::scf_hand::ExecuteRegion)] {
        target.illegal_op(o);
    }
    target.unknown(Action::Legal);
    Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
}
