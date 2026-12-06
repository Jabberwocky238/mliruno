use super::*;

/// `linalg.conv_2d_ngchw_gfchw_q`（OpDSL）
#[mlir::linalg_named(
    "linalg.conv_2d_ngchw_gfchw_q",
    memo = ["(d0, d1, d2, d3, d4, d5, d6, d7)[s0, s1, s2, s3, s4, s5, s6, s7, s8, s9, s10, s11] -> (d0, d1, d5, d3 * s4 + d6 * s6, d4 * s8 + d7 * s10)", "(d0, d1, d2, d3, d4, d5, d6, d7)[s0, s1, s2, s3, s4, s5, s6, s7, s8, s9, s10, s11] -> (d1, d2, d5, d6, d7)", "(d0, d1, d2, d3, d4, d5, d6, d7)[s0, s1, s2, s3, s4, s5, s6, s7, s8, s9, s10, s11] -> ()", "(d0, d1, d2, d3, d4, d5, d6, d7)[s0, s1, s2, s3, s4, s5, s6, s7, s8, s9, s10, s11] -> ()", "(d0, d1, d2, d3, d4, d5, d6, d7)[s0, s1, s2, s3, s4, s5, s6, s7, s8, s9, s10, s11] -> (d0, d1, d2, d3, d4)"],
    binds(s4 = strides[0], s6 = dilations[0], s8 = strides[1], s10 = dilations[1]),
    body = "add(arg4, mul(sub(cast_signed(arg0, arg4), cast_signed(arg2, arg4)), sub(cast_signed(arg1, arg4), cast_signed(arg3, arg4))))",
    attrs(dilations, strides)
)]
pub struct Conv2dNgchwGfchwQ;
