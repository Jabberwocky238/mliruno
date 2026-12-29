use crate::mlir;

/// 上游 `LdStMatrixEltType`：`#nvvm.ld_st_matrix_elt_type<b16>`
#[mlir::attr(
    "nvvm.ld_st_matrix_elt_type",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum LdStMatrixEltType {
    b16,
    b8,
    #[case = "b8x16.b6x16_p32"]
    b8x16_b6x16_p32,
    #[case = "b8x16.b4x16_p64"]
    b8x16_b4x16_p64,
}
