use super::*;

/// `linalg.conv_3d_ncdhw_fcdhw`（OpDSL）
#[mlir::linalg_named(
    "linalg.conv_3d_ncdhw_fcdhw",
    memo = ["(d0, d1, d2, d3, d4, d5, d6, d7, d8)[s0, s1, s2, s3, s4, s5, s6, s7, s8, s9, s10, s11, s12, s13, s14] -> (d0, d5, d2 * s3 + d6 * s5, d3 * s7 + d7 * s9, d4 * s11 + d8 * s13)", "(d0, d1, d2, d3, d4, d5, d6, d7, d8)[s0, s1, s2, s3, s4, s5, s6, s7, s8, s9, s10, s11, s12, s13, s14] -> (d1, d5, d6, d7, d8)", "(d0, d1, d2, d3, d4, d5, d6, d7, d8)[s0, s1, s2, s3, s4, s5, s6, s7, s8, s9, s10, s11, s12, s13, s14] -> (d0, d1, d2, d3, d4)"],
    binds(s3 = strides[0], s5 = dilations[0], s7 = strides[1], s9 = dilations[1], s11 = strides[2], s13 = dilations[2]),
    body = "add(arg2, mul(cast_signed(arg0, arg2), cast_signed(arg1, arg2)))",
    attrs(dilations, strides)
)]
pub struct Conv3dNcdhwFcdhw;
