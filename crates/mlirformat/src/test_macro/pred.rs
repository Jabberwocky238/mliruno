use crate::mlir;

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum Pred {
    eq,
    ne,
    slt,
}
