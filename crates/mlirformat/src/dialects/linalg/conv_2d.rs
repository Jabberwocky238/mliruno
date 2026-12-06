use super::*;

/// `linalg.conv_2d`（OpDSL）
#[mlir::linalg_named(
    "linalg.conv_2d",
    memo = ["(d0, d1, d2, d3)[s0, s1, s2, s3] -> (d0 + d2, d1 + d3)", "(d0, d1, d2, d3)[s0, s1, s2, s3] -> (d2, d3)", "(d0, d1, d2, d3)[s0, s1, s2, s3] -> (d0, d1)"],
    body = "add(arg2, mul(cast_signed(arg0, arg2), cast_signed(arg1, arg2)))"
)]
pub struct Conv2d;
