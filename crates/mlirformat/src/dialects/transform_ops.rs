//! The transform ops of a custom form of MLIR's C++, and the function-like ops of other
//! dialects that read as MLIR's function interface

use super::hand;
use crate::common::Template;
use crate::{r#async, emitc, ml_program, transform};
use alloc::vec::Vec;

pub fn templates() -> Vec<Template> {
    alloc::vec![
        hand::func::<transform::NamedSequenceOp<'static>>(transform::NamedSequenceOp::template()),
        hand::func::<r#async::FuncOp<'static>>(r#async::FuncOp::template()),
        hand::func::<emitc::FuncOp<'static>>(emitc::FuncOp::template()),
        hand::func::<ml_program::FuncOp<'static>>(ml_program::FuncOp::template()),
    ]
}
