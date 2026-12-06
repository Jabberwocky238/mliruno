use super::*;

/// `linalg.conv_2d_nchw_fchw`（OpDSL）
#[mlir::linalg_named(
    "linalg.conv_2d_nchw_fchw",
    memo = ["(d0, d1, d2, d3, d4, d5, d6)[s0, s1, s2, s3, s4, s5, s6, s7, s8, s9, s10] -> (d0, d4, d2 * s3 + d5 * s5, d3 * s7 + d6 * s9)", "(d0, d1, d2, d3, d4, d5, d6)[s0, s1, s2, s3, s4, s5, s6, s7, s8, s9, s10] -> (d1, d4, d5, d6)", "(d0, d1, d2, d3, d4, d5, d6)[s0, s1, s2, s3, s4, s5, s6, s7, s8, s9, s10] -> (d0, d1, d2, d3)"],
    binds(s3 = strides[0], s5 = dilations[0], s7 = strides[1], s9 = dilations[1]),
    body = "add(arg2, mul(cast_signed(arg0, arg2), cast_signed(arg1, arg2)))",
    attrs(dilations, strides)
)]
pub struct Conv2dNchwFchw;
