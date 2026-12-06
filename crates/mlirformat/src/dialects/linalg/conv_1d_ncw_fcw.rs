use super::*;

/// `linalg.conv_1d_ncw_fcw`（OpDSL）
#[mlir::linalg_named(
    "linalg.conv_1d_ncw_fcw",
    memo = ["(d0, d1, d2, d3, d4)[s0, s1, s2, s3, s4, s5, s6] -> (d0, d3, d2 * s3 + d4 * s5)", "(d0, d1, d2, d3, d4)[s0, s1, s2, s3, s4, s5, s6] -> (d1, d3, d4)", "(d0, d1, d2, d3, d4)[s0, s1, s2, s3, s4, s5, s6] -> (d0, d1, d2)"],
    binds(s3 = strides[0], s5 = dilations[0]),
    body = "add(arg2, mul(cast_signed(arg0, arg2), cast_signed(arg1, arg2)))",
    attrs(dilations, strides)
)]
pub struct Conv1dNcwFcw;
