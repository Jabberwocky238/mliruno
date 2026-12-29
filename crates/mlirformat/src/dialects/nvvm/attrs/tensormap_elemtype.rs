use crate::mlir;

/// 上游 `TensormapElemtype`：`#nvvm.tensormap_elemtype<u8>`
#[mlir::attr(
    "nvvm.tensormap_elemtype",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TensormapElemtype {
    u8,
    u16,
    u32,
    s32,
    u64,
    s64,
    f16,
    f32,
    #[case = "f32.ftz"]
    f32_ftz,
    f64,
    bf16,
    tf32,
    #[case = "tf32.ftz"]
    tf32_ftz,
    b4x16,
    b4x16_p64,
    b6x16_p32,
}
