use super::*;

/// `linalg.conv_1d`（OpDSL）
#[mlir::linalg_named(
    "linalg.conv_1d",
    memo = ["(d0, d1)[s0, s1] -> (d0 + d1)", "(d0, d1)[s0, s1] -> (d1)", "(d0, d1)[s0, s1] -> (d0)"],
    body = "add(arg2, mul(cast_signed(arg0, arg2), cast_signed(arg1, arg2)))"
)]
pub struct Conv1d;
