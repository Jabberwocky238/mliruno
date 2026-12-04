//! The `rocdl` dialect, as upstream's `ROCDLOps.td`, `LLVMTypes.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use mlirformat::mlir;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;
use mlirformat::Type;
use mlirformat::ValueId;
use mlirformat::__Vec as Vec;

mod asyncmark;
pub use asyncmark::*;
mod ballot;
pub use ballot::*;
mod barrier;
pub use barrier::*;
mod cluster_id_x;
pub use cluster_id_x::*;
mod cluster_id_y;
pub use cluster_id_y::*;
mod cluster_id_z;
pub use cluster_id_z::*;
mod cluster_load_async_to_lds_b128;
pub use cluster_load_async_to_lds_b128::*;
mod cluster_load_async_to_lds_b32;
pub use cluster_load_async_to_lds_b32::*;
mod cluster_load_async_to_lds_b64;
pub use cluster_load_async_to_lds_b64::*;
mod cluster_load_async_to_lds_b8;
pub use cluster_load_async_to_lds_b8::*;
mod cluster_workgroup_id_x;
pub use cluster_workgroup_id_x::*;
mod cluster_workgroup_id_y;
pub use cluster_workgroup_id_y::*;
mod cluster_workgroup_id_z;
pub use cluster_workgroup_id_z::*;
mod cos;
pub use cos::*;
mod cvt_f32_bf8;
pub use cvt_f32_bf8::*;
mod cvt_f32_fp8;
pub use cvt_f32_fp8::*;
mod cvt_pk_bf8_f32;
pub use cvt_pk_bf8_f32::*;
mod cvt_pk_f32_bf8;
pub use cvt_pk_f32_bf8::*;
mod cvt_pk_f32_fp8;
pub use cvt_pk_f32_fp8::*;
mod cvt_pk_fp8_f32;
pub use cvt_pk_fp8_f32::*;
mod cvt_pkrtz;
pub use cvt_pkrtz::*;
mod cvt_scale_pk16_bf16_bf6;
pub use cvt_scale_pk16_bf16_bf6::*;
mod cvt_scale_pk16_bf16_fp6;
pub use cvt_scale_pk16_bf16_fp6::*;
mod cvt_scale_pk16_f16_bf6;
pub use cvt_scale_pk16_f16_bf6::*;
mod cvt_scale_pk16_f16_fp6;
pub use cvt_scale_pk16_f16_fp6::*;
mod cvt_scale_pk16_f32_bf6;
pub use cvt_scale_pk16_f32_bf6::*;
mod cvt_scale_pk16_f32_fp6;
pub use cvt_scale_pk16_f32_fp6::*;
mod cvt_scale_pk8_bf16_bf8;
pub use cvt_scale_pk8_bf16_bf8::*;
mod cvt_scale_pk8_bf16_fp4;
pub use cvt_scale_pk8_bf16_fp4::*;
mod cvt_scale_pk8_bf16_fp8;
pub use cvt_scale_pk8_bf16_fp8::*;
mod cvt_scale_pk8_f16_bf8;
pub use cvt_scale_pk8_f16_bf8::*;
mod cvt_scale_pk8_f16_fp4;
pub use cvt_scale_pk8_f16_fp4::*;
mod cvt_scale_pk8_f16_fp8;
pub use cvt_scale_pk8_f16_fp8::*;
mod cvt_scale_pk8_f32_bf8;
pub use cvt_scale_pk8_f32_bf8::*;
mod cvt_scale_pk8_f32_fp4;
pub use cvt_scale_pk8_f32_fp4::*;
mod cvt_scale_pk8_f32_fp8;
pub use cvt_scale_pk8_f32_fp8::*;
mod cvt_scalef32_2xpk16_bf6_f32;
pub use cvt_scalef32_2xpk16_bf6_f32::*;
mod cvt_scalef32_2xpk16_fp6_f32;
pub use cvt_scalef32_2xpk16_fp6_f32::*;
mod cvt_scalef32_f16_bf8;
pub use cvt_scalef32_f16_bf8::*;
mod cvt_scalef32_f16_fp8;
pub use cvt_scalef32_f16_fp8::*;
mod cvt_scalef32_f32_bf8;
pub use cvt_scalef32_f32_bf8::*;
mod cvt_scalef32_f32_fp8;
pub use cvt_scalef32_f32_fp8::*;
mod cvt_scalef32_pk16_bf6_bf16;
pub use cvt_scalef32_pk16_bf6_bf16::*;
mod cvt_scalef32_pk16_bf6_f16;
pub use cvt_scalef32_pk16_bf6_f16::*;
mod cvt_scalef32_pk16_bf6_f32;
pub use cvt_scalef32_pk16_bf6_f32::*;
mod cvt_scalef32_pk16_fp6_bf16;
pub use cvt_scalef32_pk16_fp6_bf16::*;
mod cvt_scalef32_pk16_fp6_f16;
pub use cvt_scalef32_pk16_fp6_f16::*;
mod cvt_scalef32_pk16_fp6_f32;
pub use cvt_scalef32_pk16_fp6_f32::*;
mod cvt_scalef32_pk32_bf16_bf6;
pub use cvt_scalef32_pk32_bf16_bf6::*;
mod cvt_scalef32_pk32_bf16_fp6;
pub use cvt_scalef32_pk32_bf16_fp6::*;
mod cvt_scalef32_pk32_bf6_bf16;
pub use cvt_scalef32_pk32_bf6_bf16::*;
mod cvt_scalef32_pk32_bf6_f16;
pub use cvt_scalef32_pk32_bf6_f16::*;
mod cvt_scalef32_pk32_f16_bf6;
pub use cvt_scalef32_pk32_f16_bf6::*;
mod cvt_scalef32_pk32_f16_fp6;
pub use cvt_scalef32_pk32_f16_fp6::*;
mod cvt_scalef32_pk32_f32_bf6;
pub use cvt_scalef32_pk32_f32_bf6::*;
mod cvt_scalef32_pk32_f32_fp6;
pub use cvt_scalef32_pk32_f32_fp6::*;
mod cvt_scalef32_pk32_fp6_bf16;
pub use cvt_scalef32_pk32_fp6_bf16::*;
mod cvt_scalef32_pk32_fp6_f16;
pub use cvt_scalef32_pk32_fp6_f16::*;
mod cvt_scalef32_pk8_bf8_bf16;
pub use cvt_scalef32_pk8_bf8_bf16::*;
mod cvt_scalef32_pk8_bf8_f16;
pub use cvt_scalef32_pk8_bf8_f16::*;
mod cvt_scalef32_pk8_bf8_f32;
pub use cvt_scalef32_pk8_bf8_f32::*;
mod cvt_scalef32_pk8_fp4_bf16;
pub use cvt_scalef32_pk8_fp4_bf16::*;
mod cvt_scalef32_pk8_fp4_f16;
pub use cvt_scalef32_pk8_fp4_f16::*;
mod cvt_scalef32_pk8_fp4_f32;
pub use cvt_scalef32_pk8_fp4_f32::*;
mod cvt_scalef32_pk8_fp8_bf16;
pub use cvt_scalef32_pk8_fp8_bf16::*;
mod cvt_scalef32_pk8_fp8_f16;
pub use cvt_scalef32_pk8_fp8_f16::*;
mod cvt_scalef32_pk8_fp8_f32;
pub use cvt_scalef32_pk8_fp8_f32::*;
mod cvt_scalef32_pk_bf16_bf8;
pub use cvt_scalef32_pk_bf16_bf8::*;
mod cvt_scalef32_pk_bf16_fp4;
pub use cvt_scalef32_pk_bf16_fp4::*;
mod cvt_scalef32_pk_bf16_fp8;
pub use cvt_scalef32_pk_bf16_fp8::*;
mod cvt_scalef32_pk_bf8_bf16;
pub use cvt_scalef32_pk_bf8_bf16::*;
mod cvt_scalef32_pk_bf8_f16;
pub use cvt_scalef32_pk_bf8_f16::*;
mod cvt_scalef32_pk_bf8_f32;
pub use cvt_scalef32_pk_bf8_f32::*;
mod cvt_scalef32_pk_f16_bf8;
pub use cvt_scalef32_pk_f16_bf8::*;
mod cvt_scalef32_pk_f16_fp4;
pub use cvt_scalef32_pk_f16_fp4::*;
mod cvt_scalef32_pk_f16_fp8;
pub use cvt_scalef32_pk_f16_fp8::*;
mod cvt_scalef32_pk_f32_bf8;
pub use cvt_scalef32_pk_f32_bf8::*;
mod cvt_scalef32_pk_f32_fp4;
pub use cvt_scalef32_pk_f32_fp4::*;
mod cvt_scalef32_pk_f32_fp8;
pub use cvt_scalef32_pk_f32_fp8::*;
mod cvt_scalef32_pk_fp4_bf16;
pub use cvt_scalef32_pk_fp4_bf16::*;
mod cvt_scalef32_pk_fp4_f16;
pub use cvt_scalef32_pk_fp4_f16::*;
mod cvt_scalef32_pk_fp4_f32;
pub use cvt_scalef32_pk_fp4_f32::*;
mod cvt_scalef32_pk_fp8_bf16;
pub use cvt_scalef32_pk_fp8_bf16::*;
mod cvt_scalef32_pk_fp8_f16;
pub use cvt_scalef32_pk_fp8_f16::*;
mod cvt_scalef32_pk_fp8_f32;
pub use cvt_scalef32_pk_fp8_f32::*;
mod cvt_scalef32_sr_bf8_bf16;
pub use cvt_scalef32_sr_bf8_bf16::*;
mod cvt_scalef32_sr_bf8_f16;
pub use cvt_scalef32_sr_bf8_f16::*;
mod cvt_scalef32_sr_bf8_f32;
pub use cvt_scalef32_sr_bf8_f32::*;
mod cvt_scalef32_sr_fp8_bf16;
pub use cvt_scalef32_sr_fp8_bf16::*;
mod cvt_scalef32_sr_fp8_f16;
pub use cvt_scalef32_sr_fp8_f16::*;
mod cvt_scalef32_sr_fp8_f32;
pub use cvt_scalef32_sr_fp8_f32::*;
mod cvt_scalef32_sr_pk16_bf6_bf16;
pub use cvt_scalef32_sr_pk16_bf6_bf16::*;
mod cvt_scalef32_sr_pk16_bf6_f16;
pub use cvt_scalef32_sr_pk16_bf6_f16::*;
mod cvt_scalef32_sr_pk16_bf6_f32;
pub use cvt_scalef32_sr_pk16_bf6_f32::*;
mod cvt_scalef32_sr_pk16_fp6_bf16;
pub use cvt_scalef32_sr_pk16_fp6_bf16::*;
mod cvt_scalef32_sr_pk16_fp6_f16;
pub use cvt_scalef32_sr_pk16_fp6_f16::*;
mod cvt_scalef32_sr_pk16_fp6_f32;
pub use cvt_scalef32_sr_pk16_fp6_f32::*;
mod cvt_scalef32_sr_pk32_bf6_bf16;
pub use cvt_scalef32_sr_pk32_bf6_bf16::*;
mod cvt_scalef32_sr_pk32_bf6_f16;
pub use cvt_scalef32_sr_pk32_bf6_f16::*;
mod cvt_scalef32_sr_pk32_bf6_f32;
pub use cvt_scalef32_sr_pk32_bf6_f32::*;
mod cvt_scalef32_sr_pk32_fp6_bf16;
pub use cvt_scalef32_sr_pk32_fp6_bf16::*;
mod cvt_scalef32_sr_pk32_fp6_f16;
pub use cvt_scalef32_sr_pk32_fp6_f16::*;
mod cvt_scalef32_sr_pk32_fp6_f32;
pub use cvt_scalef32_sr_pk32_fp6_f32::*;
mod cvt_scalef32_sr_pk8_bf8_bf16;
pub use cvt_scalef32_sr_pk8_bf8_bf16::*;
mod cvt_scalef32_sr_pk8_bf8_f16;
pub use cvt_scalef32_sr_pk8_bf8_f16::*;
mod cvt_scalef32_sr_pk8_bf8_f32;
pub use cvt_scalef32_sr_pk8_bf8_f32::*;
mod cvt_scalef32_sr_pk8_fp4_bf16;
pub use cvt_scalef32_sr_pk8_fp4_bf16::*;
mod cvt_scalef32_sr_pk8_fp4_f16;
pub use cvt_scalef32_sr_pk8_fp4_f16::*;
mod cvt_scalef32_sr_pk8_fp4_f32;
pub use cvt_scalef32_sr_pk8_fp4_f32::*;
mod cvt_scalef32_sr_pk8_fp8_bf16;
pub use cvt_scalef32_sr_pk8_fp8_bf16::*;
mod cvt_scalef32_sr_pk8_fp8_f16;
pub use cvt_scalef32_sr_pk8_fp8_f16::*;
mod cvt_scalef32_sr_pk8_fp8_f32;
pub use cvt_scalef32_sr_pk8_fp8_f32::*;
mod cvt_scalef32_sr_pk_fp4_bf16;
pub use cvt_scalef32_sr_pk_fp4_bf16::*;
mod cvt_scalef32_sr_pk_fp4_f16;
pub use cvt_scalef32_sr_pk_fp4_f16::*;
mod cvt_scalef32_sr_pk_fp4_f32;
pub use cvt_scalef32_sr_pk_fp4_f32::*;
mod cvt_sr_bf8_f32;
pub use cvt_sr_bf8_f32::*;
mod cvt_sr_fp8_f32;
pub use cvt_sr_fp8_f32::*;
mod ds_atomic_async_barrier_arrive_b64;
pub use ds_atomic_async_barrier_arrive_b64::*;
mod ds_atomic_barrier_arrive_rtn_b64;
pub use ds_atomic_barrier_arrive_rtn_b64::*;
mod ds_bpermute;
pub use ds_bpermute::*;
mod ds_load_tr16_b128;
pub use ds_load_tr16_b128::*;
mod ds_load_tr4_b64;
pub use ds_load_tr4_b64::*;
mod ds_load_tr6_b96;
pub use ds_load_tr6_b96::*;
mod ds_load_tr8_b64;
pub use ds_load_tr8_b64::*;
mod ds_swizzle;
pub use ds_swizzle::*;
mod exp;
pub use exp::*;
mod exp2;
pub use exp2::*;
mod flat_prefetch;
pub use flat_prefetch::*;
mod fmed3;
pub use fmed3::*;
mod global_load_async_lds;
pub use global_load_async_lds::*;
mod global_load_async_to_lds_b128;
pub use global_load_async_to_lds_b128::*;
mod global_load_async_to_lds_b32;
pub use global_load_async_to_lds_b32::*;
mod global_load_async_to_lds_b64;
pub use global_load_async_to_lds_b64::*;
mod global_load_async_to_lds_b8;
pub use global_load_async_to_lds_b8::*;
mod global_load_lds;
pub use global_load_lds::*;
mod global_load_tr4_b64;
pub use global_load_tr4_b64::*;
mod global_load_tr6_b96;
pub use global_load_tr6_b96::*;
mod global_load_tr_b128;
pub use global_load_tr_b128::*;
mod global_load_tr_b64;
pub use global_load_tr_b64::*;
mod global_prefetch;
pub use global_prefetch::*;
mod global_store_async_from_lds_b128;
pub use global_store_async_from_lds_b128::*;
mod global_store_async_from_lds_b32;
pub use global_store_async_from_lds_b32::*;
mod global_store_async_from_lds_b64;
pub use global_store_async_from_lds_b64::*;
mod global_store_async_from_lds_b8;
pub use global_store_async_from_lds_b8::*;
mod iglp_opt;
pub use iglp_opt::*;
mod load_async_to_lds;
pub use load_async_to_lds::*;
mod load_to_lds;
pub use load_to_lds::*;
mod log;
pub use log::*;
mod make_buffer_rsrc;
pub use make_buffer_rsrc::*;
mod mbcnt_hi;
pub use mbcnt_hi::*;
mod mbcnt_lo;
pub use mbcnt_lo::*;
mod op_dot4_f32_bf8_bf8;
pub use op_dot4_f32_bf8_bf8::*;
mod op_dot4_f32_bf8_fp8;
pub use op_dot4_f32_bf8_fp8::*;
mod op_dot4_f32_fp8_bf8;
pub use op_dot4_f32_fp8_bf8::*;
mod op_dot4_f32_fp8_fp8;
pub use op_dot4_f32_fp8_fp8::*;
mod op_ds_read_tr16_b64;
pub use op_ds_read_tr16_b64::*;
mod op_ds_read_tr4_b64;
pub use op_ds_read_tr4_b64::*;
mod op_ds_read_tr6_b96;
pub use op_ds_read_tr6_b96::*;
mod op_ds_read_tr8_b64;
pub use op_ds_read_tr8_b64::*;
mod op_fdot2;
pub use op_fdot2::*;
mod op_fdot2_bf16_bf16;
pub use op_fdot2_bf16_bf16::*;
mod op_fdot2_f16_f16;
pub use op_fdot2_f16_f16::*;
mod op_fdot2_f32_bf16;
pub use op_fdot2_f32_bf16::*;
mod op_mfma_f32_16x16x16bf16_1k;
pub use op_mfma_f32_16x16x16bf16_1k::*;
mod op_mfma_f32_16x16x16f16;
pub use op_mfma_f32_16x16x16f16::*;
mod op_mfma_f32_16x16x1f32;
pub use op_mfma_f32_16x16x1f32::*;
mod op_mfma_f32_16x16x2bf16;
pub use op_mfma_f32_16x16x2bf16::*;
mod op_mfma_f32_16x16x32_bf16;
pub use op_mfma_f32_16x16x32_bf16::*;
mod op_mfma_f32_16x16x32_bf8_bf8;
pub use op_mfma_f32_16x16x32_bf8_bf8::*;
mod op_mfma_f32_16x16x32_bf8_fp8;
pub use op_mfma_f32_16x16x32_bf8_fp8::*;
mod op_mfma_f32_16x16x32_f16;
pub use op_mfma_f32_16x16x32_f16::*;
mod op_mfma_f32_16x16x32_fp8_bf8;
pub use op_mfma_f32_16x16x32_fp8_bf8::*;
mod op_mfma_f32_16x16x32_fp8_fp8;
pub use op_mfma_f32_16x16x32_fp8_fp8::*;
mod op_mfma_f32_16x16x4bf16_1k;
pub use op_mfma_f32_16x16x4bf16_1k::*;
mod op_mfma_f32_16x16x4f16;
pub use op_mfma_f32_16x16x4f16::*;
mod op_mfma_f32_16x16x4f32;
pub use op_mfma_f32_16x16x4f32::*;
mod op_mfma_f32_16x16x8_xf32;
pub use op_mfma_f32_16x16x8_xf32::*;
mod op_mfma_f32_16x16x8bf16;
pub use op_mfma_f32_16x16x8bf16::*;
mod op_mfma_f32_32x32x16_bf16;
pub use op_mfma_f32_32x32x16_bf16::*;
mod op_mfma_f32_32x32x16_bf8_bf8;
pub use op_mfma_f32_32x32x16_bf8_bf8::*;
mod op_mfma_f32_32x32x16_bf8_fp8;
pub use op_mfma_f32_32x32x16_bf8_fp8::*;
mod op_mfma_f32_32x32x16_f16;
pub use op_mfma_f32_32x32x16_f16::*;
mod op_mfma_f32_32x32x16_fp8_bf8;
pub use op_mfma_f32_32x32x16_fp8_bf8::*;
mod op_mfma_f32_32x32x16_fp8_fp8;
pub use op_mfma_f32_32x32x16_fp8_fp8::*;
mod op_mfma_f32_32x32x1f32;
pub use op_mfma_f32_32x32x1f32::*;
mod op_mfma_f32_32x32x2bf16;
pub use op_mfma_f32_32x32x2bf16::*;
mod op_mfma_f32_32x32x2f32;
pub use op_mfma_f32_32x32x2f32::*;
mod op_mfma_f32_32x32x4_xf32;
pub use op_mfma_f32_32x32x4_xf32::*;
mod op_mfma_f32_32x32x4bf16;
pub use op_mfma_f32_32x32x4bf16::*;
mod op_mfma_f32_32x32x4bf16_1k;
pub use op_mfma_f32_32x32x4bf16_1k::*;
mod op_mfma_f32_32x32x4f16;
pub use op_mfma_f32_32x32x4f16::*;
mod op_mfma_f32_32x32x8bf16_1k;
pub use op_mfma_f32_32x32x8bf16_1k::*;
mod op_mfma_f32_32x32x8f16;
pub use op_mfma_f32_32x32x8f16::*;
mod op_mfma_f32_4x4x1f32;
pub use op_mfma_f32_4x4x1f32::*;
mod op_mfma_f32_4x4x2bf16;
pub use op_mfma_f32_4x4x2bf16::*;
mod op_mfma_f32_4x4x4bf16_1k;
pub use op_mfma_f32_4x4x4bf16_1k::*;
mod op_mfma_f32_4x4x4f16;
pub use op_mfma_f32_4x4x4f16::*;
mod op_mfma_f64_16x16x4f64;
pub use op_mfma_f64_16x16x4f64::*;
mod op_mfma_f64_4x4x4f64;
pub use op_mfma_f64_4x4x4f64::*;
mod op_mfma_i32_16x16x16i8;
pub use op_mfma_i32_16x16x16i8::*;
mod op_mfma_i32_16x16x32_i8;
pub use op_mfma_i32_16x16x32_i8::*;
mod op_mfma_i32_16x16x4i8;
pub use op_mfma_i32_16x16x4i8::*;
mod op_mfma_i32_16x16x64_i8;
pub use op_mfma_i32_16x16x64_i8::*;
mod op_mfma_i32_32x32x16_i8;
pub use op_mfma_i32_32x32x16_i8::*;
mod op_mfma_i32_32x32x32_i8;
pub use op_mfma_i32_32x32x32_i8::*;
mod op_mfma_i32_32x32x4i8;
pub use op_mfma_i32_32x32x4i8::*;
mod op_mfma_i32_32x32x8i8;
pub use op_mfma_i32_32x32x8i8::*;
mod op_mfma_i32_4x4x4i8;
pub use op_mfma_i32_4x4x4i8::*;
mod op_mfma_scale_f32_16x16x128_f8f6f4;
pub use op_mfma_scale_f32_16x16x128_f8f6f4::*;
mod op_mfma_scale_f32_32x32x64_f8f6f4;
pub use op_mfma_scale_f32_32x32x64_f8f6f4::*;
mod op_sdot2;
pub use op_sdot2::*;
mod op_sdot4;
pub use op_sdot4::*;
mod op_sdot8;
pub use op_sdot8::*;
mod op_smfmac_f32_16x16x128_bf8_bf8;
pub use op_smfmac_f32_16x16x128_bf8_bf8::*;
mod op_smfmac_f32_16x16x128_bf8_fp8;
pub use op_smfmac_f32_16x16x128_bf8_fp8::*;
mod op_smfmac_f32_16x16x128_fp8_bf8;
pub use op_smfmac_f32_16x16x128_fp8_bf8::*;
mod op_smfmac_f32_16x16x128_fp8_fp8;
pub use op_smfmac_f32_16x16x128_fp8_fp8::*;
mod op_smfmac_f32_16x16x32_bf16;
pub use op_smfmac_f32_16x16x32_bf16::*;
mod op_smfmac_f32_16x16x32_f16;
pub use op_smfmac_f32_16x16x32_f16::*;
mod op_smfmac_f32_16x16x64_bf16;
pub use op_smfmac_f32_16x16x64_bf16::*;
mod op_smfmac_f32_16x16x64_bf8_bf8;
pub use op_smfmac_f32_16x16x64_bf8_bf8::*;
mod op_smfmac_f32_16x16x64_bf8_fp8;
pub use op_smfmac_f32_16x16x64_bf8_fp8::*;
mod op_smfmac_f32_16x16x64_f16;
pub use op_smfmac_f32_16x16x64_f16::*;
mod op_smfmac_f32_16x16x64_fp8_bf8;
pub use op_smfmac_f32_16x16x64_fp8_bf8::*;
mod op_smfmac_f32_16x16x64_fp8_fp8;
pub use op_smfmac_f32_16x16x64_fp8_fp8::*;
mod op_smfmac_f32_32x32x16_bf16;
pub use op_smfmac_f32_32x32x16_bf16::*;
mod op_smfmac_f32_32x32x16_f16;
pub use op_smfmac_f32_32x32x16_f16::*;
mod op_smfmac_f32_32x32x32_bf16;
pub use op_smfmac_f32_32x32x32_bf16::*;
mod op_smfmac_f32_32x32x32_bf8_bf8;
pub use op_smfmac_f32_32x32x32_bf8_bf8::*;
mod op_smfmac_f32_32x32x32_bf8_fp8;
pub use op_smfmac_f32_32x32x32_bf8_fp8::*;
mod op_smfmac_f32_32x32x32_f16;
pub use op_smfmac_f32_32x32x32_f16::*;
mod op_smfmac_f32_32x32x32_fp8_bf8;
pub use op_smfmac_f32_32x32x32_fp8_bf8::*;
mod op_smfmac_f32_32x32x32_fp8_fp8;
pub use op_smfmac_f32_32x32x32_fp8_fp8::*;
mod op_smfmac_f32_32x32x64_bf8_bf8;
pub use op_smfmac_f32_32x32x64_bf8_bf8::*;
mod op_smfmac_f32_32x32x64_bf8_fp8;
pub use op_smfmac_f32_32x32x64_bf8_fp8::*;
mod op_smfmac_f32_32x32x64_fp8_bf8;
pub use op_smfmac_f32_32x32x64_fp8_bf8::*;
mod op_smfmac_f32_32x32x64_fp8_fp8;
pub use op_smfmac_f32_32x32x64_fp8_fp8::*;
mod op_smfmac_i32_16x16x128_i8;
pub use op_smfmac_i32_16x16x128_i8::*;
mod op_smfmac_i32_16x16x64_i8;
pub use op_smfmac_i32_16x16x64_i8::*;
mod op_smfmac_i32_32x32x32_i8;
pub use op_smfmac_i32_32x32x32_i8::*;
mod op_smfmac_i32_32x32x64_i8;
pub use op_smfmac_i32_32x32x64_i8::*;
mod op_sudot4;
pub use op_sudot4::*;
mod op_sudot8;
pub use op_sudot8::*;
mod op_swmmac_bf16_16x16x32_bf16;
pub use op_swmmac_bf16_16x16x32_bf16::*;
mod op_swmmac_bf16_16x16x64_bf16;
pub use op_swmmac_bf16_16x16x64_bf16::*;
mod op_swmmac_bf16f32_16x16x64_bf16;
pub use op_swmmac_bf16f32_16x16x64_bf16::*;
mod op_swmmac_f16_16x16x128_bf8_bf8;
pub use op_swmmac_f16_16x16x128_bf8_bf8::*;
mod op_swmmac_f16_16x16x128_bf8_fp8;
pub use op_swmmac_f16_16x16x128_bf8_fp8::*;
mod op_swmmac_f16_16x16x128_fp8_bf8;
pub use op_swmmac_f16_16x16x128_fp8_bf8::*;
mod op_swmmac_f16_16x16x128_fp8_fp8;
pub use op_swmmac_f16_16x16x128_fp8_fp8::*;
mod op_swmmac_f16_16x16x32_f16;
pub use op_swmmac_f16_16x16x32_f16::*;
mod op_swmmac_f16_16x16x64_f16;
pub use op_swmmac_f16_16x16x64_f16::*;
mod op_swmmac_f32_16x16x128_bf8_bf8;
pub use op_swmmac_f32_16x16x128_bf8_bf8::*;
mod op_swmmac_f32_16x16x128_bf8_fp8;
pub use op_swmmac_f32_16x16x128_bf8_fp8::*;
mod op_swmmac_f32_16x16x128_fp8_bf8;
pub use op_swmmac_f32_16x16x128_fp8_bf8::*;
mod op_swmmac_f32_16x16x128_fp8_fp8;
pub use op_swmmac_f32_16x16x128_fp8_fp8::*;
mod op_swmmac_f32_16x16x32_bf16;
pub use op_swmmac_f32_16x16x32_bf16::*;
mod op_swmmac_f32_16x16x32_bf8_bf8;
pub use op_swmmac_f32_16x16x32_bf8_bf8::*;
mod op_swmmac_f32_16x16x32_bf8_fp8;
pub use op_swmmac_f32_16x16x32_bf8_fp8::*;
mod op_swmmac_f32_16x16x32_f16;
pub use op_swmmac_f32_16x16x32_f16::*;
mod op_swmmac_f32_16x16x32_fp8_bf8;
pub use op_swmmac_f32_16x16x32_fp8_bf8::*;
mod op_swmmac_f32_16x16x32_fp8_fp8;
pub use op_swmmac_f32_16x16x32_fp8_fp8::*;
mod op_swmmac_f32_16x16x64_bf16;
pub use op_swmmac_f32_16x16x64_bf16::*;
mod op_swmmac_f32_16x16x64_f16;
pub use op_swmmac_f32_16x16x64_f16::*;
mod op_swmmac_i32_16x16x128_iu8;
pub use op_swmmac_i32_16x16x128_iu8::*;
mod op_swmmac_i32_16x16x32_iu4;
pub use op_swmmac_i32_16x16x32_iu4::*;
mod op_swmmac_i32_16x16x32_iu8;
pub use op_swmmac_i32_16x16x32_iu8::*;
mod op_swmmac_i32_16x16x64_iu4;
pub use op_swmmac_i32_16x16x64_iu4::*;
mod op_udot2;
pub use op_udot2::*;
mod op_udot4;
pub use op_udot4::*;
mod op_udot8;
pub use op_udot8::*;
mod op_wmma_bf16_16x16x16_bf16;
pub use op_wmma_bf16_16x16x16_bf16::*;
mod op_wmma_bf16_16x16x32_bf16;
pub use op_wmma_bf16_16x16x32_bf16::*;
mod op_wmma_bf16f32_16x16x32_bf16;
pub use op_wmma_bf16f32_16x16x32_bf16::*;
mod op_wmma_f16_16x16x128_bf8_bf8;
pub use op_wmma_f16_16x16x128_bf8_bf8::*;
mod op_wmma_f16_16x16x128_bf8_fp8;
pub use op_wmma_f16_16x16x128_bf8_fp8::*;
mod op_wmma_f16_16x16x128_fp8_bf8;
pub use op_wmma_f16_16x16x128_fp8_bf8::*;
mod op_wmma_f16_16x16x128_fp8_fp8;
pub use op_wmma_f16_16x16x128_fp8_fp8::*;
mod op_wmma_f16_16x16x16_f16;
pub use op_wmma_f16_16x16x16_f16::*;
mod op_wmma_f16_16x16x32_f16;
pub use op_wmma_f16_16x16x32_f16::*;
mod op_wmma_f16_16x16x64_bf8_bf8;
pub use op_wmma_f16_16x16x64_bf8_bf8::*;
mod op_wmma_f16_16x16x64_bf8_fp8;
pub use op_wmma_f16_16x16x64_bf8_fp8::*;
mod op_wmma_f16_16x16x64_fp8_bf8;
pub use op_wmma_f16_16x16x64_fp8_bf8::*;
mod op_wmma_f16_16x16x64_fp8_fp8;
pub use op_wmma_f16_16x16x64_fp8_fp8::*;
mod op_wmma_f32_16x16x128_bf8_bf8;
pub use op_wmma_f32_16x16x128_bf8_bf8::*;
mod op_wmma_f32_16x16x128_bf8_fp8;
pub use op_wmma_f32_16x16x128_bf8_fp8::*;
mod op_wmma_f32_16x16x128_fp8_bf8;
pub use op_wmma_f32_16x16x128_fp8_bf8::*;
mod op_wmma_f32_16x16x128_fp8_fp8;
pub use op_wmma_f32_16x16x128_fp8_fp8::*;
mod op_wmma_f32_16x16x16_bf16;
pub use op_wmma_f32_16x16x16_bf16::*;
mod op_wmma_f32_16x16x16_bf8_bf8;
pub use op_wmma_f32_16x16x16_bf8_bf8::*;
mod op_wmma_f32_16x16x16_bf8_fp8;
pub use op_wmma_f32_16x16x16_bf8_fp8::*;
mod op_wmma_f32_16x16x16_f16;
pub use op_wmma_f32_16x16x16_f16::*;
mod op_wmma_f32_16x16x16_fp8_bf8;
pub use op_wmma_f32_16x16x16_fp8_bf8::*;
mod op_wmma_f32_16x16x16_fp8_fp8;
pub use op_wmma_f32_16x16x16_fp8_fp8::*;
mod op_wmma_f32_16x16x32_bf16;
pub use op_wmma_f32_16x16x32_bf16::*;
mod op_wmma_f32_16x16x32_f16;
pub use op_wmma_f32_16x16x32_f16::*;
mod op_wmma_f32_16x16x4_f32;
pub use op_wmma_f32_16x16x4_f32::*;
mod op_wmma_f32_16x16x64_bf8_bf8;
pub use op_wmma_f32_16x16x64_bf8_bf8::*;
mod op_wmma_f32_16x16x64_bf8_fp8;
pub use op_wmma_f32_16x16x64_bf8_fp8::*;
mod op_wmma_f32_16x16x64_fp8_bf8;
pub use op_wmma_f32_16x16x64_fp8_bf8::*;
mod op_wmma_f32_16x16x64_fp8_fp8;
pub use op_wmma_f32_16x16x64_fp8_fp8::*;
mod op_wmma_i32_16x16x16_iu4;
pub use op_wmma_i32_16x16x16_iu4::*;
mod op_wmma_i32_16x16x16_iu8;
pub use op_wmma_i32_16x16x16_iu8::*;
mod op_wmma_i32_16x16x32_iu4;
pub use op_wmma_i32_16x16x32_iu4::*;
mod op_wmma_i32_16x16x64_iu8;
pub use op_wmma_i32_16x16x64_iu8::*;
mod op_wmma_scale16_f32_16x16x128_f8f6f4;
pub use op_wmma_scale16_f32_16x16x128_f8f6f4::*;
mod op_wmma_scale16_f32_32x16x128_f4;
pub use op_wmma_scale16_f32_32x16x128_f4::*;
mod op_wmma_scale_f32_16x16x128_f8f6f4;
pub use op_wmma_scale_f32_16x16x128_f8f6f4::*;
mod op_wmma_scale_f32_32x16x128_f4;
pub use op_wmma_scale_f32_32x16x128_f4::*;
mod permlane16_swap;
pub use permlane16_swap::*;
mod permlane16_var;
pub use permlane16_var::*;
mod permlane32_swap;
pub use permlane32_swap::*;
mod permlanex16;
pub use permlanex16::*;
mod permlanex16_var;
pub use permlanex16_var::*;
mod raw_buffer_atomic_cmpswap;
pub use raw_buffer_atomic_cmpswap::*;
mod raw_buffer_atomic_fadd;
pub use raw_buffer_atomic_fadd::*;
mod raw_buffer_atomic_fmax;
pub use raw_buffer_atomic_fmax::*;
mod raw_buffer_atomic_smax;
pub use raw_buffer_atomic_smax::*;
mod raw_buffer_atomic_umin;
pub use raw_buffer_atomic_umin::*;
mod raw_buffer_load;
pub use raw_buffer_load::*;
mod raw_buffer_store;
pub use raw_buffer_store::*;
mod raw_ptr_buffer_atomic_cmpswap;
pub use raw_ptr_buffer_atomic_cmpswap::*;
mod raw_ptr_buffer_atomic_fadd;
pub use raw_ptr_buffer_atomic_fadd::*;
mod raw_ptr_buffer_atomic_fmax;
pub use raw_ptr_buffer_atomic_fmax::*;
mod raw_ptr_buffer_atomic_smax;
pub use raw_ptr_buffer_atomic_smax::*;
mod raw_ptr_buffer_atomic_umin;
pub use raw_ptr_buffer_atomic_umin::*;
mod raw_ptr_buffer_load;
pub use raw_ptr_buffer_load::*;
mod raw_ptr_buffer_load_async_lds;
pub use raw_ptr_buffer_load_async_lds::*;
mod raw_ptr_buffer_load_lds;
pub use raw_ptr_buffer_load_lds::*;
mod raw_ptr_buffer_store;
pub use raw_ptr_buffer_store::*;
mod rcp;
pub use rcp::*;
mod readfirstlane;
pub use readfirstlane::*;
mod readlane;
pub use readlane::*;
mod rsq;
pub use rsq::*;
mod s_barrier;
pub use s_barrier::*;
mod s_barrier_init;
pub use s_barrier_init::*;
mod s_barrier_join;
pub use s_barrier_join::*;
mod s_barrier_leave;
pub use s_barrier_leave::*;
mod s_barrier_signal;
pub use s_barrier_signal::*;
mod s_barrier_signal_isfirst;
pub use s_barrier_signal_isfirst::*;
mod s_barrier_signal_var;
pub use s_barrier_signal_var::*;
mod s_barrier_wait;
pub use s_barrier_wait::*;
mod s_get_barrier_state;
pub use s_get_barrier_state::*;
mod s_get_named_barrier_state;
pub use s_get_named_barrier_state::*;
mod s_nop;
pub use s_nop::*;
mod s_setprio;
pub use s_setprio::*;
mod s_sleep;
pub use s_sleep::*;
mod s_wait_asynccnt;
pub use s_wait_asynccnt::*;
mod s_wait_dscnt;
pub use s_wait_dscnt::*;
mod s_wait_expcnt;
pub use s_wait_expcnt::*;
mod s_wait_loadcnt;
pub use s_wait_loadcnt::*;
mod s_wait_storecnt;
pub use s_wait_storecnt::*;
mod s_wait_tensorcnt;
pub use s_wait_tensorcnt::*;
mod s_waitcnt;
pub use s_waitcnt::*;
mod s_wakeup_barrier;
pub use s_wakeup_barrier::*;
mod sched_barrier;
pub use sched_barrier::*;
mod sched_group_barrier;
pub use sched_group_barrier::*;
mod sin;
pub use sin::*;
mod sqrt;
pub use sqrt::*;
mod tanh;
pub use tanh::*;
mod tensor_load_to_lds;
pub use tensor_load_to_lds::*;
mod tensor_store_from_lds;
pub use tensor_store_from_lds::*;
mod update_dpp;
pub use update_dpp::*;
mod wait_asyncmark;
pub use wait_asyncmark::*;
mod wave_barrier;
pub use wave_barrier::*;
mod wave_id;
pub use wave_id::*;
mod wavefrontsize;
pub use wavefrontsize::*;
mod workgroup_id_x;
pub use workgroup_id_x::*;
mod workgroup_id_y;
pub use workgroup_id_y::*;
mod workgroup_id_z;
pub use workgroup_id_z::*;
mod workitem_id_x;
pub use workitem_id_x::*;
mod workitem_id_y;
pub use workitem_id_y::*;
mod workitem_id_z;
pub use workitem_id_z::*;

/// The `rocdl` dialect.
#[mlircontext::dialect(
    "rocdl",
    ops = [
        ROCDLCos<'a>,
        ROCDLExp<'a>,
        ROCDLExp2<'a>,
        ROCDLLog<'a>,
        ROCDLRcp<'a>,
        ROCDLRsq<'a>,
        ROCDLSin<'a>,
        ROCDLSqrt<'a>,
        ROCDLTanh<'a>,
        AsyncmarkOp<'a>,
        BallotOp<'a>,
        BarrierInitOp<'a>,
        BarrierJoinOp<'a>,
        BarrierLeaveOp<'a>,
        BarrierOp<'a>,
        BarrierSignalIsfirstOp<'a>,
        BarrierSignalOp<'a>,
        BarrierSignalVarOp<'a>,
        BarrierWaitOp<'a>,
        BlockIdXOp<'a>,
        BlockIdYOp<'a>,
        BlockIdZOp<'a>,
        ClusterIdXOp<'a>,
        ClusterIdYOp<'a>,
        ClusterIdZOp<'a>,
        ClusterLoadAsyncToLDSB128Op<'a>,
        ClusterLoadAsyncToLDSB32Op<'a>,
        ClusterLoadAsyncToLDSB64Op<'a>,
        ClusterLoadAsyncToLDSB8Op<'a>,
        ClusterWorkgroupIdXOp<'a>,
        ClusterWorkgroupIdYOp<'a>,
        ClusterWorkgroupIdZOp<'a>,
        CvtF32Bf8Op<'a>,
        CvtF32Fp8Op<'a>,
        CvtPkBf8F32Op<'a>,
        CvtPkF32Bf8Op<'a>,
        CvtPkF32Fp8Op<'a>,
        CvtPkFp8F32Op<'a>,
        CvtPkRtz<'a>,
        CvtPkScalePk16Bf16Bf6Op<'a>,
        CvtPkScalePk16Bf16Fp6Op<'a>,
        CvtPkScalePk16F16Bf6Op<'a>,
        CvtPkScalePk16F16Fp6Op<'a>,
        CvtPkScalePk16F32Bf6Op<'a>,
        CvtPkScalePk16F32Fp6Op<'a>,
        CvtPkScalePk8Bf16Bf8Op<'a>,
        CvtPkScalePk8Bf16Fp4Op<'a>,
        CvtPkScalePk8Bf16Fp8Op<'a>,
        CvtPkScalePk8F16Bf8Op<'a>,
        CvtPkScalePk8F16Fp4Op<'a>,
        CvtPkScalePk8F16Fp8Op<'a>,
        CvtPkScalePk8F32Bf8Op<'a>,
        CvtPkScalePk8F32Fp4Op<'a>,
        CvtPkScalePk8F32Fp8Op<'a>,
        CvtScaleF322xPk16Bf6F32Op<'a>,
        CvtScaleF322xPk16Fp6F32Op<'a>,
        CvtScaleF32F16Bf8Op<'a>,
        CvtScaleF32F16Fp8Op<'a>,
        CvtScaleF32F32Bf8Op<'a>,
        CvtScaleF32F32Fp8Op<'a>,
        CvtScaleF32Pk16Bf6Bf16Op<'a>,
        CvtScaleF32Pk16Bf6F16Op<'a>,
        CvtScaleF32Pk16Bf6F32Op<'a>,
        CvtScaleF32Pk16Fp6Bf16Op<'a>,
        CvtScaleF32Pk16Fp6F16Op<'a>,
        CvtScaleF32Pk16Fp6F32Op<'a>,
        CvtScaleF32Pk32Bf16Bf6Op<'a>,
        CvtScaleF32Pk32Bf16Fp6Op<'a>,
        CvtScaleF32Pk32Bf6Bf16Op<'a>,
        CvtScaleF32Pk32Bf6F16Op<'a>,
        CvtScaleF32Pk32F16Bf6Op<'a>,
        CvtScaleF32Pk32F16Fp6Op<'a>,
        CvtScaleF32Pk32F32Bf6Op<'a>,
        CvtScaleF32Pk32F32Fp6Op<'a>,
        CvtScaleF32Pk32Fp6Bf16Op<'a>,
        CvtScaleF32Pk32Fp6F16Op<'a>,
        CvtScaleF32Pk8Bf8Bf16Op<'a>,
        CvtScaleF32Pk8Bf8F16Op<'a>,
        CvtScaleF32Pk8Bf8F32Op<'a>,
        CvtScaleF32Pk8Fp4Bf16Op<'a>,
        CvtScaleF32Pk8Fp4F16Op<'a>,
        CvtScaleF32Pk8Fp4F32Op<'a>,
        CvtScaleF32Pk8Fp8Bf16Op<'a>,
        CvtScaleF32Pk8Fp8F16Op<'a>,
        CvtScaleF32Pk8Fp8F32Op<'a>,
        CvtScaleF32PkBf16Bf8Op<'a>,
        CvtScaleF32PkBf16Fp4Op<'a>,
        CvtScaleF32PkBf16Fp8Op<'a>,
        CvtScaleF32PkBf8Bf16Op<'a>,
        CvtScaleF32PkBf8F16Op<'a>,
        CvtScaleF32PkBf8F32Op<'a>,
        CvtScaleF32PkF16Bf8Op<'a>,
        CvtScaleF32PkF16Fp4Op<'a>,
        CvtScaleF32PkF16Fp8Op<'a>,
        CvtScaleF32PkF32Bf8Op<'a>,
        CvtScaleF32PkF32Fp4Op<'a>,
        CvtScaleF32PkF32Fp8Op<'a>,
        CvtScaleF32PkFp4Bf16Op<'a>,
        CvtScaleF32PkFp4F16Op<'a>,
        CvtScaleF32PkFp4F32Op<'a>,
        CvtScaleF32PkFp8Bf16Op<'a>,
        CvtScaleF32PkFp8F16Op<'a>,
        CvtScaleF32PkFp8F32Op<'a>,
        CvtScaleF32SrBf8BF16Op<'a>,
        CvtScaleF32SrBf8F16Op<'a>,
        CvtScaleF32SrBf8F32Op<'a>,
        CvtScaleF32SrFp8BF16Op<'a>,
        CvtScaleF32SrFp8F16Op<'a>,
        CvtScaleF32SrFp8F32Op<'a>,
        CvtScaleF32SrPk16Bf6Bf16Op<'a>,
        CvtScaleF32SrPk16Bf6F16Op<'a>,
        CvtScaleF32SrPk16Bf6F32Op<'a>,
        CvtScaleF32SrPk16Fp6Bf16Op<'a>,
        CvtScaleF32SrPk16Fp6F16Op<'a>,
        CvtScaleF32SrPk16Fp6F32Op<'a>,
        CvtScaleF32SrPk32Bf6Bf16Op<'a>,
        CvtScaleF32SrPk32Bf6F16Op<'a>,
        CvtScaleF32SrPk32Bf6F32Op<'a>,
        CvtScaleF32SrPk32Fp6Bf16Op<'a>,
        CvtScaleF32SrPk32Fp6F16Op<'a>,
        CvtScaleF32SrPk32Fp6F32Op<'a>,
        CvtScaleF32SrPk8Bf8Bf16Op<'a>,
        CvtScaleF32SrPk8Bf8F16Op<'a>,
        CvtScaleF32SrPk8Bf8F32Op<'a>,
        CvtScaleF32SrPk8Fp4Bf16Op<'a>,
        CvtScaleF32SrPk8Fp4F16Op<'a>,
        CvtScaleF32SrPk8Fp4F32Op<'a>,
        CvtScaleF32SrPk8Fp8Bf16Op<'a>,
        CvtScaleF32SrPk8Fp8F16Op<'a>,
        CvtScaleF32SrPk8Fp8F32Op<'a>,
        CvtScaleF32SrPkFp4Bf16Op<'a>,
        CvtScaleF32SrPkFp4F16Op<'a>,
        CvtScaleF32SrPkFp4F32Op<'a>,
        CvtSrBf8F32Op<'a>,
        CvtSrFp8F32Op<'a>,
        DPPUpdateOp<'a>,
        DsAtomicAsyncBarrierArriveOp<'a>,
        DsAtomicBarrierArriveRtnOp<'a>,
        DsBpermuteOp<'a>,
        DsLoadTr16_B128<'a>,
        DsLoadTr4_B64<'a>,
        DsLoadTr6_B96<'a>,
        DsLoadTr8_B64<'a>,
        DsSwizzleOp<'a>,
        FMed3Op<'a>,
        FlatPrefetchOp<'a>,
        GetBarrierStateOp<'a>,
        GetNamedBarrierStateOp<'a>,
        GlobalLoadAsyncLDSOp<'a>,
        GlobalLoadAsyncToLDSB128Op<'a>,
        GlobalLoadAsyncToLDSB32Op<'a>,
        GlobalLoadAsyncToLDSB64Op<'a>,
        GlobalLoadAsyncToLDSB8Op<'a>,
        GlobalLoadLDSOp<'a>,
        GlobalLoadTr4_B64<'a>,
        GlobalLoadTr6_B96<'a>,
        GlobalLoadTr8_B128<'a>,
        GlobalLoadTr8_B64<'a>,
        GlobalPrefetchOp<'a>,
        GlobalStoreAsyncFromLDSB128Op<'a>,
        GlobalStoreAsyncFromLDSB32Op<'a>,
        GlobalStoreAsyncFromLDSB64Op<'a>,
        GlobalStoreAsyncFromLDSB8Op<'a>,
        IglpOpt<'a>,
        LoadAsyncToLDSOp<'a>,
        LoadToLDSOp<'a>,
        MakeBufferRsrcOp<'a>,
        MbcntHiOp<'a>,
        MbcntLoOp<'a>,
        Permlane16SwapOp<'a>,
        Permlane16VarOp<'a>,
        Permlane32SwapOp<'a>,
        PermlaneX16Op<'a>,
        PermlaneX16VarOp<'a>,
        RawBufferAtomicCmpSwap<'a>,
        RawBufferAtomicFAddOp<'a>,
        RawBufferAtomicFMaxOp<'a>,
        RawBufferAtomicSMaxOp<'a>,
        RawBufferAtomicUMinOp<'a>,
        RawBufferLoadOp<'a>,
        RawBufferStoreOp<'a>,
        RawPtrBufferAtomicCmpSwap<'a>,
        RawPtrBufferAtomicFaddOp<'a>,
        RawPtrBufferAtomicFmaxOp<'a>,
        RawPtrBufferAtomicSmaxOp<'a>,
        RawPtrBufferAtomicUminOp<'a>,
        RawPtrBufferLoadAsyncLdsOp<'a>,
        RawPtrBufferLoadLdsOp<'a>,
        RawPtrBufferLoadOp<'a>,
        RawPtrBufferStoreOp<'a>,
        ReadfirstlaneOp<'a>,
        ReadlaneOp<'a>,
        SBarrierOp<'a>,
        SNopOp<'a>,
        SSleepOp<'a>,
        SWaitcntOp<'a>,
        SchedBarrier<'a>,
        SchedGroupBarrier<'a>,
        SetPrioOp<'a>,
        TensorLoadToLDSOp<'a>,
        TensorStoreFromLDSOp<'a>,
        ThreadIdXOp<'a>,
        ThreadIdYOp<'a>,
        ThreadIdZOp<'a>,
        WaitAsynccntOp<'a>,
        WaitAsyncmarkOp<'a>,
        WaitDscntOp<'a>,
        WaitExpcntOp<'a>,
        WaitLoadcntOp<'a>,
        WaitStorecntOp<'a>,
        WaitTensorcntOp<'a>,
        WakeupBarrierOp<'a>,
        WaveBarrierOp<'a>,
        WaveId<'a>,
        WavefrontSizeOp<'a>,
        dot4_f32_bf8_bf8<'a>,
        dot4_f32_bf8_fp8<'a>,
        dot4_f32_fp8_bf8<'a>,
        dot4_f32_fp8_fp8<'a>,
        ds_read_tr16_b64<'a>,
        ds_read_tr4_b64<'a>,
        ds_read_tr6_b96<'a>,
        ds_read_tr8_b64<'a>,
        fdot2<'a>,
        fdot2_bf16_bf16<'a>,
        fdot2_f16_f16<'a>,
        fdot2_f32_bf16<'a>,
        mfma_f32_16x16x16bf16_1k<'a>,
        mfma_f32_16x16x16f16<'a>,
        mfma_f32_16x16x1f32<'a>,
        mfma_f32_16x16x2bf16<'a>,
        mfma_f32_16x16x32_bf16<'a>,
        mfma_f32_16x16x32_bf8_bf8<'a>,
        mfma_f32_16x16x32_bf8_fp8<'a>,
        mfma_f32_16x16x32_f16<'a>,
        mfma_f32_16x16x32_fp8_bf8<'a>,
        mfma_f32_16x16x32_fp8_fp8<'a>,
        mfma_f32_16x16x4bf16_1k<'a>,
        mfma_f32_16x16x4f16<'a>,
        mfma_f32_16x16x4f32<'a>,
        mfma_f32_16x16x8_xf32<'a>,
        mfma_f32_16x16x8bf16<'a>,
        mfma_f32_32x32x16_bf16<'a>,
        mfma_f32_32x32x16_bf8_bf8<'a>,
        mfma_f32_32x32x16_bf8_fp8<'a>,
        mfma_f32_32x32x16_f16<'a>,
        mfma_f32_32x32x16_fp8_bf8<'a>,
        mfma_f32_32x32x16_fp8_fp8<'a>,
        mfma_f32_32x32x1f32<'a>,
        mfma_f32_32x32x2bf16<'a>,
        mfma_f32_32x32x2f32<'a>,
        mfma_f32_32x32x4_xf32<'a>,
        mfma_f32_32x32x4bf16<'a>,
        mfma_f32_32x32x4bf16_1k<'a>,
        mfma_f32_32x32x4f16<'a>,
        mfma_f32_32x32x8bf16_1k<'a>,
        mfma_f32_32x32x8f16<'a>,
        mfma_f32_4x4x1f32<'a>,
        mfma_f32_4x4x2bf16<'a>,
        mfma_f32_4x4x4bf16_1k<'a>,
        mfma_f32_4x4x4f16<'a>,
        mfma_f64_16x16x4f64<'a>,
        mfma_f64_4x4x4f64<'a>,
        mfma_i32_16x16x16i8<'a>,
        mfma_i32_16x16x32_i8<'a>,
        mfma_i32_16x16x4i8<'a>,
        mfma_i32_16x16x64_i8<'a>,
        mfma_i32_32x32x16_i8<'a>,
        mfma_i32_32x32x32_i8<'a>,
        mfma_i32_32x32x4i8<'a>,
        mfma_i32_32x32x8i8<'a>,
        mfma_i32_4x4x4i8<'a>,
        mfma_scale_f32_16x16x128_f8f6f4<'a>,
        mfma_scale_f32_32x32x64_f8f6f4<'a>,
        sdot2<'a>,
        sdot4<'a>,
        sdot8<'a>,
        smfmac_f32_16x16x128_bf8_bf8<'a>,
        smfmac_f32_16x16x128_bf8_fp8<'a>,
        smfmac_f32_16x16x128_fp8_bf8<'a>,
        smfmac_f32_16x16x128_fp8_fp8<'a>,
        smfmac_f32_16x16x32_bf16<'a>,
        smfmac_f32_16x16x32_f16<'a>,
        smfmac_f32_16x16x64_bf16<'a>,
        smfmac_f32_16x16x64_bf8_bf8<'a>,
        smfmac_f32_16x16x64_bf8_fp8<'a>,
        smfmac_f32_16x16x64_f16<'a>,
        smfmac_f32_16x16x64_fp8_bf8<'a>,
        smfmac_f32_16x16x64_fp8_fp8<'a>,
        smfmac_f32_32x32x16_bf16<'a>,
        smfmac_f32_32x32x16_f16<'a>,
        smfmac_f32_32x32x32_bf16<'a>,
        smfmac_f32_32x32x32_bf8_bf8<'a>,
        smfmac_f32_32x32x32_bf8_fp8<'a>,
        smfmac_f32_32x32x32_f16<'a>,
        smfmac_f32_32x32x32_fp8_bf8<'a>,
        smfmac_f32_32x32x32_fp8_fp8<'a>,
        smfmac_f32_32x32x64_bf8_bf8<'a>,
        smfmac_f32_32x32x64_bf8_fp8<'a>,
        smfmac_f32_32x32x64_fp8_bf8<'a>,
        smfmac_f32_32x32x64_fp8_fp8<'a>,
        smfmac_i32_16x16x128_i8<'a>,
        smfmac_i32_16x16x64_i8<'a>,
        smfmac_i32_32x32x32_i8<'a>,
        smfmac_i32_32x32x64_i8<'a>,
        sudot4<'a>,
        sudot8<'a>,
        swmmac_bf16_16x16x32_bf16<'a>,
        swmmac_bf16_16x16x64_bf16<'a>,
        swmmac_bf16f32_16x16x64_bf16<'a>,
        swmmac_f16_16x16x128_bf8_bf8<'a>,
        swmmac_f16_16x16x128_bf8_fp8<'a>,
        swmmac_f16_16x16x128_fp8_bf8<'a>,
        swmmac_f16_16x16x128_fp8_fp8<'a>,
        swmmac_f16_16x16x32_f16<'a>,
        swmmac_f16_16x16x64_f16<'a>,
        swmmac_f32_16x16x128_bf8_bf8<'a>,
        swmmac_f32_16x16x128_bf8_fp8<'a>,
        swmmac_f32_16x16x128_fp8_bf8<'a>,
        swmmac_f32_16x16x128_fp8_fp8<'a>,
        swmmac_f32_16x16x32_bf16<'a>,
        swmmac_f32_16x16x32_bf8_bf8<'a>,
        swmmac_f32_16x16x32_bf8_fp8<'a>,
        swmmac_f32_16x16x32_f16<'a>,
        swmmac_f32_16x16x32_fp8_bf8<'a>,
        swmmac_f32_16x16x32_fp8_fp8<'a>,
        swmmac_f32_16x16x64_bf16<'a>,
        swmmac_f32_16x16x64_f16<'a>,
        swmmac_i32_16x16x128_iu8<'a>,
        swmmac_i32_16x16x32_iu4<'a>,
        swmmac_i32_16x16x32_iu8<'a>,
        swmmac_i32_16x16x64_iu4<'a>,
        udot2<'a>,
        udot4<'a>,
        udot8<'a>,
        wmma_bf16_16x16x16_bf16<'a>,
        wmma_bf16_16x16x32_bf16<'a>,
        wmma_bf16f32_16x16x32_bf16<'a>,
        wmma_f16_16x16x128_bf8_bf8<'a>,
        wmma_f16_16x16x128_bf8_fp8<'a>,
        wmma_f16_16x16x128_fp8_bf8<'a>,
        wmma_f16_16x16x128_fp8_fp8<'a>,
        wmma_f16_16x16x16_f16<'a>,
        wmma_f16_16x16x32_f16<'a>,
        wmma_f16_16x16x64_bf8_bf8<'a>,
        wmma_f16_16x16x64_bf8_fp8<'a>,
        wmma_f16_16x16x64_fp8_bf8<'a>,
        wmma_f16_16x16x64_fp8_fp8<'a>,
        wmma_f32_16x16x128_bf8_bf8<'a>,
        wmma_f32_16x16x128_bf8_fp8<'a>,
        wmma_f32_16x16x128_fp8_bf8<'a>,
        wmma_f32_16x16x128_fp8_fp8<'a>,
        wmma_f32_16x16x16_bf16<'a>,
        wmma_f32_16x16x16_bf8_bf8<'a>,
        wmma_f32_16x16x16_bf8_fp8<'a>,
        wmma_f32_16x16x16_f16<'a>,
        wmma_f32_16x16x16_fp8_bf8<'a>,
        wmma_f32_16x16x16_fp8_fp8<'a>,
        wmma_f32_16x16x32_bf16<'a>,
        wmma_f32_16x16x32_f16<'a>,
        wmma_f32_16x16x4_f32<'a>,
        wmma_f32_16x16x64_bf8_bf8<'a>,
        wmma_f32_16x16x64_bf8_fp8<'a>,
        wmma_f32_16x16x64_fp8_bf8<'a>,
        wmma_f32_16x16x64_fp8_fp8<'a>,
        wmma_i32_16x16x16_iu4<'a>,
        wmma_i32_16x16x16_iu8<'a>,
        wmma_i32_16x16x32_iu4<'a>,
        wmma_i32_16x16x64_iu8<'a>,
        wmma_scale16_f32_16x16x128_f8f6f4<'a>,
        wmma_scale16_f32_32x16x128_f4<'a>,
        wmma_scale_f32_16x16x128_f8f6f4<'a>,
        wmma_scale_f32_32x16x128_f4<'a>,
    ]
)]
#[derive(mlir::Ops)]
#[ops(verifier)]
pub enum RocdlDialect<'a> {}

// the dialect's verification rules (registered with the dialect by MlirOpt::upstream)
mod _verify;

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept rocdl_combined_0 {
            input: r#"llvm.func @rocdl.cvt.scale.pk8(%i32: i32, %v2xi32: vector<2xi32>, %scale: i32) {

  %0 =      rocdl.cvt.scale.pk8.f16.fp4 %i32, %scale[0] : vector<8xf16>
  %1 =      rocdl.cvt.scale.pk8.bf16.fp4 %i32, %scale[0] : vector<8xbf16>
  %2 =      rocdl.cvt.scale.pk8.f32.fp4 %i32, %scale[0] : vector<8xf32>

  %3 =      rocdl.cvt.scale.pk8.f16.fp8 %v2xi32, %scale[0] : vector<8xf16>
  %4 =      rocdl.cvt.scale.pk8.bf16.fp8 %v2xi32, %scale[0] : vector<8xbf16>
  %5 =      rocdl.cvt.scale.pk8.f32.fp8 %v2xi32, %scale[0] : vector<8xf32>

  %6 =      rocdl.cvt.scale.pk8.f16.bf8 %v2xi32, %scale[0] : vector<8xf16>
  %7 =      rocdl.cvt.scale.pk8.bf16.bf8 %v2xi32, %scale[0] : vector<8xbf16>
  %8 =      rocdl.cvt.scale.pk8.f32.bf8 %v2xi32, %scale[0] : vector<8xf32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl.cvt.scale.pk8(%arg0: i32, %arg1: vector<2xi32>, %arg2: i32) {
    %0 = rocdl.cvt.scale.pk8.f16.fp4 %arg0, %arg2[0] : vector<8xf16>
    %1 = rocdl.cvt.scale.pk8.bf16.fp4 %arg0, %arg2[0] : vector<8xbf16>
    %2 = rocdl.cvt.scale.pk8.f32.fp4 %arg0, %arg2[0] : vector<8xf32>
    %3 = rocdl.cvt.scale.pk8.f16.fp8 %arg1, %arg2[0] : vector<8xf16>
    %4 = rocdl.cvt.scale.pk8.bf16.fp8 %arg1, %arg2[0] : vector<8xbf16>
    %5 = rocdl.cvt.scale.pk8.f32.fp8 %arg1, %arg2[0] : vector<8xf32>
    %6 = rocdl.cvt.scale.pk8.f16.bf8 %arg1, %arg2[0] : vector<8xf16>
    %7 = rocdl.cvt.scale.pk8.bf16.bf8 %arg1, %arg2[0] : vector<8xbf16>
    %8 = rocdl.cvt.scale.pk8.f32.bf8 %arg1, %arg2[0] : vector<8xf32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<2xi32>, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.cvt.scale.pk8", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: vector<2xi32>, %arg2: i32):
    %0 = "rocdl.cvt.scale.pk8.f16.fp4"(%arg0, %arg2) <{scaleSel = 0 : i32}> : (i32, i32) -> vector<8xf16>
    %1 = "rocdl.cvt.scale.pk8.bf16.fp4"(%arg0, %arg2) <{scaleSel = 0 : i32}> : (i32, i32) -> vector<8xbf16>
    %2 = "rocdl.cvt.scale.pk8.f32.fp4"(%arg0, %arg2) <{scaleSel = 0 : i32}> : (i32, i32) -> vector<8xf32>
    %3 = "rocdl.cvt.scale.pk8.f16.fp8"(%arg1, %arg2) <{scaleSel = 0 : i32}> : (vector<2xi32>, i32) -> vector<8xf16>
    %4 = "rocdl.cvt.scale.pk8.bf16.fp8"(%arg1, %arg2) <{scaleSel = 0 : i32}> : (vector<2xi32>, i32) -> vector<8xbf16>
    %5 = "rocdl.cvt.scale.pk8.f32.fp8"(%arg1, %arg2) <{scaleSel = 0 : i32}> : (vector<2xi32>, i32) -> vector<8xf32>
    %6 = "rocdl.cvt.scale.pk8.f16.bf8"(%arg1, %arg2) <{scaleSel = 0 : i32}> : (vector<2xi32>, i32) -> vector<8xf16>
    %7 = "rocdl.cvt.scale.pk8.bf16.bf8"(%arg1, %arg2) <{scaleSel = 0 : i32}> : (vector<2xi32>, i32) -> vector<8xbf16>
    %8 = "rocdl.cvt.scale.pk8.f32.bf8"(%arg1, %arg2) <{scaleSel = 0 : i32}> : (vector<2xi32>, i32) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_combined_1 {
            input: r#"llvm.func @rocdl.cvt.scalef32.pk8(%v8xf32: vector<8xf32>,
                                  %v8xf16: vector<8xf16>,
                                  %v8xbf16: vector<8xbf16>,
                                  %scale: f32) {

  %0 =      rocdl.cvt.scalef32.pk8.fp8.f32 %v8xf32, %scale : vector<2xi32>
  %1 =      rocdl.cvt.scalef32.pk8.bf8.f32 %v8xf32, %scale : vector<2xi32>
  %2 =      rocdl.cvt.scalef32.pk8.fp4.f32 %v8xf32, %scale : i32

  %3 =      rocdl.cvt.scalef32.pk8.fp8.f16 %v8xf16, %scale : vector<2xi32>
  %4 =      rocdl.cvt.scalef32.pk8.bf8.f16 %v8xf16, %scale : vector<2xi32>
  %5 =      rocdl.cvt.scalef32.pk8.fp4.f16 %v8xf16, %scale : i32

  %6 =      rocdl.cvt.scalef32.pk8.fp8.bf16 %v8xbf16, %scale : vector<2xi32>
  %7 =      rocdl.cvt.scalef32.pk8.bf8.bf16 %v8xbf16, %scale : vector<2xi32>
  %8 =      rocdl.cvt.scalef32.pk8.fp4.bf16 %v8xbf16, %scale : i32

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl.cvt.scalef32.pk8(%arg0: vector<8xf32>, %arg1: vector<8xf16>, %arg2: vector<8xbf16>, %arg3: f32) {
    %0 = rocdl.cvt.scalef32.pk8.fp8.f32 %arg0, %arg3 : vector<2xi32>
    %1 = rocdl.cvt.scalef32.pk8.bf8.f32 %arg0, %arg3 : vector<2xi32>
    %2 = rocdl.cvt.scalef32.pk8.fp4.f32 %arg0, %arg3 : i32
    %3 = rocdl.cvt.scalef32.pk8.fp8.f16 %arg1, %arg3 : vector<2xi32>
    %4 = rocdl.cvt.scalef32.pk8.bf8.f16 %arg1, %arg3 : vector<2xi32>
    %5 = rocdl.cvt.scalef32.pk8.fp4.f16 %arg1, %arg3 : i32
    %6 = rocdl.cvt.scalef32.pk8.fp8.bf16 %arg2, %arg3 : vector<2xi32>
    %7 = rocdl.cvt.scalef32.pk8.bf8.bf16 %arg2, %arg3 : vector<2xi32>
    %8 = rocdl.cvt.scalef32.pk8.fp4.bf16 %arg2, %arg3 : i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<8xf32>, vector<8xf16>, vector<8xbf16>, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.cvt.scalef32.pk8", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<8xf32>, %arg1: vector<8xf16>, %arg2: vector<8xbf16>, %arg3: f32):
    %0 = "rocdl.cvt.scalef32.pk8.fp8.f32"(%arg0, %arg3) : (vector<8xf32>, f32) -> vector<2xi32>
    %1 = "rocdl.cvt.scalef32.pk8.bf8.f32"(%arg0, %arg3) : (vector<8xf32>, f32) -> vector<2xi32>
    %2 = "rocdl.cvt.scalef32.pk8.fp4.f32"(%arg0, %arg3) : (vector<8xf32>, f32) -> i32
    %3 = "rocdl.cvt.scalef32.pk8.fp8.f16"(%arg1, %arg3) : (vector<8xf16>, f32) -> vector<2xi32>
    %4 = "rocdl.cvt.scalef32.pk8.bf8.f16"(%arg1, %arg3) : (vector<8xf16>, f32) -> vector<2xi32>
    %5 = "rocdl.cvt.scalef32.pk8.fp4.f16"(%arg1, %arg3) : (vector<8xf16>, f32) -> i32
    %6 = "rocdl.cvt.scalef32.pk8.fp8.bf16"(%arg2, %arg3) : (vector<8xbf16>, f32) -> vector<2xi32>
    %7 = "rocdl.cvt.scalef32.pk8.bf8.bf16"(%arg2, %arg3) : (vector<8xbf16>, f32) -> vector<2xi32>
    %8 = "rocdl.cvt.scalef32.pk8.fp4.bf16"(%arg2, %arg3) : (vector<8xbf16>, f32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_combined_2 {
            input: r#"llvm.func @rocdl.cvt.scalef32.sr.pk8(%v8xf32: vector<8xf32>,
                                     %v8xf16: vector<8xf16>,
                                     %v8xbf16: vector<8xbf16>,
                                     %seed: i32,
                                     %scale: f32) {

  %0 =      rocdl.cvt.scalef32.sr.pk8.fp8.f32 %v8xf32, %seed, %scale : vector<2xi32>
  %1 =      rocdl.cvt.scalef32.sr.pk8.bf8.f32 %v8xf32, %seed, %scale : vector<2xi32>
  %2 =      rocdl.cvt.scalef32.sr.pk8.fp4.f32 %v8xf32, %seed, %scale : i32

  %3 =      rocdl.cvt.scalef32.sr.pk8.fp8.f16 %v8xf16, %seed, %scale : vector<2xi32>
  %4 =      rocdl.cvt.scalef32.sr.pk8.bf8.f16 %v8xf16, %seed, %scale : vector<2xi32>
  %5 =      rocdl.cvt.scalef32.sr.pk8.fp4.f16 %v8xf16, %seed, %scale : i32

  %6 =      rocdl.cvt.scalef32.sr.pk8.fp8.bf16 %v8xbf16, %seed, %scale : vector<2xi32>
  %7 =      rocdl.cvt.scalef32.sr.pk8.bf8.bf16 %v8xbf16, %seed, %scale : vector<2xi32>
  %8 =      rocdl.cvt.scalef32.sr.pk8.fp4.bf16 %v8xbf16, %seed, %scale : i32

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl.cvt.scalef32.sr.pk8(%arg0: vector<8xf32>, %arg1: vector<8xf16>, %arg2: vector<8xbf16>, %arg3: i32, %arg4: f32) {
    %0 = rocdl.cvt.scalef32.sr.pk8.fp8.f32 %arg0, %arg3, %arg4 : vector<2xi32>
    %1 = rocdl.cvt.scalef32.sr.pk8.bf8.f32 %arg0, %arg3, %arg4 : vector<2xi32>
    %2 = rocdl.cvt.scalef32.sr.pk8.fp4.f32 %arg0, %arg3, %arg4 : i32
    %3 = rocdl.cvt.scalef32.sr.pk8.fp8.f16 %arg1, %arg3, %arg4 : vector<2xi32>
    %4 = rocdl.cvt.scalef32.sr.pk8.bf8.f16 %arg1, %arg3, %arg4 : vector<2xi32>
    %5 = rocdl.cvt.scalef32.sr.pk8.fp4.f16 %arg1, %arg3, %arg4 : i32
    %6 = rocdl.cvt.scalef32.sr.pk8.fp8.bf16 %arg2, %arg3, %arg4 : vector<2xi32>
    %7 = rocdl.cvt.scalef32.sr.pk8.bf8.bf16 %arg2, %arg3, %arg4 : vector<2xi32>
    %8 = rocdl.cvt.scalef32.sr.pk8.fp4.bf16 %arg2, %arg3, %arg4 : i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<8xf32>, vector<8xf16>, vector<8xbf16>, i32, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.cvt.scalef32.sr.pk8", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<8xf32>, %arg1: vector<8xf16>, %arg2: vector<8xbf16>, %arg3: i32, %arg4: f32):
    %0 = "rocdl.cvt.scalef32.sr.pk8.fp8.f32"(%arg0, %arg3, %arg4) : (vector<8xf32>, i32, f32) -> vector<2xi32>
    %1 = "rocdl.cvt.scalef32.sr.pk8.bf8.f32"(%arg0, %arg3, %arg4) : (vector<8xf32>, i32, f32) -> vector<2xi32>
    %2 = "rocdl.cvt.scalef32.sr.pk8.fp4.f32"(%arg0, %arg3, %arg4) : (vector<8xf32>, i32, f32) -> i32
    %3 = "rocdl.cvt.scalef32.sr.pk8.fp8.f16"(%arg1, %arg3, %arg4) : (vector<8xf16>, i32, f32) -> vector<2xi32>
    %4 = "rocdl.cvt.scalef32.sr.pk8.bf8.f16"(%arg1, %arg3, %arg4) : (vector<8xf16>, i32, f32) -> vector<2xi32>
    %5 = "rocdl.cvt.scalef32.sr.pk8.fp4.f16"(%arg1, %arg3, %arg4) : (vector<8xf16>, i32, f32) -> i32
    %6 = "rocdl.cvt.scalef32.sr.pk8.fp8.bf16"(%arg2, %arg3, %arg4) : (vector<8xbf16>, i32, f32) -> vector<2xi32>
    %7 = "rocdl.cvt.scalef32.sr.pk8.bf8.bf16"(%arg2, %arg3, %arg4) : (vector<8xbf16>, i32, f32) -> vector<2xi32>
    %8 = "rocdl.cvt.scalef32.sr.pk8.fp4.bf16"(%arg2, %arg3, %arg4) : (vector<8xbf16>, i32, f32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_0 {
            input: r#"llvm.func @rocdl.raw.buffer.f32(%rsrc : vector<4xi32>,
                       %offset : i32, %soffset : i32,
                       %aux : i32, %vdata1 : f32,
                       %vdata2 : vector<2xf32>, %vdata4 : vector<4xf32>) {



  %r1 = rocdl.raw.buffer.load %rsrc, %offset, %soffset, 0 : f32
  %r2 = rocdl.raw.buffer.load %rsrc, %offset, %soffset, 0 : vector<2xf32>
  %r4 = rocdl.raw.buffer.load %rsrc, %offset, %soffset, 0 : vector<4xf32>

  rocdl.raw.buffer.store %vdata1, %rsrc, %offset, %soffset, 0 : f32
  rocdl.raw.buffer.store %vdata2, %rsrc, %offset, %soffset, 0 : vector<2xf32>
  rocdl.raw.buffer.store %vdata4, %rsrc, %offset, %offset, 0 : vector<4xf32>

  %atomic_fadd = rocdl.raw.buffer.atomic.fadd %vdata1, %rsrc, %offset, %soffset, 0 : f32
  %atomic_fmax = rocdl.raw.buffer.atomic.fmax %vdata1, %rsrc, %offset, %soffset, 0 : f32

  llvm.return
}


llvm.func @rocdl.raw.buffer.i32(%rsrc : vector<4xi32>,
                       %offset : i32, %soffset : i32,
                       %aux : i32, %vdata1 : i32,
                       %vdata2 : vector<2xi32>, %vdata4 : vector<4xi32>) {

  %smax = rocdl.raw.buffer.atomic.smax %vdata1, %rsrc, %offset, %soffset, 0 : i32
  %umin = rocdl.raw.buffer.atomic.umin %vdata1, %rsrc, %offset, %soffset, 0 : i32
  %val = rocdl.raw.buffer.atomic.cmpswap(%vdata1, %vdata1, %rsrc, %offset, %soffset, 0) : i32, vector<4xi32>
  llvm.return
}

llvm.func @rocdl_8bit_floats(%source: i32, %source_half: f16, %source_bfloat: bf16, %stoch: i32) -> i32 {
  %c4 = llvm.mlir.constant(1.0 : f32) : f32
  %v1 = rocdl.cvt.f32.bf8 %source[0] : f32
  %v2 = rocdl.cvt.f32.fp8 %source[0] : f32
  %v1_scaled = rocdl.cvt.scalef32.f32.bf8 %source[0], %c4 : f32
  %v2_scaled = rocdl.cvt.scalef32.f32.fp8 %source[0], %c4 : f32
  %v3_scaled = rocdl.cvt.scalef32.pk.f16.bf8 %source[false], %c4 : vector<2xf16>
  %v4_scaled = rocdl.cvt.scalef32.pk.f16.fp8 %source[false], %c4 : vector<2xf16>
  %v3_scaled_bf16 = rocdl.cvt.scalef32.pk.bf16.bf8 %source[false], %c4 : vector<2xbf16>
  %v4_scaled_bf16 = rocdl.cvt.scalef32.pk.bf16.fp8 %source[false], %c4 : vector<2xbf16>
  %v5 = rocdl.cvt.scalef32.f16.fp8 %source[0], %c4 -> %v3_scaled[false] : vector<2xf16>
  %v6  = rocdl.cvt.scalef32.f16.bf8 %source[0], %c4 -> %v3_scaled[false] : vector<2xf16>
  %source2 = rocdl.cvt.pk.bf8.f32 %v1, %v2 -> %source[false] : i32
  %source3 = rocdl.cvt.pk.fp8.f32 %v1, %v2 -> %source2[false] : i32
  %source2_ext = rocdl.cvt.pk.f32.bf8 %source[false] : vector<2xf32>
  %source3_ext = rocdl.cvt.pk.f32.fp8 %source[false] : vector<2xf32>
  %source4 = rocdl.cvt.sr.bf8.f32 %v1, %stoch -> %source3[2] : i32
  %source5 = rocdl.cvt.sr.fp8.f32 %v2, %stoch -> %source4[3] : i32
  %source5_scaled = rocdl.cvt.scalef32.sr.fp8.f32 %v2, %stoch, %c4 -> %source4[3] : i32
  %source5_scaled_half = rocdl.cvt.scalef32.sr.fp8.f16 %source_half, %stoch, %c4 -> %source4[3] : i32
  %source5_scaled_bfloat = rocdl.cvt.scalef32.sr.fp8.bf16 %source_bfloat, %stoch, %c4 -> %source4[3] : i32
  %source6 = rocdl.cvt.sr.bf8.f32 %v1, %stoch -> %source3[3] : i32
  %source6_scaled  = rocdl.cvt.scalef32.sr.bf8.f32 %v2, %stoch, %c4 -> %source3[3] : i32
  %source6_scaled_half = rocdl.cvt.scalef32.sr.bf8.f16 %source_half, %stoch, %c4 -> %source3[3] : i32
  %source6_scaled_bfloat =  rocdl.cvt.scalef32.sr.bf8.bf16 %source_bfloat, %stoch, %c4 -> %source3[3] : i32
  %source7_scaled = rocdl.cvt.scalef32.pk.f32.fp8 %source[false], %c4 : vector<2xf32>
  %source8_scaled = rocdl.cvt.scalef32.pk.f32.bf8 %source[false], %c4 : vector<2xf32>
  llvm.return %source5 : i32
}

llvm.func @rocdl_8bit_packed_v2i16(%sourceA: f32, %sourceB: f32, %old: vector<2xi16>) -> vector<2xi16> {
  %c0 = llvm.mlir.constant(1.0 : f32) : f32
  %source_scaled = rocdl.cvt.scalef32.pk.fp8.f32 %sourceA, %sourceB, %c0 -> %old[false] : vector<2xi16>
  %source2_scaled = rocdl.cvt.scalef32.pk.bf8.f32 %sourceA, %sourceB, %c0 -> %old[false] : vector<2xi16>
  llvm.return %source_scaled : vector<2xi16>
}

llvm.func @rocdl_v2f16_v2i16(%source: vector<2xf16>, %source2: vector<2xbf16>, %old: vector<2xi16>) -> vector<2xi16> {
  %c0 = llvm.mlir.constant(1.0 : f32) : f32
  %source_scaled = rocdl.cvt.scalef32.pk.fp8.f16 %source, %c0 -> %old[false] : vector<2xi16>
  %source2_scaled = rocdl.cvt.scalef32.pk.fp8.bf16 %source2, %c0 -> %old[false] : vector<2xi16>
  %source3_scaled = rocdl.cvt.scalef32.pk.bf8.f16 %source, %c0 -> %old[false] : vector<2xi16>
  %source4_scaled = rocdl.cvt.scalef32.pk.bf8.bf16 %source2, %c0 -> %old[false] : vector<2xi16>
  llvm.return %source_scaled : vector<2xi16>
}

llvm.func @rocdl_6_bit_floats(
    %v32f6: vector<6xi32>, %v16f32: vector<16xf32>, %v32f32: vector<32xf32>,
    %v32f16: vector<32xf16>, %v32bf16: vector<32xbf16>, %seed: i32,
    %scale: f32) {
  %f32_to_bf6 = rocdl.cvt.scalef32.2xpk16.bf6.f32 %v16f32, %v16f32, %scale : vector<6xi32>
  %f32_to_fp6 = rocdl.cvt.scalef32.2xpk16.fp6.f32 %v16f32, %v16f32, %scale : vector<6xi32>
  %f16_to_bf6 = rocdl.cvt.scalef32.pk32.bf6.f16 %v32f16, %scale : vector<6xi32>
  %f16_to_fp6 = rocdl.cvt.scalef32.pk32.fp6.f16 %v32f16, %scale : vector<6xi32>
  %bf16_to_bf6 = rocdl.cvt.scalef32.pk32.bf6.bf16 %v32bf16, %scale : vector<6xi32>
  %bf16_to_fp6 = rocdl.cvt.scalef32.pk32.fp6.bf16 %v32bf16, %scale : vector<6xi32>

  %bf6_to_f32 = rocdl.cvt.scalef32.pk32.f32.bf6 %v32f6, %scale : vector<32xf32>
  %fp6_to_f32 = rocdl.cvt.scalef32.pk32.f32.fp6 %v32f6, %scale : vector<32xf32>
  %bf6_to_f16 = rocdl.cvt.scalef32.pk32.f16.bf6 %v32f6, %scale : vector<32xf16>
  %fp6_to_f16 = rocdl.cvt.scalef32.pk32.f16.fp6 %v32f6, %scale : vector<32xf16>
  %bf6_to_bf16 = rocdl.cvt.scalef32.pk32.bf16.bf6 %v32f6, %scale : vector<32xbf16>
  %fp6_to_bf16 = rocdl.cvt.scalef32.pk32.bf16.fp6 %v32f6, %scale : vector<32xbf16>

  %f32_to_bf6_sr = rocdl.cvt.scalef32.sr.pk32.bf6.f32 %v32f32, %seed, %scale : vector<6xi32>
  %f32_to_fp6_sr = rocdl.cvt.scalef32.sr.pk32.fp6.f32 %v32f32, %seed, %scale : vector<6xi32>
  %f16_to_bf6_sr = rocdl.cvt.scalef32.sr.pk32.bf6.f16 %v32f16, %seed, %scale : vector<6xi32>
  %f16_to_fp6_sr = rocdl.cvt.scalef32.sr.pk32.fp6.f16 %v32f16, %seed, %scale : vector<6xi32>
  %bf16_to_bf6_sr = rocdl.cvt.scalef32.sr.pk32.bf6.bf16 %v32bf16, %seed, %scale : vector<6xi32>
  %bf16_to_fp6_sr = rocdl.cvt.scalef32.sr.pk32.fp6.bf16 %v32bf16, %seed, %scale : vector<6xi32>

  llvm.return
}

llvm.func @rocdl_4_bit_floats(
    %v8f4: i32, %f32: f32, %v2f32: vector<2xf32>, %v2f16: vector<2xf16>,
    %v2bf16: vector<2xbf16>, %seed: i32, %scale: f32) {

  %f32_to_fp4 = rocdl.cvt.scalef32.pk.fp4.f32 %f32, %f32, %scale -> %v8f4[0] : i32
  %f16_to_fp4 = rocdl.cvt.scalef32.pk.fp4.f16 %v2f16, %scale -> %v8f4[1] : i32
  %bf16_to_fp4 = rocdl.cvt.scalef32.pk.fp4.bf16 %v2bf16, %scale -> %v8f4[0] : i32

  %fp4_to_f32 = rocdl.cvt.scalef32.pk.f32.fp4 %v8f4[0], %scale : vector<2xf32>
  %fp4_to_f16 = rocdl.cvt.scalef32.pk.f16.fp4 %v8f4[1], %scale : vector<2xf16>
  %fp4_to_bf16 = rocdl.cvt.scalef32.pk.bf16.fp4 %v8f4[0], %scale : vector<2xbf16>

  %f32_to_fp4_sr = rocdl.cvt.scalef32.sr.pk.fp4.f32 %v2f32, %seed, %scale -> %v8f4[0] : i32
  %f16_to_fp4_sr = rocdl.cvt.scalef32.sr.pk.fp4.f16 %v2f16, %seed, %scale -> %v8f4[1] : i32
  %bf16_to_fp4_sr = rocdl.cvt.scalef32.sr.pk.fp4.bf16 %v2bf16, %seed, %scale -> %v8f4[0] : i32

  llvm.return
}

llvm.func @rocdl.s.waitcnt() {
  rocdl.s.waitcnt 0
  llvm.return
}

llvm.func @rocdl.s.sleep() {
  rocdl.s.sleep 0
  llvm.return
}

llvm.func @rocdl.s.nop() {
  rocdl.s.nop 0
  llvm.return
}

llvm.func @rocdl.s.barrier() {
  rocdl.s.barrier
  llvm.return
}

llvm.func @rocdl.s.barrier.init(%ptr : !llvm.ptr<3>) {
  rocdl.s.barrier.init %ptr member_cnt = 1 : !llvm.ptr<3>
  llvm.return
}

llvm.func @rocdl.s.barrier.signal() {
  rocdl.s.barrier.signal id = -1
  llvm.return
}

llvm.func @rocdl.s.barrier.signal.var(%ptr : !llvm.ptr<3>) {
  rocdl.s.barrier.signal.var %ptr member_cnt = 1 : !llvm.ptr<3>
  llvm.return
}

llvm.func @rocdl.s.barrier.join(%ptr : !llvm.ptr<3>) {
  rocdl.s.barrier.join %ptr : !llvm.ptr<3>
  llvm.return
}

llvm.func @rocdl.s.barrier.leave() {
  rocdl.s.barrier.leave id = 1
  llvm.return
}

llvm.func @rocdl.s.barrier.wait() {
  rocdl.s.barrier.wait id = -1
  llvm.return
}

llvm.func @rocdl.s.barrier.signal.isfirst() {
  %0 = rocdl.s.barrier.signal.isfirst id = 1 -> i1
  llvm.return
}

llvm.func @rocdl.s.get.barrier.state() {
  %0 = rocdl.s.get.barrier.state id = 1 -> i32
  llvm.return
}

llvm.func @rocdl.s.get.named.barrier.state(%ptr : !llvm.ptr<3>) {
  %0 = rocdl.s.get.named.barrier.state %ptr : !llvm.ptr<3> -> i32
  llvm.return
}

llvm.func @rocdl.s.wakeup.barrier(%ptr : !llvm.ptr<3>) {
  rocdl.s.wakeup.barrier %ptr : !llvm.ptr<3>
  llvm.return
}

llvm.func @rocdl.s.wait.dscnt() {
  rocdl.s.wait.dscnt 0
  llvm.return
}

llvm.func @rocdl.s.wait.loadcnt() {
  rocdl.s.wait.loadcnt 0
  llvm.return
}

llvm.func @rocdl.s.wait.storecnt() {
  rocdl.s.wait.storecnt 0
  llvm.return
}

llvm.func @rocdl.s.wait.expcnt() {
  rocdl.s.wait.expcnt 0
  llvm.return
}

llvm.func @rocdl.s.wait.asynccnt() {
  rocdl.s.wait.asynccnt 0
  llvm.return
}

llvm.func @rocdl.s.wait.tensorcnt() {
  rocdl.s.wait.tensorcnt 0
  llvm.return
}

llvm.func @rocdl.asyncmark() {
  rocdl.asyncmark
  llvm.return
}

llvm.func @rocdl.wait.asyncmark() {
  rocdl.wait.asyncmark 0
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl.raw.buffer.f32(%arg0: vector<4xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: f32, %arg5: vector<2xf32>, %arg6: vector<4xf32>) {
    %0 = rocdl.raw.buffer.load %arg0, %arg1, %arg2, 0 : f32
    %1 = rocdl.raw.buffer.load %arg0, %arg1, %arg2, 0 : vector<2xf32>
    %2 = rocdl.raw.buffer.load %arg0, %arg1, %arg2, 0 : vector<4xf32>
    rocdl.raw.buffer.store %arg4, %arg0, %arg1, %arg2, 0 : f32
    rocdl.raw.buffer.store %arg5, %arg0, %arg1, %arg2, 0 : vector<2xf32>
    rocdl.raw.buffer.store %arg6, %arg0, %arg1, %arg1, 0 : vector<4xf32>
    %3 = rocdl.raw.buffer.atomic.fadd %arg4, %arg0, %arg1, %arg2, 0 : f32
    %4 = rocdl.raw.buffer.atomic.fmax %arg4, %arg0, %arg1, %arg2, 0 : f32
    llvm.return
  }
  llvm.func @rocdl.raw.buffer.i32(%arg0: vector<4xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: vector<2xi32>, %arg6: vector<4xi32>) {
    %0 = rocdl.raw.buffer.atomic.smax %arg4, %arg0, %arg1, %arg2, 0 : i32
    %1 = rocdl.raw.buffer.atomic.umin %arg4, %arg0, %arg1, %arg2, 0 : i32
    %2 = rocdl.raw.buffer.atomic.cmpswap(%arg4, %arg4, %arg0, %arg1, %arg2, 0) : i32, vector<4xi32>
    llvm.return
  }
  llvm.func @rocdl_8bit_floats(%arg0: i32, %arg1: f16, %arg2: bf16, %arg3: i32) -> i32 {
    %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
    %1 = rocdl.cvt.f32.bf8 %arg0[0] : f32
    %2 = rocdl.cvt.f32.fp8 %arg0[0] : f32
    %3 = rocdl.cvt.scalef32.f32.bf8 %arg0[0], %0 : f32
    %4 = rocdl.cvt.scalef32.f32.fp8 %arg0[0], %0 : f32
    %5 = rocdl.cvt.scalef32.pk.f16.bf8 %arg0[false], %0 : vector<2xf16>
    %6 = rocdl.cvt.scalef32.pk.f16.fp8 %arg0[false], %0 : vector<2xf16>
    %7 = rocdl.cvt.scalef32.pk.bf16.bf8 %arg0[false], %0 : vector<2xbf16>
    %8 = rocdl.cvt.scalef32.pk.bf16.fp8 %arg0[false], %0 : vector<2xbf16>
    %9 = rocdl.cvt.scalef32.f16.fp8 %arg0[0], %0 -> %5[false] : vector<2xf16>
    %10 = rocdl.cvt.scalef32.f16.bf8 %arg0[0], %0 -> %5[false] : vector<2xf16>
    %11 = rocdl.cvt.pk.bf8.f32 %1, %2 -> %arg0[false] : i32
    %12 = rocdl.cvt.pk.fp8.f32 %1, %2 -> %11[false] : i32
    %13 = rocdl.cvt.pk.f32.bf8 %arg0[false] : vector<2xf32>
    %14 = rocdl.cvt.pk.f32.fp8 %arg0[false] : vector<2xf32>
    %15 = rocdl.cvt.sr.bf8.f32 %1, %arg3 -> %12[2] : i32
    %16 = rocdl.cvt.sr.fp8.f32 %2, %arg3 -> %15[3] : i32
    %17 = rocdl.cvt.scalef32.sr.fp8.f32 %2, %arg3, %0 -> %15[3] : i32
    %18 = rocdl.cvt.scalef32.sr.fp8.f16 %arg1, %arg3, %0 -> %15[3] : i32
    %19 = rocdl.cvt.scalef32.sr.fp8.bf16 %arg2, %arg3, %0 -> %15[3] : i32
    %20 = rocdl.cvt.sr.bf8.f32 %1, %arg3 -> %12[3] : i32
    %21 = rocdl.cvt.scalef32.sr.bf8.f32 %2, %arg3, %0 -> %12[3] : i32
    %22 = rocdl.cvt.scalef32.sr.bf8.f16 %arg1, %arg3, %0 -> %12[3] : i32
    %23 = rocdl.cvt.scalef32.sr.bf8.bf16 %arg2, %arg3, %0 -> %12[3] : i32
    %24 = rocdl.cvt.scalef32.pk.f32.fp8 %arg0[false], %0 : vector<2xf32>
    %25 = rocdl.cvt.scalef32.pk.f32.bf8 %arg0[false], %0 : vector<2xf32>
    llvm.return %16 : i32
  }
  llvm.func @rocdl_8bit_packed_v2i16(%arg0: f32, %arg1: f32, %arg2: vector<2xi16>) -> vector<2xi16> {
    %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
    %1 = rocdl.cvt.scalef32.pk.fp8.f32 %arg0, %arg1, %0 -> %arg2[false] : vector<2xi16>
    %2 = rocdl.cvt.scalef32.pk.bf8.f32 %arg0, %arg1, %0 -> %arg2[false] : vector<2xi16>
    llvm.return %1 : vector<2xi16>
  }
  llvm.func @rocdl_v2f16_v2i16(%arg0: vector<2xf16>, %arg1: vector<2xbf16>, %arg2: vector<2xi16>) -> vector<2xi16> {
    %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
    %1 = rocdl.cvt.scalef32.pk.fp8.f16 %arg0, %0 -> %arg2[false] : vector<2xi16>
    %2 = rocdl.cvt.scalef32.pk.fp8.bf16 %arg1, %0 -> %arg2[false] : vector<2xi16>
    %3 = rocdl.cvt.scalef32.pk.bf8.f16 %arg0, %0 -> %arg2[false] : vector<2xi16>
    %4 = rocdl.cvt.scalef32.pk.bf8.bf16 %arg1, %0 -> %arg2[false] : vector<2xi16>
    llvm.return %1 : vector<2xi16>
  }
  llvm.func @rocdl_6_bit_floats(%arg0: vector<6xi32>, %arg1: vector<16xf32>, %arg2: vector<32xf32>, %arg3: vector<32xf16>, %arg4: vector<32xbf16>, %arg5: i32, %arg6: f32) {
    %0 = rocdl.cvt.scalef32.2xpk16.bf6.f32 %arg1, %arg1, %arg6 : vector<6xi32>
    %1 = rocdl.cvt.scalef32.2xpk16.fp6.f32 %arg1, %arg1, %arg6 : vector<6xi32>
    %2 = rocdl.cvt.scalef32.pk32.bf6.f16 %arg3, %arg6 : vector<6xi32>
    %3 = rocdl.cvt.scalef32.pk32.fp6.f16 %arg3, %arg6 : vector<6xi32>
    %4 = rocdl.cvt.scalef32.pk32.bf6.bf16 %arg4, %arg6 : vector<6xi32>
    %5 = rocdl.cvt.scalef32.pk32.fp6.bf16 %arg4, %arg6 : vector<6xi32>
    %6 = rocdl.cvt.scalef32.pk32.f32.bf6 %arg0, %arg6 : vector<32xf32>
    %7 = rocdl.cvt.scalef32.pk32.f32.fp6 %arg0, %arg6 : vector<32xf32>
    %8 = rocdl.cvt.scalef32.pk32.f16.bf6 %arg0, %arg6 : vector<32xf16>
    %9 = rocdl.cvt.scalef32.pk32.f16.fp6 %arg0, %arg6 : vector<32xf16>
    %10 = rocdl.cvt.scalef32.pk32.bf16.bf6 %arg0, %arg6 : vector<32xbf16>
    %11 = rocdl.cvt.scalef32.pk32.bf16.fp6 %arg0, %arg6 : vector<32xbf16>
    %12 = rocdl.cvt.scalef32.sr.pk32.bf6.f32 %arg2, %arg5, %arg6 : vector<6xi32>
    %13 = rocdl.cvt.scalef32.sr.pk32.fp6.f32 %arg2, %arg5, %arg6 : vector<6xi32>
    %14 = rocdl.cvt.scalef32.sr.pk32.bf6.f16 %arg3, %arg5, %arg6 : vector<6xi32>
    %15 = rocdl.cvt.scalef32.sr.pk32.fp6.f16 %arg3, %arg5, %arg6 : vector<6xi32>
    %16 = rocdl.cvt.scalef32.sr.pk32.bf6.bf16 %arg4, %arg5, %arg6 : vector<6xi32>
    %17 = rocdl.cvt.scalef32.sr.pk32.fp6.bf16 %arg4, %arg5, %arg6 : vector<6xi32>
    llvm.return
  }
  llvm.func @rocdl_4_bit_floats(%arg0: i32, %arg1: f32, %arg2: vector<2xf32>, %arg3: vector<2xf16>, %arg4: vector<2xbf16>, %arg5: i32, %arg6: f32) {
    %0 = rocdl.cvt.scalef32.pk.fp4.f32 %arg1, %arg1, %arg6 -> %arg0[0] : i32
    %1 = rocdl.cvt.scalef32.pk.fp4.f16 %arg3, %arg6 -> %arg0[1] : i32
    %2 = rocdl.cvt.scalef32.pk.fp4.bf16 %arg4, %arg6 -> %arg0[0] : i32
    %3 = rocdl.cvt.scalef32.pk.f32.fp4 %arg0[0], %arg6 : vector<2xf32>
    %4 = rocdl.cvt.scalef32.pk.f16.fp4 %arg0[1], %arg6 : vector<2xf16>
    %5 = rocdl.cvt.scalef32.pk.bf16.fp4 %arg0[0], %arg6 : vector<2xbf16>
    %6 = rocdl.cvt.scalef32.sr.pk.fp4.f32 %arg2, %arg5, %arg6 -> %arg0[0] : i32
    %7 = rocdl.cvt.scalef32.sr.pk.fp4.f16 %arg3, %arg5, %arg6 -> %arg0[1] : i32
    %8 = rocdl.cvt.scalef32.sr.pk.fp4.bf16 %arg4, %arg5, %arg6 -> %arg0[0] : i32
    llvm.return
  }
  llvm.func @rocdl.s.waitcnt() {
    rocdl.s.waitcnt 0
    llvm.return
  }
  llvm.func @rocdl.s.sleep() {
    rocdl.s.sleep 0
    llvm.return
  }
  llvm.func @rocdl.s.nop() {
    rocdl.s.nop 0
    llvm.return
  }
  llvm.func @rocdl.s.barrier() {
    rocdl.s.barrier
    llvm.return
  }
  llvm.func @rocdl.s.barrier.init(%arg0: !llvm.ptr<3>) {
    rocdl.s.barrier.init %arg0 member_cnt = 1 : !llvm.ptr<3>
    llvm.return
  }
  llvm.func @rocdl.s.barrier.signal() {
    rocdl.s.barrier.signal id = -1
    llvm.return
  }
  llvm.func @rocdl.s.barrier.signal.var(%arg0: !llvm.ptr<3>) {
    rocdl.s.barrier.signal.var %arg0 member_cnt = 1 : !llvm.ptr<3>
    llvm.return
  }
  llvm.func @rocdl.s.barrier.join(%arg0: !llvm.ptr<3>) {
    rocdl.s.barrier.join %arg0 : !llvm.ptr<3>
    llvm.return
  }
  llvm.func @rocdl.s.barrier.leave() {
    rocdl.s.barrier.leave id = 1
    llvm.return
  }
  llvm.func @rocdl.s.barrier.wait() {
    rocdl.s.barrier.wait id = -1
    llvm.return
  }
  llvm.func @rocdl.s.barrier.signal.isfirst() {
    %0 = rocdl.s.barrier.signal.isfirst id = 1 -> i1
    llvm.return
  }
  llvm.func @rocdl.s.get.barrier.state() {
    %0 = rocdl.s.get.barrier.state id = 1 -> i32
    llvm.return
  }
  llvm.func @rocdl.s.get.named.barrier.state(%arg0: !llvm.ptr<3>) {
    %0 = rocdl.s.get.named.barrier.state %arg0 : !llvm.ptr<3> -> i32
    llvm.return
  }
  llvm.func @rocdl.s.wakeup.barrier(%arg0: !llvm.ptr<3>) {
    rocdl.s.wakeup.barrier %arg0 : !llvm.ptr<3>
    llvm.return
  }
  llvm.func @rocdl.s.wait.dscnt() {
    rocdl.s.wait.dscnt 0
    llvm.return
  }
  llvm.func @rocdl.s.wait.loadcnt() {
    rocdl.s.wait.loadcnt 0
    llvm.return
  }
  llvm.func @rocdl.s.wait.storecnt() {
    rocdl.s.wait.storecnt 0
    llvm.return
  }
  llvm.func @rocdl.s.wait.expcnt() {
    rocdl.s.wait.expcnt 0
    llvm.return
  }
  llvm.func @rocdl.s.wait.asynccnt() {
    rocdl.s.wait.asynccnt 0
    llvm.return
  }
  llvm.func @rocdl.s.wait.tensorcnt() {
    rocdl.s.wait.tensorcnt 0
    llvm.return
  }
  llvm.func @rocdl.asyncmark() {
    rocdl.asyncmark
    llvm.return
  }
  llvm.func @rocdl.wait.asyncmark() {
    rocdl.wait.asyncmark 0
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<4xi32>, i32, i32, i32, f32, vector<2xf32>, vector<4xf32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.buffer.f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg36: vector<4xi32>, %arg37: i32, %arg38: i32, %arg39: i32, %arg40: f32, %arg41: vector<2xf32>, %arg42: vector<4xf32>):
    %67 = "rocdl.raw.buffer.load"(%arg36, %arg37, %arg38) <{aux = 0 : i32}> : (vector<4xi32>, i32, i32) -> f32
    %68 = "rocdl.raw.buffer.load"(%arg36, %arg37, %arg38) <{aux = 0 : i32}> : (vector<4xi32>, i32, i32) -> vector<2xf32>
    %69 = "rocdl.raw.buffer.load"(%arg36, %arg37, %arg38) <{aux = 0 : i32}> : (vector<4xi32>, i32, i32) -> vector<4xf32>
    "rocdl.raw.buffer.store"(%arg40, %arg36, %arg37, %arg38) <{aux = 0 : i32}> : (f32, vector<4xi32>, i32, i32) -> ()
    "rocdl.raw.buffer.store"(%arg41, %arg36, %arg37, %arg38) <{aux = 0 : i32}> : (vector<2xf32>, vector<4xi32>, i32, i32) -> ()
    "rocdl.raw.buffer.store"(%arg42, %arg36, %arg37, %arg37) <{aux = 0 : i32}> : (vector<4xf32>, vector<4xi32>, i32, i32) -> ()
    %70 = "rocdl.raw.buffer.atomic.fadd"(%arg40, %arg36, %arg37, %arg38) <{aux = 0 : i32}> : (f32, vector<4xi32>, i32, i32) -> f32
    %71 = "rocdl.raw.buffer.atomic.fmax"(%arg40, %arg36, %arg37, %arg38) <{aux = 0 : i32}> : (f32, vector<4xi32>, i32, i32) -> f32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<4xi32>, i32, i32, i32, i32, vector<2xi32>, vector<4xi32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.buffer.i32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg29: vector<4xi32>, %arg30: i32, %arg31: i32, %arg32: i32, %arg33: i32, %arg34: vector<2xi32>, %arg35: vector<4xi32>):
    %64 = "rocdl.raw.buffer.atomic.smax"(%arg33, %arg29, %arg30, %arg31) <{aux = 0 : i32}> : (i32, vector<4xi32>, i32, i32) -> i32
    %65 = "rocdl.raw.buffer.atomic.umin"(%arg33, %arg29, %arg30, %arg31) <{aux = 0 : i32}> : (i32, vector<4xi32>, i32, i32) -> i32
    %66 = "rocdl.raw.buffer.atomic.cmpswap"(%arg33, %arg33, %arg29, %arg30, %arg31) <{aux = 0 : i32}> : (i32, i32, vector<4xi32>, i32, i32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, f16, bf16, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_8bit_floats", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg25: i32, %arg26: f16, %arg27: bf16, %arg28: i32):
    %38 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %39 = "rocdl.cvt.f32.bf8"(%arg25) <{byteSel = 0 : i32}> : (i32) -> f32
    %40 = "rocdl.cvt.f32.fp8"(%arg25) <{byteSel = 0 : i32}> : (i32) -> f32
    %41 = "rocdl.cvt.scalef32.f32.bf8"(%arg25, %38) <{srcSelIndex = 0 : i32}> : (i32, f32) -> f32
    %42 = "rocdl.cvt.scalef32.f32.fp8"(%arg25, %38) <{srcSelIndex = 0 : i32}> : (i32, f32) -> f32
    %43 = "rocdl.cvt.scalef32.pk.f16.bf8"(%arg25, %38) <{srcLoHiSel = false}> : (i32, f32) -> vector<2xf16>
    %44 = "rocdl.cvt.scalef32.pk.f16.fp8"(%arg25, %38) <{srcLoHiSel = false}> : (i32, f32) -> vector<2xf16>
    %45 = "rocdl.cvt.scalef32.pk.bf16.bf8"(%arg25, %38) <{srcLoHiSel = false}> : (i32, f32) -> vector<2xbf16>
    %46 = "rocdl.cvt.scalef32.pk.bf16.fp8"(%arg25, %38) <{srcLoHiSel = false}> : (i32, f32) -> vector<2xbf16>
    %47 = "rocdl.cvt.scalef32.f16.fp8"(%43, %arg25, %38) <{dstLoHiSel = false, srcSelIndex = 0 : i32}> : (vector<2xf16>, i32, f32) -> vector<2xf16>
    %48 = "rocdl.cvt.scalef32.f16.bf8"(%43, %arg25, %38) <{dstLoHiSel = false, srcSelIndex = 0 : i32}> : (vector<2xf16>, i32, f32) -> vector<2xf16>
    %49 = "rocdl.cvt.pk.bf8.f32"(%39, %40, %arg25) <{wordSel = false}> : (f32, f32, i32) -> i32
    %50 = "rocdl.cvt.pk.fp8.f32"(%39, %40, %49) <{wordSel = false}> : (f32, f32, i32) -> i32
    %51 = "rocdl.cvt.pk.f32.bf8"(%arg25) <{wordSel = false}> : (i32) -> vector<2xf32>
    %52 = "rocdl.cvt.pk.f32.fp8"(%arg25) <{wordSel = false}> : (i32) -> vector<2xf32>
    %53 = "rocdl.cvt.sr.bf8.f32"(%39, %arg28, %50) <{byteSel = 2 : i32}> : (f32, i32, i32) -> i32
    %54 = "rocdl.cvt.sr.fp8.f32"(%40, %arg28, %53) <{byteSel = 3 : i32}> : (f32, i32, i32) -> i32
    %55 = "rocdl.cvt.scalef32.sr.fp8.f32"(%53, %40, %arg28, %38) <{dstSelIndex = 3 : i32}> : (i32, f32, i32, f32) -> i32
    %56 = "rocdl.cvt.scalef32.sr.fp8.f16"(%53, %arg26, %arg28, %38) <{dstSelIndex = 3 : i32}> : (i32, f16, i32, f32) -> i32
    %57 = "rocdl.cvt.scalef32.sr.fp8.bf16"(%53, %arg27, %arg28, %38) <{dstSelIndex = 3 : i32}> : (i32, bf16, i32, f32) -> i32
    %58 = "rocdl.cvt.sr.bf8.f32"(%39, %arg28, %50) <{byteSel = 3 : i32}> : (f32, i32, i32) -> i32
    %59 = "rocdl.cvt.scalef32.sr.bf8.f32"(%50, %40, %arg28, %38) <{dstSelIndex = 3 : i32}> : (i32, f32, i32, f32) -> i32
    %60 = "rocdl.cvt.scalef32.sr.bf8.f16"(%50, %arg26, %arg28, %38) <{dstSelIndex = 3 : i32}> : (i32, f16, i32, f32) -> i32
    %61 = "rocdl.cvt.scalef32.sr.bf8.bf16"(%50, %arg27, %arg28, %38) <{dstSelIndex = 3 : i32}> : (i32, bf16, i32, f32) -> i32
    %62 = "rocdl.cvt.scalef32.pk.f32.fp8"(%arg25, %38) <{srcLoHiSel = false}> : (i32, f32) -> vector<2xf32>
    %63 = "rocdl.cvt.scalef32.pk.f32.bf8"(%arg25, %38) <{srcLoHiSel = false}> : (i32, f32) -> vector<2xf32>
    "llvm.return"(%54) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xi16> (f32, f32, vector<2xi16>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_8bit_packed_v2i16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg22: f32, %arg23: f32, %arg24: vector<2xi16>):
    %35 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %36 = "rocdl.cvt.scalef32.pk.fp8.f32"(%arg24, %arg22, %arg23, %35) <{dstLoHiSel = false}> : (vector<2xi16>, f32, f32, f32) -> vector<2xi16>
    %37 = "rocdl.cvt.scalef32.pk.bf8.f32"(%arg24, %arg22, %arg23, %35) <{dstLoHiSel = false}> : (vector<2xi16>, f32, f32, f32) -> vector<2xi16>
    "llvm.return"(%36) : (vector<2xi16>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xi16> (vector<2xf16>, vector<2xbf16>, vector<2xi16>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_v2f16_v2i16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg19: vector<2xf16>, %arg20: vector<2xbf16>, %arg21: vector<2xi16>):
    %30 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %31 = "rocdl.cvt.scalef32.pk.fp8.f16"(%arg21, %arg19, %30) <{dstLoHiSel = false}> : (vector<2xi16>, vector<2xf16>, f32) -> vector<2xi16>
    %32 = "rocdl.cvt.scalef32.pk.fp8.bf16"(%arg21, %arg20, %30) <{dstLoHiSel = false}> : (vector<2xi16>, vector<2xbf16>, f32) -> vector<2xi16>
    %33 = "rocdl.cvt.scalef32.pk.bf8.f16"(%arg21, %arg19, %30) <{dstLoHiSel = false}> : (vector<2xi16>, vector<2xf16>, f32) -> vector<2xi16>
    %34 = "rocdl.cvt.scalef32.pk.bf8.bf16"(%arg21, %arg20, %30) <{dstLoHiSel = false}> : (vector<2xi16>, vector<2xbf16>, f32) -> vector<2xi16>
    "llvm.return"(%31) : (vector<2xi16>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<6xi32>, vector<16xf32>, vector<32xf32>, vector<32xf16>, vector<32xbf16>, i32, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_6_bit_floats", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg12: vector<6xi32>, %arg13: vector<16xf32>, %arg14: vector<32xf32>, %arg15: vector<32xf16>, %arg16: vector<32xbf16>, %arg17: i32, %arg18: f32):
    %12 = "rocdl.cvt.scalef32.2xpk16.bf6.f32"(%arg13, %arg13, %arg18) : (vector<16xf32>, vector<16xf32>, f32) -> vector<6xi32>
    %13 = "rocdl.cvt.scalef32.2xpk16.fp6.f32"(%arg13, %arg13, %arg18) : (vector<16xf32>, vector<16xf32>, f32) -> vector<6xi32>
    %14 = "rocdl.cvt.scalef32.pk32.bf6.f16"(%arg15, %arg18) : (vector<32xf16>, f32) -> vector<6xi32>
    %15 = "rocdl.cvt.scalef32.pk32.fp6.f16"(%arg15, %arg18) : (vector<32xf16>, f32) -> vector<6xi32>
    %16 = "rocdl.cvt.scalef32.pk32.bf6.bf16"(%arg16, %arg18) : (vector<32xbf16>, f32) -> vector<6xi32>
    %17 = "rocdl.cvt.scalef32.pk32.fp6.bf16"(%arg16, %arg18) : (vector<32xbf16>, f32) -> vector<6xi32>
    %18 = "rocdl.cvt.scalef32.pk32.f32.bf6"(%arg12, %arg18) : (vector<6xi32>, f32) -> vector<32xf32>
    %19 = "rocdl.cvt.scalef32.pk32.f32.fp6"(%arg12, %arg18) : (vector<6xi32>, f32) -> vector<32xf32>
    %20 = "rocdl.cvt.scalef32.pk32.f16.bf6"(%arg12, %arg18) : (vector<6xi32>, f32) -> vector<32xf16>
    %21 = "rocdl.cvt.scalef32.pk32.f16.fp6"(%arg12, %arg18) : (vector<6xi32>, f32) -> vector<32xf16>
    %22 = "rocdl.cvt.scalef32.pk32.bf16.bf6"(%arg12, %arg18) : (vector<6xi32>, f32) -> vector<32xbf16>
    %23 = "rocdl.cvt.scalef32.pk32.bf16.fp6"(%arg12, %arg18) : (vector<6xi32>, f32) -> vector<32xbf16>
    %24 = "rocdl.cvt.scalef32.sr.pk32.bf6.f32"(%arg14, %arg17, %arg18) : (vector<32xf32>, i32, f32) -> vector<6xi32>
    %25 = "rocdl.cvt.scalef32.sr.pk32.fp6.f32"(%arg14, %arg17, %arg18) : (vector<32xf32>, i32, f32) -> vector<6xi32>
    %26 = "rocdl.cvt.scalef32.sr.pk32.bf6.f16"(%arg15, %arg17, %arg18) : (vector<32xf16>, i32, f32) -> vector<6xi32>
    %27 = "rocdl.cvt.scalef32.sr.pk32.fp6.f16"(%arg15, %arg17, %arg18) : (vector<32xf16>, i32, f32) -> vector<6xi32>
    %28 = "rocdl.cvt.scalef32.sr.pk32.bf6.bf16"(%arg16, %arg17, %arg18) : (vector<32xbf16>, i32, f32) -> vector<6xi32>
    %29 = "rocdl.cvt.scalef32.sr.pk32.fp6.bf16"(%arg16, %arg17, %arg18) : (vector<32xbf16>, i32, f32) -> vector<6xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, f32, vector<2xf32>, vector<2xf16>, vector<2xbf16>, i32, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_4_bit_floats", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg5: i32, %arg6: f32, %arg7: vector<2xf32>, %arg8: vector<2xf16>, %arg9: vector<2xbf16>, %arg10: i32, %arg11: f32):
    %3 = "rocdl.cvt.scalef32.pk.fp4.f32"(%arg5, %arg6, %arg6, %arg11) <{dstSelIndex = 0 : i32}> : (i32, f32, f32, f32) -> i32
    %4 = "rocdl.cvt.scalef32.pk.fp4.f16"(%arg5, %arg8, %arg11) <{dstSelIndex = 1 : i32}> : (i32, vector<2xf16>, f32) -> i32
    %5 = "rocdl.cvt.scalef32.pk.fp4.bf16"(%arg5, %arg9, %arg11) <{dstSelIndex = 0 : i32}> : (i32, vector<2xbf16>, f32) -> i32
    %6 = "rocdl.cvt.scalef32.pk.f32.fp4"(%arg5, %arg11) <{srcSelIndex = 0 : i32}> : (i32, f32) -> vector<2xf32>
    %7 = "rocdl.cvt.scalef32.pk.f16.fp4"(%arg5, %arg11) <{srcSelIndex = 1 : i32}> : (i32, f32) -> vector<2xf16>
    %8 = "rocdl.cvt.scalef32.pk.bf16.fp4"(%arg5, %arg11) <{srcSelIndex = 0 : i32}> : (i32, f32) -> vector<2xbf16>
    %9 = "rocdl.cvt.scalef32.sr.pk.fp4.f32"(%arg5, %arg7, %arg10, %arg11) <{dstSelIndex = 0 : i32}> : (i32, vector<2xf32>, i32, f32) -> i32
    %10 = "rocdl.cvt.scalef32.sr.pk.fp4.f16"(%arg5, %arg8, %arg10, %arg11) <{dstSelIndex = 1 : i32}> : (i32, vector<2xf16>, i32, f32) -> i32
    %11 = "rocdl.cvt.scalef32.sr.pk.fp4.bf16"(%arg5, %arg9, %arg10, %arg11) <{dstSelIndex = 0 : i32}> : (i32, vector<2xbf16>, i32, f32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.waitcnt", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "rocdl.s.waitcnt"() <{bitfield = 0 : i32}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.sleep", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "rocdl.s.sleep"() <{count = 0 : i32}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.nop", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "rocdl.s.nop"() <{count = 0 : i16}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.barrier", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "rocdl.s.barrier"() : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.barrier.init", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr<3>):
    "rocdl.s.barrier.init"(%arg4) <{memberCnt = 1 : i32}> : (!llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.barrier.signal", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "rocdl.s.barrier.signal"() <{id = -1 : i32}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.barrier.signal.var", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: !llvm.ptr<3>):
    "rocdl.s.barrier.signal.var"(%arg3) <{memberCnt = 1 : i32}> : (!llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.barrier.join", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr<3>):
    "rocdl.s.barrier.join"(%arg2) : (!llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.barrier.leave", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "rocdl.s.barrier.leave"() <{id = 1 : i16}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.barrier.wait", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "rocdl.s.barrier.wait"() <{id = -1 : i16}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.barrier.signal.isfirst", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %2 = "rocdl.s.barrier.signal.isfirst"() <{id = 1 : i32}> : () -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.get.barrier.state", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %1 = "rocdl.s.get.barrier.state"() <{id = 1 : i32}> : () -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.get.named.barrier.state", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: !llvm.ptr<3>):
    %0 = "rocdl.s.get.named.barrier.state"(%arg1) : (!llvm.ptr<3>) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.wakeup.barrier", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    "rocdl.s.wakeup.barrier"(%arg0) : (!llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.wait.dscnt", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "rocdl.s.wait.dscnt"() <{count = 0 : i16}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.wait.loadcnt", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "rocdl.s.wait.loadcnt"() <{count = 0 : i16}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.wait.storecnt", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "rocdl.s.wait.storecnt"() <{count = 0 : i16}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.wait.expcnt", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "rocdl.s.wait.expcnt"() <{count = 0 : i16}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.wait.asynccnt", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "rocdl.s.wait.asynccnt"() <{count = 0 : i16}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.s.wait.tensorcnt", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "rocdl.s.wait.tensorcnt"() <{count = 0 : i16}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.asyncmark", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "rocdl.asyncmark"() : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.wait.asyncmark", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "rocdl.wait.asyncmark"() <{count = 0 : i16}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_1 {
            input: r#"llvm.func @rocdl.swmmac(%v32f16 : vector<32xf16>, %v32bf16 : vector<32xbf16>,
                        %v16f16 : vector<16xf16>, %v16bf16 : vector<16xbf16>, %v16i32 : vector<16xi32>, %v16i16 : vector<16xi16>,
                        %v8f32 : vector<8xf32>, %v8i32 : vector<8xi32>, %v8f16 : vector<8xf16>, %v8bf16 : vector<8xbf16>, %v8i16 : vector<8xi16>,
                        %v4f32 : vector<4xf32>, %v4f16 : vector<4xf16>, %v4i32 : vector<4xi32>, %v4i16 : vector<4xi16>,
                        %v2i32 : vector<2xi32>, %v1i32 : i32, %index : i32) -> vector<8xf32> {


  // Wave32

  %w32_0 = rocdl.swmmac.f32.16x16x32.f16 %v8f16, %v16f16, %v8f32, %index : (vector<8xf16>, vector<16xf16>, vector<8xf32>, i32) -> vector<8xf32>

  %w32_1 = rocdl.swmmac.f32.16x16x32.bf16 %v8i16, %v16i16, %v8f32, %index : (vector<8xi16>, vector<16xi16>, vector<8xf32>, i32) -> vector<8xf32>

  %w32_2 = rocdl.swmmac.f16.16x16x32.f16 %v8f16, %v16f16, %v8f16, %index : (vector<8xf16>, vector<16xf16>, vector<8xf16>, i32) -> vector<8xf16>

  %w32_3 = rocdl.swmmac.bf16.16x16x32.bf16 %v8i16, %v16i16, %v8i16, %index : (vector<8xi16>, vector<16xi16>, vector<8xi16>, i32) -> vector<8xi16>

  %w32_4 = rocdl.swmmac.i32.16x16x32.iu8 %v2i32, %v4i32, %v8i32, %index {signA = false, signB = false, clamp = false} : (vector<2xi32>, vector<4xi32>, vector<8xi32>, i32) -> vector<8xi32>

  %w32_5 = rocdl.swmmac.i32.16x16x32.iu4 %v1i32, %v2i32, %v8i32, %index {signA = false, signB = false, clamp = false} : (i32, vector<2xi32>, vector<8xi32>, i32) -> vector<8xi32>

  %w32_6 = rocdl.swmmac.i32.16x16x64.iu4 %v2i32, %v4i32, %v8i32, %index {signA = false, signB = false, clamp = false} : (vector<2xi32>, vector<4xi32>, vector<8xi32>, i32) -> vector<8xi32>

  %w32_7 = rocdl.swmmac.f32.16x16x32.fp8.fp8 %v2i32, %v4i32, %v8f32, %index : (vector<2xi32>, vector<4xi32>, vector<8xf32>, i32) -> vector<8xf32>

  %w32_8 = rocdl.swmmac.f32.16x16x32.fp8.bf8 %v2i32, %v4i32, %v8f32, %index : (vector<2xi32>, vector<4xi32>, vector<8xf32>, i32) -> vector<8xf32>

  %w32_9 = rocdl.swmmac.f32.16x16x32.bf8.fp8 %v2i32, %v4i32, %v8f32, %index : (vector<2xi32>, vector<4xi32>, vector<8xf32>, i32) -> vector<8xf32>

  %w32_10 = rocdl.swmmac.f32.16x16x32.bf8.bf8 %v2i32, %v4i32, %v8f32, %index : (vector<2xi32>, vector<4xi32>, vector<8xf32>, i32) -> vector<8xf32>

  %w32_11 = rocdl.swmmac.f32.16x16x64.f16 %v16f16, %v32f16, %v8f32, %index {signA = false, signB = false, reuseA = false, reuseB = false} : (vector<16xf16>, vector<32xf16>, vector<8xf32>, i32) -> vector<8xf32>

  %w32_12 = rocdl.swmmac.f32.16x16x64.bf16 %v16bf16, %v32bf16, %v8f32, %index {signA = false, signB = false, reuseA = false, reuseB = false} : (vector<16xbf16>, vector<32xbf16>, vector<8xf32>, i32) -> vector<8xf32>

  %w32_13 = rocdl.swmmac.f16.16x16x64.f16 %v16f16, %v32f16, %v8f16, %index {signA = false, signB = false, reuseA = false, reuseB = false} : (vector<16xf16>, vector<32xf16>, vector<8xf16>, i32) -> vector<8xf16>

  %w32_14 = rocdl.swmmac.bf16.16x16x64.bf16 %v16bf16, %v32bf16, %v8bf16, %index {signA = false, signB = false, reuseA = false, reuseB = false} : (vector<16xbf16>, vector<32xbf16>, vector<8xbf16>, i32) -> vector<8xbf16>

  %w32_15 = rocdl.swmmac.bf16f32.16x16x64.bf16 %v16bf16, %v32bf16, %v8bf16, %index {signA = false, signB = false, reuseA = false, reuseB = false} : (vector<16xbf16>, vector<32xbf16>, vector<8xbf16>, i32) -> vector<8xbf16>

  %w32_16 = rocdl.swmmac.f32.16x16x128.fp8.fp8 %v8i32, %v16i32, %v8f32, %index {reuseA = false, reuseB = false} : (vector<8xi32>, vector<16xi32>, vector<8xf32>, i32) -> vector<8xf32>

  %w32_17 = rocdl.swmmac.f32.16x16x128.fp8.bf8 %v8i32, %v16i32, %v8f32, %index {reuseA = false, reuseB = false} : (vector<8xi32>, vector<16xi32>, vector<8xf32>, i32) -> vector<8xf32>

  %w32_18 = rocdl.swmmac.f32.16x16x128.bf8.fp8 %v8i32, %v16i32, %v8f32, %index {reuseA = false, reuseB = false} : (vector<8xi32>, vector<16xi32>, vector<8xf32>, i32) -> vector<8xf32>

  %w32_19 = rocdl.swmmac.f32.16x16x128.bf8.bf8 %v8i32, %v16i32, %v8f32, %index {reuseA = false, reuseB = false} : (vector<8xi32>, vector<16xi32>, vector<8xf32>, i32) -> vector<8xf32>

  %w32_20 = rocdl.swmmac.f16.16x16x128.fp8.fp8 %v8i32, %v16i32, %v8f16, %index {reuseA = false, reuseB = false} : (vector<8xi32>, vector<16xi32>, vector<8xf16>, i32) -> vector<8xf16>

  %w32_21 = rocdl.swmmac.f16.16x16x128.fp8.bf8 %v8i32, %v16i32, %v8f16, %index {reuseA = false, reuseB = false} : (vector<8xi32>, vector<16xi32>, vector<8xf16>, i32) -> vector<8xf16>

  %w32_22 = rocdl.swmmac.f16.16x16x128.bf8.fp8 %v8i32, %v16i32, %v8f16, %index {reuseA = false, reuseB = false} : (vector<8xi32>, vector<16xi32>, vector<8xf16>, i32) -> vector<8xf16>

  %w32_23 = rocdl.swmmac.f16.16x16x128.bf8.bf8 %v8i32, %v16i32, %v8f16, %index {reuseA = false, reuseB = false} : (vector<8xi32>, vector<16xi32>, vector<8xf16>, i32) -> vector<8xf16>

  %w32_24 = rocdl.swmmac.i32.16x16x128.iu8 %v8i32, %v16i32, %v8i32, %index {signA = false, signB = false, reuseA = false, reuseB = false, clamp = false} : (vector<8xi32>, vector<16xi32>, vector<8xi32>, i32) -> vector<8xi32>


  // Wave64

  %w64_0 = rocdl.swmmac.f32.16x16x32.f16 %v4f16, %v8f16, %v4f32, %index : (vector<4xf16>, vector<8xf16>, vector<4xf32>, i32) -> vector<4xf32>

  %w64_1 = rocdl.swmmac.f32.16x16x32.bf16 %v4i16, %v8i16, %v4f32, %index : (vector<4xi16>, vector<8xi16>, vector<4xf32>, i32) -> vector<4xf32>

  %w64_2 = rocdl.swmmac.f16.16x16x32.f16 %v4f16, %v8f16, %v4f16, %index : (vector<4xf16>, vector<8xf16>, vector<4xf16>, i32) -> vector<4xf16>

  %w64_3 = rocdl.swmmac.bf16.16x16x32.bf16 %v4i16, %v8i16, %v4i16, %index : (vector<4xi16>, vector<8xi16>, vector<4xi16>, i32) -> vector<4xi16>

  %w64_4 = rocdl.swmmac.i32.16x16x32.iu8 %v1i32, %v2i32, %v4i32, %index {signA = false, signB = false, clamp = false} : (i32, vector<2xi32>, vector<4xi32>, i32) -> vector<4xi32>

  %w64_5 = rocdl.swmmac.i32.16x16x32.iu4 %v1i32, %v1i32, %v4i32, %index {signA = false, signB = false, clamp = false} : (i32, i32, vector<4xi32>, i32) -> vector<4xi32>

  %w64_6 = rocdl.swmmac.i32.16x16x64.iu4 %v1i32, %v2i32, %v4i32, %index {signA = false, signB = false, clamp = false} : (i32, vector<2xi32>, vector<4xi32>, i32) -> vector<4xi32>

  %w64_7 = rocdl.swmmac.f32.16x16x32.fp8.fp8 %v1i32, %v2i32, %v4f32, %index : (i32, vector<2xi32>, vector<4xf32>, i32) -> vector<4xf32>

  %w64_8 = rocdl.swmmac.f32.16x16x32.fp8.bf8 %v1i32, %v2i32, %v4f32, %index : (i32, vector<2xi32>, vector<4xf32>, i32) -> vector<4xf32>

  %w64_9 = rocdl.swmmac.f32.16x16x32.bf8.fp8 %v1i32, %v2i32, %v4f32, %index : (i32, vector<2xi32>, vector<4xf32>, i32) -> vector<4xf32>

  %w64_10 = rocdl.swmmac.f32.16x16x32.bf8.bf8 %v1i32, %v2i32, %v4f32, %index : (i32, vector<2xi32>, vector<4xf32>, i32) -> vector<4xf32>

  llvm.return %w32_0 : vector<8xf32>
}
"#,
            custom: r#"module {
  llvm.func @rocdl.swmmac(%arg0: vector<32xf16>, %arg1: vector<32xbf16>, %arg2: vector<16xf16>, %arg3: vector<16xbf16>, %arg4: vector<16xi32>, %arg5: vector<16xi16>, %arg6: vector<8xf32>, %arg7: vector<8xi32>, %arg8: vector<8xf16>, %arg9: vector<8xbf16>, %arg10: vector<8xi16>, %arg11: vector<4xf32>, %arg12: vector<4xf16>, %arg13: vector<4xi32>, %arg14: vector<4xi16>, %arg15: vector<2xi32>, %arg16: i32, %arg17: i32) -> vector<8xf32> {
    %0 = rocdl.swmmac.f32.16x16x32.f16 %arg8, %arg2, %arg6, %arg17 : (vector<8xf16>, vector<16xf16>, vector<8xf32>, i32) -> vector<8xf32>
    %1 = rocdl.swmmac.f32.16x16x32.bf16 %arg10, %arg5, %arg6, %arg17 : (vector<8xi16>, vector<16xi16>, vector<8xf32>, i32) -> vector<8xf32>
    %2 = rocdl.swmmac.f16.16x16x32.f16 %arg8, %arg2, %arg8, %arg17 : (vector<8xf16>, vector<16xf16>, vector<8xf16>, i32) -> vector<8xf16>
    %3 = rocdl.swmmac.bf16.16x16x32.bf16 %arg10, %arg5, %arg10, %arg17 : (vector<8xi16>, vector<16xi16>, vector<8xi16>, i32) -> vector<8xi16>
    %4 = rocdl.swmmac.i32.16x16x32.iu8 %arg15, %arg13, %arg7, %arg17 : (vector<2xi32>, vector<4xi32>, vector<8xi32>, i32) -> vector<8xi32>
    %5 = rocdl.swmmac.i32.16x16x32.iu4 %arg16, %arg15, %arg7, %arg17 : (i32, vector<2xi32>, vector<8xi32>, i32) -> vector<8xi32>
    %6 = rocdl.swmmac.i32.16x16x64.iu4 %arg15, %arg13, %arg7, %arg17 : (vector<2xi32>, vector<4xi32>, vector<8xi32>, i32) -> vector<8xi32>
    %7 = rocdl.swmmac.f32.16x16x32.fp8.fp8 %arg15, %arg13, %arg6, %arg17 : (vector<2xi32>, vector<4xi32>, vector<8xf32>, i32) -> vector<8xf32>
    %8 = rocdl.swmmac.f32.16x16x32.fp8.bf8 %arg15, %arg13, %arg6, %arg17 : (vector<2xi32>, vector<4xi32>, vector<8xf32>, i32) -> vector<8xf32>
    %9 = rocdl.swmmac.f32.16x16x32.bf8.fp8 %arg15, %arg13, %arg6, %arg17 : (vector<2xi32>, vector<4xi32>, vector<8xf32>, i32) -> vector<8xf32>
    %10 = rocdl.swmmac.f32.16x16x32.bf8.bf8 %arg15, %arg13, %arg6, %arg17 : (vector<2xi32>, vector<4xi32>, vector<8xf32>, i32) -> vector<8xf32>
    %11 = rocdl.swmmac.f32.16x16x64.f16 %arg2, %arg0, %arg6, %arg17 : (vector<16xf16>, vector<32xf16>, vector<8xf32>, i32) -> vector<8xf32>
    %12 = rocdl.swmmac.f32.16x16x64.bf16 %arg3, %arg1, %arg6, %arg17 : (vector<16xbf16>, vector<32xbf16>, vector<8xf32>, i32) -> vector<8xf32>
    %13 = rocdl.swmmac.f16.16x16x64.f16 %arg2, %arg0, %arg8, %arg17 : (vector<16xf16>, vector<32xf16>, vector<8xf16>, i32) -> vector<8xf16>
    %14 = rocdl.swmmac.bf16.16x16x64.bf16 %arg3, %arg1, %arg9, %arg17 : (vector<16xbf16>, vector<32xbf16>, vector<8xbf16>, i32) -> vector<8xbf16>
    %15 = rocdl.swmmac.bf16f32.16x16x64.bf16 %arg3, %arg1, %arg9, %arg17 : (vector<16xbf16>, vector<32xbf16>, vector<8xbf16>, i32) -> vector<8xbf16>
    %16 = rocdl.swmmac.f32.16x16x128.fp8.fp8 %arg7, %arg4, %arg6, %arg17 : (vector<8xi32>, vector<16xi32>, vector<8xf32>, i32) -> vector<8xf32>
    %17 = rocdl.swmmac.f32.16x16x128.fp8.bf8 %arg7, %arg4, %arg6, %arg17 : (vector<8xi32>, vector<16xi32>, vector<8xf32>, i32) -> vector<8xf32>
    %18 = rocdl.swmmac.f32.16x16x128.bf8.fp8 %arg7, %arg4, %arg6, %arg17 : (vector<8xi32>, vector<16xi32>, vector<8xf32>, i32) -> vector<8xf32>
    %19 = rocdl.swmmac.f32.16x16x128.bf8.bf8 %arg7, %arg4, %arg6, %arg17 : (vector<8xi32>, vector<16xi32>, vector<8xf32>, i32) -> vector<8xf32>
    %20 = rocdl.swmmac.f16.16x16x128.fp8.fp8 %arg7, %arg4, %arg8, %arg17 : (vector<8xi32>, vector<16xi32>, vector<8xf16>, i32) -> vector<8xf16>
    %21 = rocdl.swmmac.f16.16x16x128.fp8.bf8 %arg7, %arg4, %arg8, %arg17 : (vector<8xi32>, vector<16xi32>, vector<8xf16>, i32) -> vector<8xf16>
    %22 = rocdl.swmmac.f16.16x16x128.bf8.fp8 %arg7, %arg4, %arg8, %arg17 : (vector<8xi32>, vector<16xi32>, vector<8xf16>, i32) -> vector<8xf16>
    %23 = rocdl.swmmac.f16.16x16x128.bf8.bf8 %arg7, %arg4, %arg8, %arg17 : (vector<8xi32>, vector<16xi32>, vector<8xf16>, i32) -> vector<8xf16>
    %24 = rocdl.swmmac.i32.16x16x128.iu8 %arg7, %arg4, %arg7, %arg17 : (vector<8xi32>, vector<16xi32>, vector<8xi32>, i32) -> vector<8xi32>
    %25 = rocdl.swmmac.f32.16x16x32.f16 %arg12, %arg8, %arg11, %arg17 : (vector<4xf16>, vector<8xf16>, vector<4xf32>, i32) -> vector<4xf32>
    %26 = rocdl.swmmac.f32.16x16x32.bf16 %arg14, %arg10, %arg11, %arg17 : (vector<4xi16>, vector<8xi16>, vector<4xf32>, i32) -> vector<4xf32>
    %27 = rocdl.swmmac.f16.16x16x32.f16 %arg12, %arg8, %arg12, %arg17 : (vector<4xf16>, vector<8xf16>, vector<4xf16>, i32) -> vector<4xf16>
    %28 = rocdl.swmmac.bf16.16x16x32.bf16 %arg14, %arg10, %arg14, %arg17 : (vector<4xi16>, vector<8xi16>, vector<4xi16>, i32) -> vector<4xi16>
    %29 = rocdl.swmmac.i32.16x16x32.iu8 %arg16, %arg15, %arg13, %arg17 : (i32, vector<2xi32>, vector<4xi32>, i32) -> vector<4xi32>
    %30 = rocdl.swmmac.i32.16x16x32.iu4 %arg16, %arg16, %arg13, %arg17 : (i32, i32, vector<4xi32>, i32) -> vector<4xi32>
    %31 = rocdl.swmmac.i32.16x16x64.iu4 %arg16, %arg15, %arg13, %arg17 : (i32, vector<2xi32>, vector<4xi32>, i32) -> vector<4xi32>
    %32 = rocdl.swmmac.f32.16x16x32.fp8.fp8 %arg16, %arg15, %arg11, %arg17 : (i32, vector<2xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %33 = rocdl.swmmac.f32.16x16x32.fp8.bf8 %arg16, %arg15, %arg11, %arg17 : (i32, vector<2xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %34 = rocdl.swmmac.f32.16x16x32.bf8.fp8 %arg16, %arg15, %arg11, %arg17 : (i32, vector<2xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %35 = rocdl.swmmac.f32.16x16x32.bf8.bf8 %arg16, %arg15, %arg11, %arg17 : (i32, vector<2xi32>, vector<4xf32>, i32) -> vector<4xf32>
    llvm.return %0 : vector<8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<8xf32> (vector<32xf16>, vector<32xbf16>, vector<16xf16>, vector<16xbf16>, vector<16xi32>, vector<16xi16>, vector<8xf32>, vector<8xi32>, vector<8xf16>, vector<8xbf16>, vector<8xi16>, vector<4xf32>, vector<4xf16>, vector<4xi32>, vector<4xi16>, vector<2xi32>, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.swmmac", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<32xf16>, %arg1: vector<32xbf16>, %arg2: vector<16xf16>, %arg3: vector<16xbf16>, %arg4: vector<16xi32>, %arg5: vector<16xi16>, %arg6: vector<8xf32>, %arg7: vector<8xi32>, %arg8: vector<8xf16>, %arg9: vector<8xbf16>, %arg10: vector<8xi16>, %arg11: vector<4xf32>, %arg12: vector<4xf16>, %arg13: vector<4xi32>, %arg14: vector<4xi16>, %arg15: vector<2xi32>, %arg16: i32, %arg17: i32):
    %0 = "rocdl.swmmac.f32.16x16x32.f16"(%arg8, %arg2, %arg6, %arg17) : (vector<8xf16>, vector<16xf16>, vector<8xf32>, i32) -> vector<8xf32>
    %1 = "rocdl.swmmac.f32.16x16x32.bf16"(%arg10, %arg5, %arg6, %arg17) : (vector<8xi16>, vector<16xi16>, vector<8xf32>, i32) -> vector<8xf32>
    %2 = "rocdl.swmmac.f16.16x16x32.f16"(%arg8, %arg2, %arg8, %arg17) : (vector<8xf16>, vector<16xf16>, vector<8xf16>, i32) -> vector<8xf16>
    %3 = "rocdl.swmmac.bf16.16x16x32.bf16"(%arg10, %arg5, %arg10, %arg17) : (vector<8xi16>, vector<16xi16>, vector<8xi16>, i32) -> vector<8xi16>
    %4 = "rocdl.swmmac.i32.16x16x32.iu8"(%arg15, %arg13, %arg7, %arg17) <{clamp = false, signA = false, signB = false}> : (vector<2xi32>, vector<4xi32>, vector<8xi32>, i32) -> vector<8xi32>
    %5 = "rocdl.swmmac.i32.16x16x32.iu4"(%arg16, %arg15, %arg7, %arg17) <{clamp = false, signA = false, signB = false}> : (i32, vector<2xi32>, vector<8xi32>, i32) -> vector<8xi32>
    %6 = "rocdl.swmmac.i32.16x16x64.iu4"(%arg15, %arg13, %arg7, %arg17) <{clamp = false, signA = false, signB = false}> : (vector<2xi32>, vector<4xi32>, vector<8xi32>, i32) -> vector<8xi32>
    %7 = "rocdl.swmmac.f32.16x16x32.fp8.fp8"(%arg15, %arg13, %arg6, %arg17) : (vector<2xi32>, vector<4xi32>, vector<8xf32>, i32) -> vector<8xf32>
    %8 = "rocdl.swmmac.f32.16x16x32.fp8.bf8"(%arg15, %arg13, %arg6, %arg17) : (vector<2xi32>, vector<4xi32>, vector<8xf32>, i32) -> vector<8xf32>
    %9 = "rocdl.swmmac.f32.16x16x32.bf8.fp8"(%arg15, %arg13, %arg6, %arg17) : (vector<2xi32>, vector<4xi32>, vector<8xf32>, i32) -> vector<8xf32>
    %10 = "rocdl.swmmac.f32.16x16x32.bf8.bf8"(%arg15, %arg13, %arg6, %arg17) : (vector<2xi32>, vector<4xi32>, vector<8xf32>, i32) -> vector<8xf32>
    %11 = "rocdl.swmmac.f32.16x16x64.f16"(%arg2, %arg0, %arg6, %arg17) <{reuseA = false, reuseB = false, signA = false, signB = false}> : (vector<16xf16>, vector<32xf16>, vector<8xf32>, i32) -> vector<8xf32>
    %12 = "rocdl.swmmac.f32.16x16x64.bf16"(%arg3, %arg1, %arg6, %arg17) <{reuseA = false, reuseB = false, signA = false, signB = false}> : (vector<16xbf16>, vector<32xbf16>, vector<8xf32>, i32) -> vector<8xf32>
    %13 = "rocdl.swmmac.f16.16x16x64.f16"(%arg2, %arg0, %arg8, %arg17) <{reuseA = false, reuseB = false, signA = false, signB = false}> : (vector<16xf16>, vector<32xf16>, vector<8xf16>, i32) -> vector<8xf16>
    %14 = "rocdl.swmmac.bf16.16x16x64.bf16"(%arg3, %arg1, %arg9, %arg17) <{reuseA = false, reuseB = false, signA = false, signB = false}> : (vector<16xbf16>, vector<32xbf16>, vector<8xbf16>, i32) -> vector<8xbf16>
    %15 = "rocdl.swmmac.bf16f32.16x16x64.bf16"(%arg3, %arg1, %arg9, %arg17) <{reuseA = false, reuseB = false, signA = false, signB = false}> : (vector<16xbf16>, vector<32xbf16>, vector<8xbf16>, i32) -> vector<8xbf16>
    %16 = "rocdl.swmmac.f32.16x16x128.fp8.fp8"(%arg7, %arg4, %arg6, %arg17) <{reuseA = false, reuseB = false}> : (vector<8xi32>, vector<16xi32>, vector<8xf32>, i32) -> vector<8xf32>
    %17 = "rocdl.swmmac.f32.16x16x128.fp8.bf8"(%arg7, %arg4, %arg6, %arg17) <{reuseA = false, reuseB = false}> : (vector<8xi32>, vector<16xi32>, vector<8xf32>, i32) -> vector<8xf32>
    %18 = "rocdl.swmmac.f32.16x16x128.bf8.fp8"(%arg7, %arg4, %arg6, %arg17) <{reuseA = false, reuseB = false}> : (vector<8xi32>, vector<16xi32>, vector<8xf32>, i32) -> vector<8xf32>
    %19 = "rocdl.swmmac.f32.16x16x128.bf8.bf8"(%arg7, %arg4, %arg6, %arg17) <{reuseA = false, reuseB = false}> : (vector<8xi32>, vector<16xi32>, vector<8xf32>, i32) -> vector<8xf32>
    %20 = "rocdl.swmmac.f16.16x16x128.fp8.fp8"(%arg7, %arg4, %arg8, %arg17) <{reuseA = false, reuseB = false}> : (vector<8xi32>, vector<16xi32>, vector<8xf16>, i32) -> vector<8xf16>
    %21 = "rocdl.swmmac.f16.16x16x128.fp8.bf8"(%arg7, %arg4, %arg8, %arg17) <{reuseA = false, reuseB = false}> : (vector<8xi32>, vector<16xi32>, vector<8xf16>, i32) -> vector<8xf16>
    %22 = "rocdl.swmmac.f16.16x16x128.bf8.fp8"(%arg7, %arg4, %arg8, %arg17) <{reuseA = false, reuseB = false}> : (vector<8xi32>, vector<16xi32>, vector<8xf16>, i32) -> vector<8xf16>
    %23 = "rocdl.swmmac.f16.16x16x128.bf8.bf8"(%arg7, %arg4, %arg8, %arg17) <{reuseA = false, reuseB = false}> : (vector<8xi32>, vector<16xi32>, vector<8xf16>, i32) -> vector<8xf16>
    %24 = "rocdl.swmmac.i32.16x16x128.iu8"(%arg7, %arg4, %arg7, %arg17) <{clamp = false, reuseA = false, reuseB = false, signA = false, signB = false}> : (vector<8xi32>, vector<16xi32>, vector<8xi32>, i32) -> vector<8xi32>
    %25 = "rocdl.swmmac.f32.16x16x32.f16"(%arg12, %arg8, %arg11, %arg17) : (vector<4xf16>, vector<8xf16>, vector<4xf32>, i32) -> vector<4xf32>
    %26 = "rocdl.swmmac.f32.16x16x32.bf16"(%arg14, %arg10, %arg11, %arg17) : (vector<4xi16>, vector<8xi16>, vector<4xf32>, i32) -> vector<4xf32>
    %27 = "rocdl.swmmac.f16.16x16x32.f16"(%arg12, %arg8, %arg12, %arg17) : (vector<4xf16>, vector<8xf16>, vector<4xf16>, i32) -> vector<4xf16>
    %28 = "rocdl.swmmac.bf16.16x16x32.bf16"(%arg14, %arg10, %arg14, %arg17) : (vector<4xi16>, vector<8xi16>, vector<4xi16>, i32) -> vector<4xi16>
    %29 = "rocdl.swmmac.i32.16x16x32.iu8"(%arg16, %arg15, %arg13, %arg17) <{clamp = false, signA = false, signB = false}> : (i32, vector<2xi32>, vector<4xi32>, i32) -> vector<4xi32>
    %30 = "rocdl.swmmac.i32.16x16x32.iu4"(%arg16, %arg16, %arg13, %arg17) <{clamp = false, signA = false, signB = false}> : (i32, i32, vector<4xi32>, i32) -> vector<4xi32>
    %31 = "rocdl.swmmac.i32.16x16x64.iu4"(%arg16, %arg15, %arg13, %arg17) <{clamp = false, signA = false, signB = false}> : (i32, vector<2xi32>, vector<4xi32>, i32) -> vector<4xi32>
    %32 = "rocdl.swmmac.f32.16x16x32.fp8.fp8"(%arg16, %arg15, %arg11, %arg17) : (i32, vector<2xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %33 = "rocdl.swmmac.f32.16x16x32.fp8.bf8"(%arg16, %arg15, %arg11, %arg17) : (i32, vector<2xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %34 = "rocdl.swmmac.f32.16x16x32.bf8.fp8"(%arg16, %arg15, %arg11, %arg17) : (i32, vector<2xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %35 = "rocdl.swmmac.f32.16x16x32.bf8.bf8"(%arg16, %arg15, %arg11, %arg17) : (i32, vector<2xi32>, vector<4xf32>, i32) -> vector<4xf32>
    "llvm.return"(%0) : (vector<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_2 {
            input: r#"llvm.func @rocdl.cvt.scale.pk16(%v3xi32: vector<3xi32>, %scale:i32) {

  %0 =      rocdl.cvt.scale.pk16.f16.fp6 %v3xi32, %scale[0] : vector<16xf16>
  %1 =      rocdl.cvt.scale.pk16.bf16.fp6 %v3xi32, %scale[0] : vector<16xbf16>
  %2 =      rocdl.cvt.scale.pk16.f32.fp6 %v3xi32, %scale[0] : vector<16xf32>

  %3 =      rocdl.cvt.scale.pk16.f16.bf6 %v3xi32, %scale[0] : vector<16xf16>
  %4 =      rocdl.cvt.scale.pk16.bf16.bf6 %v3xi32, %scale[0] : vector<16xbf16>
  %5 =      rocdl.cvt.scale.pk16.f32.bf6 %v3xi32, %scale[0] : vector<16xf32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl.cvt.scale.pk16(%arg0: vector<3xi32>, %arg1: i32) {
    %0 = rocdl.cvt.scale.pk16.f16.fp6 %arg0, %arg1[0] : vector<16xf16>
    %1 = rocdl.cvt.scale.pk16.bf16.fp6 %arg0, %arg1[0] : vector<16xbf16>
    %2 = rocdl.cvt.scale.pk16.f32.fp6 %arg0, %arg1[0] : vector<16xf32>
    %3 = rocdl.cvt.scale.pk16.f16.bf6 %arg0, %arg1[0] : vector<16xf16>
    %4 = rocdl.cvt.scale.pk16.bf16.bf6 %arg0, %arg1[0] : vector<16xbf16>
    %5 = rocdl.cvt.scale.pk16.f32.bf6 %arg0, %arg1[0] : vector<16xf32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<3xi32>, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.cvt.scale.pk16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<3xi32>, %arg1: i32):
    %0 = "rocdl.cvt.scale.pk16.f16.fp6"(%arg0, %arg1) <{scaleSel = 0 : i32}> : (vector<3xi32>, i32) -> vector<16xf16>
    %1 = "rocdl.cvt.scale.pk16.bf16.fp6"(%arg0, %arg1) <{scaleSel = 0 : i32}> : (vector<3xi32>, i32) -> vector<16xbf16>
    %2 = "rocdl.cvt.scale.pk16.f32.fp6"(%arg0, %arg1) <{scaleSel = 0 : i32}> : (vector<3xi32>, i32) -> vector<16xf32>
    %3 = "rocdl.cvt.scale.pk16.f16.bf6"(%arg0, %arg1) <{scaleSel = 0 : i32}> : (vector<3xi32>, i32) -> vector<16xf16>
    %4 = "rocdl.cvt.scale.pk16.bf16.bf6"(%arg0, %arg1) <{scaleSel = 0 : i32}> : (vector<3xi32>, i32) -> vector<16xbf16>
    %5 = "rocdl.cvt.scale.pk16.f32.bf6"(%arg0, %arg1) <{scaleSel = 0 : i32}> : (vector<3xi32>, i32) -> vector<16xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_3 {
            input: r#"llvm.func @rocdl.cvt.scalef32.pk16(%v16xf32: vector<16xf32>,
                                  %v16xf16: vector<16xf16>,
                                  %v16xbf16: vector<16xbf16>,
                                  %scale: f32) {

  %0 =      rocdl.cvt.scalef32.pk16.fp6.f16 %v16xf16, %scale : vector<3xi32>
  %1 =      rocdl.cvt.scalef32.pk16.fp6.bf16 %v16xbf16, %scale : vector<3xi32>
  %2 =      rocdl.cvt.scalef32.pk16.fp6.f32 %v16xf32, %scale : vector<3xi32>

  %3 =      rocdl.cvt.scalef32.pk16.bf6.f16 %v16xf16, %scale : vector<3xi32>
  %4 =      rocdl.cvt.scalef32.pk16.bf6.bf16 %v16xbf16, %scale : vector<3xi32>
  %5 =      rocdl.cvt.scalef32.pk16.bf6.f32 %v16xf32, %scale : vector<3xi32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl.cvt.scalef32.pk16(%arg0: vector<16xf32>, %arg1: vector<16xf16>, %arg2: vector<16xbf16>, %arg3: f32) {
    %0 = rocdl.cvt.scalef32.pk16.fp6.f16 %arg1, %arg3 : vector<3xi32>
    %1 = rocdl.cvt.scalef32.pk16.fp6.bf16 %arg2, %arg3 : vector<3xi32>
    %2 = rocdl.cvt.scalef32.pk16.fp6.f32 %arg0, %arg3 : vector<3xi32>
    %3 = rocdl.cvt.scalef32.pk16.bf6.f16 %arg1, %arg3 : vector<3xi32>
    %4 = rocdl.cvt.scalef32.pk16.bf6.bf16 %arg2, %arg3 : vector<3xi32>
    %5 = rocdl.cvt.scalef32.pk16.bf6.f32 %arg0, %arg3 : vector<3xi32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<16xf32>, vector<16xf16>, vector<16xbf16>, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.cvt.scalef32.pk16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<16xf32>, %arg1: vector<16xf16>, %arg2: vector<16xbf16>, %arg3: f32):
    %0 = "rocdl.cvt.scalef32.pk16.fp6.f16"(%arg1, %arg3) : (vector<16xf16>, f32) -> vector<3xi32>
    %1 = "rocdl.cvt.scalef32.pk16.fp6.bf16"(%arg2, %arg3) : (vector<16xbf16>, f32) -> vector<3xi32>
    %2 = "rocdl.cvt.scalef32.pk16.fp6.f32"(%arg0, %arg3) : (vector<16xf32>, f32) -> vector<3xi32>
    %3 = "rocdl.cvt.scalef32.pk16.bf6.f16"(%arg1, %arg3) : (vector<16xf16>, f32) -> vector<3xi32>
    %4 = "rocdl.cvt.scalef32.pk16.bf6.bf16"(%arg2, %arg3) : (vector<16xbf16>, f32) -> vector<3xi32>
    %5 = "rocdl.cvt.scalef32.pk16.bf6.f32"(%arg0, %arg3) : (vector<16xf32>, f32) -> vector<3xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_4 {
            input: r#"llvm.func @rocdl.cvt.scalef32.sr.pk16(%v16xf32: vector<16xf32>,
                                     %v16xf16: vector<16xf16>,
                                     %v16xbf16: vector<16xbf16>,
                                     %seed: i32,
                                     %scale: f32) {

  %0 =      rocdl.cvt.scalef32.sr.pk16.fp6.f16 %v16xf16, %seed, %scale : vector<3xi32>
  %1 =      rocdl.cvt.scalef32.sr.pk16.fp6.bf16 %v16xbf16, %seed, %scale : vector<3xi32>
  %2 =      rocdl.cvt.scalef32.sr.pk16.fp6.f32 %v16xf32, %seed, %scale : vector<3xi32>

  %3 =      rocdl.cvt.scalef32.sr.pk16.bf6.f16 %v16xf16, %seed, %scale : vector<3xi32>
  %4 =      rocdl.cvt.scalef32.sr.pk16.bf6.bf16 %v16xbf16, %seed, %scale : vector<3xi32>
  %5 =      rocdl.cvt.scalef32.sr.pk16.bf6.f32 %v16xf32, %seed, %scale : vector<3xi32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl.cvt.scalef32.sr.pk16(%arg0: vector<16xf32>, %arg1: vector<16xf16>, %arg2: vector<16xbf16>, %arg3: i32, %arg4: f32) {
    %0 = rocdl.cvt.scalef32.sr.pk16.fp6.f16 %arg1, %arg3, %arg4 : vector<3xi32>
    %1 = rocdl.cvt.scalef32.sr.pk16.fp6.bf16 %arg2, %arg3, %arg4 : vector<3xi32>
    %2 = rocdl.cvt.scalef32.sr.pk16.fp6.f32 %arg0, %arg3, %arg4 : vector<3xi32>
    %3 = rocdl.cvt.scalef32.sr.pk16.bf6.f16 %arg1, %arg3, %arg4 : vector<3xi32>
    %4 = rocdl.cvt.scalef32.sr.pk16.bf6.bf16 %arg2, %arg3, %arg4 : vector<3xi32>
    %5 = rocdl.cvt.scalef32.sr.pk16.bf6.f32 %arg0, %arg3, %arg4 : vector<3xi32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<16xf32>, vector<16xf16>, vector<16xbf16>, i32, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.cvt.scalef32.sr.pk16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<16xf32>, %arg1: vector<16xf16>, %arg2: vector<16xbf16>, %arg3: i32, %arg4: f32):
    %0 = "rocdl.cvt.scalef32.sr.pk16.fp6.f16"(%arg1, %arg3, %arg4) : (vector<16xf16>, i32, f32) -> vector<3xi32>
    %1 = "rocdl.cvt.scalef32.sr.pk16.fp6.bf16"(%arg2, %arg3, %arg4) : (vector<16xbf16>, i32, f32) -> vector<3xi32>
    %2 = "rocdl.cvt.scalef32.sr.pk16.fp6.f32"(%arg0, %arg3, %arg4) : (vector<16xf32>, i32, f32) -> vector<3xi32>
    %3 = "rocdl.cvt.scalef32.sr.pk16.bf6.f16"(%arg1, %arg3, %arg4) : (vector<16xf16>, i32, f32) -> vector<3xi32>
    %4 = "rocdl.cvt.scalef32.sr.pk16.bf6.bf16"(%arg2, %arg3, %arg4) : (vector<16xbf16>, i32, f32) -> vector<3xi32>
    %5 = "rocdl.cvt.scalef32.sr.pk16.bf6.f32"(%arg0, %arg3, %arg4) : (vector<16xf32>, i32, f32) -> vector<3xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_5 {
            input: r#"llvm.func @rocdl_dot_sdot_udot_family(%v2i16: vector<2xi16>, %i32: i32) -> i32 {
  %r0 = rocdl.sdot2 %v2i16, %v2i16, %i32 : (vector<2xi16>, vector<2xi16>, i32) -> i32
  %r0c = rocdl.sdot2 %v2i16, %v2i16, %i32 {clamp = true} : (vector<2xi16>, vector<2xi16>, i32) -> i32

  %r1 = rocdl.udot2 %v2i16, %v2i16, %i32 : (vector<2xi16>, vector<2xi16>, i32) -> i32
  %r1c = rocdl.udot2 %v2i16, %v2i16, %i32 {clamp = true} : (vector<2xi16>, vector<2xi16>, i32) -> i32

  %r2 = rocdl.sdot4 %i32, %i32, %i32 : (i32, i32, i32) -> i32
  %r2c = rocdl.sdot4 %i32, %i32, %i32 {clamp = true} : (i32, i32, i32) -> i32

  %r3 = rocdl.udot4 %i32, %i32, %i32 : (i32, i32, i32) -> i32
  %r3c = rocdl.udot4 %i32, %i32, %i32 {clamp = true} : (i32, i32, i32) -> i32

  %r4 = rocdl.sdot8 %i32, %i32, %i32 : (i32, i32, i32) -> i32
  %r4c = rocdl.sdot8 %i32, %i32, %i32 {clamp = true} : (i32, i32, i32) -> i32

  %r5 = rocdl.udot8 %i32, %i32, %i32 : (i32, i32, i32) -> i32
  %r5c = rocdl.udot8 %i32, %i32, %i32 {clamp = true} : (i32, i32, i32) -> i32

  llvm.return %r0 : i32
}
"#,
            custom: r#"module {
  llvm.func @rocdl_dot_sdot_udot_family(%arg0: vector<2xi16>, %arg1: i32) -> i32 {
    %0 = rocdl.sdot2 %arg0, %arg0, %arg1 : (vector<2xi16>, vector<2xi16>, i32) -> i32
    %1 = rocdl.sdot2 %arg0, %arg0, %arg1 {clamp = true} : (vector<2xi16>, vector<2xi16>, i32) -> i32
    %2 = rocdl.udot2 %arg0, %arg0, %arg1 : (vector<2xi16>, vector<2xi16>, i32) -> i32
    %3 = rocdl.udot2 %arg0, %arg0, %arg1 {clamp = true} : (vector<2xi16>, vector<2xi16>, i32) -> i32
    %4 = rocdl.sdot4 %arg1, %arg1, %arg1 : (i32, i32, i32) -> i32
    %5 = rocdl.sdot4 %arg1, %arg1, %arg1 {clamp = true} : (i32, i32, i32) -> i32
    %6 = rocdl.udot4 %arg1, %arg1, %arg1 : (i32, i32, i32) -> i32
    %7 = rocdl.udot4 %arg1, %arg1, %arg1 {clamp = true} : (i32, i32, i32) -> i32
    %8 = rocdl.sdot8 %arg1, %arg1, %arg1 : (i32, i32, i32) -> i32
    %9 = rocdl.sdot8 %arg1, %arg1, %arg1 {clamp = true} : (i32, i32, i32) -> i32
    %10 = rocdl.udot8 %arg1, %arg1, %arg1 : (i32, i32, i32) -> i32
    %11 = rocdl.udot8 %arg1, %arg1, %arg1 {clamp = true} : (i32, i32, i32) -> i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (vector<2xi16>, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_dot_sdot_udot_family", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xi16>, %arg1: i32):
    %0 = "rocdl.sdot2"(%arg0, %arg0, %arg1) <{clamp = false}> : (vector<2xi16>, vector<2xi16>, i32) -> i32
    %1 = "rocdl.sdot2"(%arg0, %arg0, %arg1) <{clamp = true}> : (vector<2xi16>, vector<2xi16>, i32) -> i32
    %2 = "rocdl.udot2"(%arg0, %arg0, %arg1) <{clamp = false}> : (vector<2xi16>, vector<2xi16>, i32) -> i32
    %3 = "rocdl.udot2"(%arg0, %arg0, %arg1) <{clamp = true}> : (vector<2xi16>, vector<2xi16>, i32) -> i32
    %4 = "rocdl.sdot4"(%arg1, %arg1, %arg1) <{clamp = false}> : (i32, i32, i32) -> i32
    %5 = "rocdl.sdot4"(%arg1, %arg1, %arg1) <{clamp = true}> : (i32, i32, i32) -> i32
    %6 = "rocdl.udot4"(%arg1, %arg1, %arg1) <{clamp = false}> : (i32, i32, i32) -> i32
    %7 = "rocdl.udot4"(%arg1, %arg1, %arg1) <{clamp = true}> : (i32, i32, i32) -> i32
    %8 = "rocdl.sdot8"(%arg1, %arg1, %arg1) <{clamp = false}> : (i32, i32, i32) -> i32
    %9 = "rocdl.sdot8"(%arg1, %arg1, %arg1) <{clamp = true}> : (i32, i32, i32) -> i32
    %10 = "rocdl.udot8"(%arg1, %arg1, %arg1) <{clamp = false}> : (i32, i32, i32) -> i32
    %11 = "rocdl.udot8"(%arg1, %arg1, %arg1) <{clamp = true}> : (i32, i32, i32) -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_6 {
            input: r#"llvm.func @rocdl_dot_fp8_family(%i32: i32, %f32: f32) -> f32 {
  %r0 = rocdl.dot4.f32.fp8.fp8 %i32, %i32, %f32 : (i32, i32, f32) -> f32
  %r1 = rocdl.dot4.f32.fp8.bf8 %i32, %i32, %f32 : (i32, i32, f32) -> f32
  %r2 = rocdl.dot4.f32.bf8.fp8 %i32, %i32, %f32 : (i32, i32, f32) -> f32
  %r3 = rocdl.dot4.f32.bf8.bf8 %i32, %i32, %f32 : (i32, i32, f32) -> f32

  llvm.return %r0 : f32
}
"#,
            custom: r#"module {
  llvm.func @rocdl_dot_fp8_family(%arg0: i32, %arg1: f32) -> f32 {
    %0 = rocdl.dot4.f32.fp8.fp8 %arg0, %arg0, %arg1 : (i32, i32, f32) -> f32
    %1 = rocdl.dot4.f32.fp8.bf8 %arg0, %arg0, %arg1 : (i32, i32, f32) -> f32
    %2 = rocdl.dot4.f32.bf8.fp8 %arg0, %arg0, %arg1 : (i32, i32, f32) -> f32
    %3 = rocdl.dot4.f32.bf8.bf8 %arg0, %arg0, %arg1 : (i32, i32, f32) -> f32
    llvm.return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (i32, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_dot_fp8_family", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: f32):
    %0 = "rocdl.dot4.f32.fp8.fp8"(%arg0, %arg0, %arg1) : (i32, i32, f32) -> f32
    %1 = "rocdl.dot4.f32.fp8.bf8"(%arg0, %arg0, %arg1) : (i32, i32, f32) -> f32
    %2 = "rocdl.dot4.f32.bf8.fp8"(%arg0, %arg0, %arg1) : (i32, i32, f32) -> f32
    %3 = "rocdl.dot4.f32.bf8.bf8"(%arg0, %arg0, %arg1) : (i32, i32, f32) -> f32
    "llvm.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_7 {
            input: r#"llvm.func @rocdl_dot_fdot2_family(%v2f16: vector<2xf16>, %v2bf16: vector<2xbf16>,
                                  %f16: f16, %bf16: bf16, %f32: f32) -> f32 {
  %r0 = rocdl.fdot2 %v2f16, %v2f16, %f32 : (vector<2xf16>, vector<2xf16>, f32) -> f32
  %r0c = rocdl.fdot2 %v2f16, %v2f16, %f32 {clamp = true} : (vector<2xf16>, vector<2xf16>, f32) -> f32

  %r1 = rocdl.fdot2.f32.bf16 %v2bf16, %v2bf16, %f32 : (vector<2xbf16>, vector<2xbf16>, f32) -> f32
  %r1c = rocdl.fdot2.f32.bf16 %v2bf16, %v2bf16, %f32 {clamp = true} : (vector<2xbf16>, vector<2xbf16>, f32) -> f32

  %r3 = rocdl.fdot2.f16.f16 %v2f16, %v2f16, %f16 : (vector<2xf16>, vector<2xf16>, f16) -> f16

  %r4 = rocdl.fdot2.bf16.bf16 %v2bf16, %v2bf16, %bf16 : (vector<2xbf16>, vector<2xbf16>, bf16) -> bf16

  llvm.return %r0 : f32
}
"#,
            custom: r#"module {
  llvm.func @rocdl_dot_fdot2_family(%arg0: vector<2xf16>, %arg1: vector<2xbf16>, %arg2: f16, %arg3: bf16, %arg4: f32) -> f32 {
    %0 = rocdl.fdot2 %arg0, %arg0, %arg4 : (vector<2xf16>, vector<2xf16>, f32) -> f32
    %1 = rocdl.fdot2 %arg0, %arg0, %arg4 {clamp = true} : (vector<2xf16>, vector<2xf16>, f32) -> f32
    %2 = rocdl.fdot2.f32.bf16 %arg1, %arg1, %arg4 : (vector<2xbf16>, vector<2xbf16>, f32) -> f32
    %3 = rocdl.fdot2.f32.bf16 %arg1, %arg1, %arg4 {clamp = true} : (vector<2xbf16>, vector<2xbf16>, f32) -> f32
    %4 = rocdl.fdot2.f16.f16 %arg0, %arg0, %arg2 : (vector<2xf16>, vector<2xf16>, f16) -> f16
    %5 = rocdl.fdot2.bf16.bf16 %arg1, %arg1, %arg3 : (vector<2xbf16>, vector<2xbf16>, bf16) -> bf16
    llvm.return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (vector<2xf16>, vector<2xbf16>, f16, bf16, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_dot_fdot2_family", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xbf16>, %arg2: f16, %arg3: bf16, %arg4: f32):
    %0 = "rocdl.fdot2"(%arg0, %arg0, %arg4) <{clamp = false}> : (vector<2xf16>, vector<2xf16>, f32) -> f32
    %1 = "rocdl.fdot2"(%arg0, %arg0, %arg4) <{clamp = true}> : (vector<2xf16>, vector<2xf16>, f32) -> f32
    %2 = "rocdl.fdot2.f32.bf16"(%arg1, %arg1, %arg4) <{clamp = false}> : (vector<2xbf16>, vector<2xbf16>, f32) -> f32
    %3 = "rocdl.fdot2.f32.bf16"(%arg1, %arg1, %arg4) <{clamp = true}> : (vector<2xbf16>, vector<2xbf16>, f32) -> f32
    %4 = "rocdl.fdot2.f16.f16"(%arg0, %arg0, %arg2) : (vector<2xf16>, vector<2xf16>, f16) -> f16
    %5 = "rocdl.fdot2.bf16.bf16"(%arg1, %arg1, %arg3) : (vector<2xbf16>, vector<2xbf16>, bf16) -> bf16
    "llvm.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_8 {
            input: r#"llvm.func @rocdl_wmma_scale_ops(%a_f8: vector<8xi32>, %a_f4: vector<4xi32>, %c_f32: vector<4xf32>, %c16_f32: vector<16xf32>,
                                 %scale_i32: i32, %scale_i64: i64) {
  %r0 = rocdl.wmma.scale.f32.16x16x128.f8f6f4 %a_f8, %a_f8, %c_f32, %scale_i32, %scale_i32, fmtA = fp4_e2m1, fmtB = fp4_e2m1, modC = none, scaleAType = row0, fmtScaleA = e8, scaleBType = row0, fmtScaleB = e8 : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  %r1 = rocdl.wmma.scale16.f32.16x16x128.f8f6f4 %a_f8, %a_f8, %c_f32, %scale_i64, %scale_i64, fmtA = fp4_e2m1, fmtB = fp4_e2m1, modC = none, scaleAType = row0, fmtScaleA = e8, scaleBType = row0, fmtScaleB = e8 : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i64, i64) -> vector<4xf32>

  %r2 = rocdl.wmma.scale.f32.32x16x128.f4 %a_f4, %a_f4, %c16_f32, %scale_i32, %scale_i32, modC = none, scaleAType = row0, fmtScaleA = e8, scaleBType = row0, fmtScaleB = e8 : (vector<4xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  %r3 = rocdl.wmma.scale16.f32.32x16x128.f4 %a_f4, %a_f4, %c16_f32, %scale_i64, %scale_i64, modC = none, scaleAType = row0, fmtScaleA = e8, scaleBType = row0, fmtScaleB = e8 : (vector<4xi32>, vector<4xi32>, vector<16xf32>, i64, i64) -> vector<16xf32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl_wmma_scale_ops(%arg0: vector<8xi32>, %arg1: vector<4xi32>, %arg2: vector<4xf32>, %arg3: vector<16xf32>, %arg4: i32, %arg5: i64) {
    %0 = rocdl.wmma.scale.f32.16x16x128.f8f6f4 %arg0, %arg0, %arg2, %arg4, %arg4, fmtA = fp4_e2m1, fmtB = fp4_e2m1, modC = none, scaleAType = row0, fmtScaleA = e8, scaleBType = row0, fmtScaleB = e8 : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %1 = rocdl.wmma.scale16.f32.16x16x128.f8f6f4 %arg0, %arg0, %arg2, %arg5, %arg5, fmtA = fp4_e2m1, fmtB = fp4_e2m1, modC = none, scaleAType = row0, fmtScaleA = e8, scaleBType = row0, fmtScaleB = e8 : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i64, i64) -> vector<4xf32>
    %2 = rocdl.wmma.scale.f32.32x16x128.f4 %arg1, %arg1, %arg3, %arg4, %arg4, modC = none, scaleAType = row0, fmtScaleA = e8, scaleBType = row0, fmtScaleB = e8 : (vector<4xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %3 = rocdl.wmma.scale16.f32.32x16x128.f4 %arg1, %arg1, %arg3, %arg5, %arg5, modC = none, scaleAType = row0, fmtScaleA = e8, scaleBType = row0, fmtScaleB = e8 : (vector<4xi32>, vector<4xi32>, vector<16xf32>, i64, i64) -> vector<16xf32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<8xi32>, vector<4xi32>, vector<4xf32>, vector<16xf32>, i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_wmma_scale_ops", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<8xi32>, %arg1: vector<4xi32>, %arg2: vector<4xf32>, %arg3: vector<16xf32>, %arg4: i32, %arg5: i64):
    %0 = "rocdl.wmma.scale.f32.16x16x128.f8f6f4"(%arg0, %arg0, %arg2, %arg4, %arg4) <{fmtA = #rocdl<matrix_format fp4_e2m1>, fmtB = #rocdl<matrix_format fp4_e2m1>, fmtScaleA = #rocdl<wmma_matrix_scale_format e8>, fmtScaleB = #rocdl<wmma_matrix_scale_format e8>, modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false, scaleAType = #rocdl<wmma_matrix_scale row0>, scaleBType = #rocdl<wmma_matrix_scale row0>}> : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %1 = "rocdl.wmma.scale16.f32.16x16x128.f8f6f4"(%arg0, %arg0, %arg2, %arg5, %arg5) <{fmtA = #rocdl<matrix_format fp4_e2m1>, fmtB = #rocdl<matrix_format fp4_e2m1>, fmtScaleA = #rocdl<wmma_matrix_scale_format e8>, fmtScaleB = #rocdl<wmma_matrix_scale_format e8>, modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false, scaleAType = #rocdl<wmma_matrix_scale row0>, scaleBType = #rocdl<wmma_matrix_scale row0>}> : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i64, i64) -> vector<4xf32>
    %2 = "rocdl.wmma.scale.f32.32x16x128.f4"(%arg1, %arg1, %arg3, %arg4, %arg4) <{fmtScaleA = #rocdl<wmma_matrix_scale_format e8>, fmtScaleB = #rocdl<wmma_matrix_scale_format e8>, modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false, scaleAType = #rocdl<wmma_matrix_scale row0>, scaleBType = #rocdl<wmma_matrix_scale row0>}> : (vector<4xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %3 = "rocdl.wmma.scale16.f32.32x16x128.f4"(%arg1, %arg1, %arg3, %arg5, %arg5) <{fmtScaleA = #rocdl<wmma_matrix_scale_format e8>, fmtScaleB = #rocdl<wmma_matrix_scale_format e8>, modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false, scaleAType = #rocdl<wmma_matrix_scale row0>, scaleBType = #rocdl<wmma_matrix_scale row0>}> : (vector<4xi32>, vector<4xi32>, vector<16xf32>, i64, i64) -> vector<16xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_9 {
            input: r#"llvm.func @rocdl.permlanex16.var(%src : i32) -> i32 {
  %sel = llvm.mlir.constant(-1 : i32) : i32
  %ret = rocdl.permlanex16.var %src, %src, %sel, false, true : (i32, i32, i32) -> i32
  llvm.return %ret : i32
}
"#,
            custom: r#"module {
  llvm.func @rocdl.permlanex16.var(%arg0: i32) -> i32 {
    %0 = llvm.mlir.constant(-1 : i32) : i32
    %1 = rocdl.permlanex16.var %arg0, %arg0, %0, false, true : (i32, i32, i32) -> i32
    llvm.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.permlanex16.var", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.mlir.constant"() <{value = -1 : i32}> : () -> i32
    %1 = "rocdl.permlanex16.var"(%arg0, %arg0, %0) <{boundControl = true, fi = false}> : (i32, i32, i32) -> i32
    "llvm.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_10 {
            input: r#"llvm.func @rocdl.readfirstlane(%src : f32) -> f32 {
  %ret = rocdl.readfirstlane %src : f32
  llvm.return %ret : f32
}

llvm.func @rocdl.readlane(%src : f32) -> f32 {
  %cst0 = llvm.mlir.constant(0 : i32) : i32

  %ret = rocdl.readlane %src, %cst0 : (f32, i32) -> f32
  llvm.return %ret : f32
}
"#,
            custom: r#"module {
  llvm.func @rocdl.readfirstlane(%arg0: f32) -> f32 {
    %0 = rocdl.readfirstlane %arg0 : f32
    llvm.return %0 : f32
  }
  llvm.func @rocdl.readlane(%arg0: f32) -> f32 {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = rocdl.readlane %arg0, %0 : (f32, i32) -> f32
    llvm.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.readfirstlane", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: f32):
    %2 = "rocdl.readfirstlane"(%arg1) : (f32) -> f32
    "llvm.return"(%2) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.readlane", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.readlane"(%arg0, %0) : (f32, i32) -> f32
    "llvm.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_11 {
            input: r#"llvm.func @rocdl.permlane16.swap(%src : i32) -> !llvm.struct<(i32, i32)> {
  %res = rocdl.permlane16.swap %src, %src, 0, -1  : (i32, i32) -> !llvm.struct<(i32, i32)>
  llvm.return %res : !llvm.struct<(i32, i32)>
}

llvm.func @rocdl.permlane32.swap(%src : i32) -> !llvm.struct<(i32, i32)> {
  %res = rocdl.permlane32.swap %src, %src, 0, -1  : (i32, i32) -> !llvm.struct<(i32, i32)>
  llvm.return %res : !llvm.struct<(i32, i32)>
}
"#,
            custom: r#"module {
  llvm.func @rocdl.permlane16.swap(%arg0: i32) -> !llvm.struct<(i32, i32)> {
    %0 = rocdl.permlane16.swap %arg0, %arg0, false, true : (i32, i32) -> <(i32, i32)>
    llvm.return %0 : !llvm.struct<(i32, i32)>
  }
  llvm.func @rocdl.permlane32.swap(%arg0: i32) -> !llvm.struct<(i32, i32)> {
    %0 = rocdl.permlane32.swap %arg0, %arg0, false, true : (i32, i32) -> <(i32, i32)>
    llvm.return %0 : !llvm.struct<(i32, i32)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(i32, i32)> (i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.permlane16.swap", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: i32):
    %1 = "rocdl.permlane16.swap"(%arg1, %arg1) <{boundControl = true, fi = false}> : (i32, i32) -> !llvm.struct<(i32, i32)>
    "llvm.return"(%1) : (!llvm.struct<(i32, i32)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(i32, i32)> (i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.permlane32.swap", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "rocdl.permlane32.swap"(%arg0, %arg0) <{boundControl = true, fi = false}> : (i32, i32) -> !llvm.struct<(i32, i32)>
    "llvm.return"(%0) : (!llvm.struct<(i32, i32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_12 {
            input: r#"llvm.func @rocdl_dot_sudot_family(%i32: i32) -> i32 {
  %r0 = rocdl.sudot4 %i32, %i32, %i32 : (i32, i32, i32) -> i32
  %r0a = rocdl.sudot4 %i32, %i32, %i32 {signA = true, signB = false, clamp = false} : (i32, i32, i32) -> i32
  %r0b = rocdl.sudot4 %i32, %i32, %i32 {signA = false, signB = true, clamp = false} : (i32, i32, i32) -> i32
  %r0c = rocdl.sudot4 %i32, %i32, %i32 {signA = true, signB = true, clamp = true} : (i32, i32, i32) -> i32

  %r1 = rocdl.sudot8 %i32, %i32, %i32 : (i32, i32, i32) -> i32
  %r1a = rocdl.sudot8 %i32, %i32, %i32 {signA = true, signB = false, clamp = false} : (i32, i32, i32) -> i32
  %r1b = rocdl.sudot8 %i32, %i32, %i32 {signA = false, signB = true, clamp = false} : (i32, i32, i32) -> i32
  %r1c = rocdl.sudot8 %i32, %i32, %i32 {signA = true, signB = true, clamp = true} : (i32, i32, i32) -> i32

  llvm.return %r0 : i32
}
"#,
            custom: r#"module {
  llvm.func @rocdl_dot_sudot_family(%arg0: i32) -> i32 {
    %0 = rocdl.sudot4 %arg0, %arg0, %arg0 : (i32, i32, i32) -> i32
    %1 = rocdl.sudot4 %arg0, %arg0, %arg0 {signA = true} : (i32, i32, i32) -> i32
    %2 = rocdl.sudot4 %arg0, %arg0, %arg0 {signB = true} : (i32, i32, i32) -> i32
    %3 = rocdl.sudot4 %arg0, %arg0, %arg0 {clamp = true, signA = true, signB = true} : (i32, i32, i32) -> i32
    %4 = rocdl.sudot8 %arg0, %arg0, %arg0 : (i32, i32, i32) -> i32
    %5 = rocdl.sudot8 %arg0, %arg0, %arg0 {signA = true} : (i32, i32, i32) -> i32
    %6 = rocdl.sudot8 %arg0, %arg0, %arg0 {signB = true} : (i32, i32, i32) -> i32
    %7 = rocdl.sudot8 %arg0, %arg0, %arg0 {clamp = true, signA = true, signB = true} : (i32, i32, i32) -> i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_dot_sudot_family", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "rocdl.sudot4"(%arg0, %arg0, %arg0) <{clamp = false, signA = false, signB = false}> : (i32, i32, i32) -> i32
    %1 = "rocdl.sudot4"(%arg0, %arg0, %arg0) <{clamp = false, signA = true, signB = false}> : (i32, i32, i32) -> i32
    %2 = "rocdl.sudot4"(%arg0, %arg0, %arg0) <{clamp = false, signA = false, signB = true}> : (i32, i32, i32) -> i32
    %3 = "rocdl.sudot4"(%arg0, %arg0, %arg0) <{clamp = true, signA = true, signB = true}> : (i32, i32, i32) -> i32
    %4 = "rocdl.sudot8"(%arg0, %arg0, %arg0) <{clamp = false, signA = false, signB = false}> : (i32, i32, i32) -> i32
    %5 = "rocdl.sudot8"(%arg0, %arg0, %arg0) <{clamp = false, signA = true, signB = false}> : (i32, i32, i32) -> i32
    %6 = "rocdl.sudot8"(%arg0, %arg0, %arg0) <{clamp = false, signA = false, signB = true}> : (i32, i32, i32) -> i32
    %7 = "rocdl.sudot8"(%arg0, %arg0, %arg0) <{clamp = true, signA = true, signB = true}> : (i32, i32, i32) -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_13 {
            input: r#"llvm.func @foreign_op(%g: !llvm.ptr<1>, %l: !llvm.ptr<3>) {
  rocdl.load.to.lds %g, %l, 4, 0, 0 {llvm.mmra = #llvm.mmra_tag<"fake":"example">} : !llvm.ptr<1>
  llvm.return
}
"#,
            custom: r#"#mmra_tag = #llvm.mmra_tag<"fake":"example">
module {
  llvm.func @foreign_op(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>) {
    rocdl.load.to.lds %arg0, %arg1, 4, 0, 0 {llvm.mmra = #mmra_tag} : <1>
    llvm.return
  }
}

"#,
            generic: r#"#mmra_tag = #llvm.mmra_tag<"fake":"example">
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "foreign_op", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>):
    "rocdl.load.to.lds"(%arg0, %arg1) <{aux = 0 : i32, offset = 0 : i32, size = 4 : i32}> {llvm.mmra = #mmra_tag} : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_14 {
            input: r#"llvm.func @rocdl.permlanex16(%src : f32) -> f32 {
  %cst0 = llvm.mlir.constant(-1 : i32) : i32
  %ret = rocdl.permlanex16 %src, %src, %cst0, %cst0, 0, -1 : f32, i32
  llvm.return %ret : f32
}
"#,
            custom: r#"module {
  llvm.func @rocdl.permlanex16(%arg0: f32) -> f32 {
    %0 = llvm.mlir.constant(-1 : i32) : i32
    %1 = rocdl.permlanex16 %arg0, %arg0, %0, %0, false, true : f32, i32
    llvm.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.permlanex16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32):
    %0 = "llvm.mlir.constant"() <{value = -1 : i32}> : () -> i32
    %1 = "rocdl.permlanex16"(%arg0, %arg0, %0, %0) <{boundControl = true, fi = false}> : (f32, f32, i32, i32) -> f32
    "llvm.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_15 {
            input: r#"llvm.func @threadidx() -> i32 {
  %tid = rocdl.workitem.id.x : i32
  llvm.return %tid : i32
}

llvm.func @caller() -> i32 {
  %z = llvm.call @threadidx() : () -> (i32)
  llvm.return %z : i32
}
"#,
            custom: r#"module {
  llvm.func @threadidx() -> i32 {
    %0 = rocdl.workitem.id.x : i32
    llvm.return %0 : i32
  }
  llvm.func @caller() -> i32 {
    %0 = llvm.call @threadidx() : () -> i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "threadidx", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %1 = "rocdl.workitem.id.x"() : () -> i32
    "llvm.return"(%1) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "caller", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @threadidx, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_16 {
            input: r#"llvm.func @rocdl.permlane16.var(%src : i32) -> i32 {
  %sel = llvm.mlir.constant(-1 : i32) : i32
  %ret = rocdl.permlane16.var %src, %src, %sel, false, true : (i32, i32, i32) -> i32
  llvm.return %ret : i32
}
"#,
            custom: r#"module {
  llvm.func @rocdl.permlane16.var(%arg0: i32) -> i32 {
    %0 = llvm.mlir.constant(-1 : i32) : i32
    %1 = rocdl.permlane16.var %arg0, %arg0, %0, false, true : (i32, i32, i32) -> i32
    llvm.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.permlane16.var", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.mlir.constant"() <{value = -1 : i32}> : () -> i32
    %1 = "rocdl.permlane16.var"(%arg0, %arg0, %0) <{boundControl = true, fi = false}> : (i32, i32, i32) -> i32
    "llvm.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_17 {
            input: r#"func.func @rocdl.xdlops(%arg0 : f32, %arg1 : f32,
                   %arg2 : vector<32xf32>, %arg3 : i32,
                   %arg4 : vector<16xf32>, %arg5 : vector<4xf32>,
                   %arg6 : vector<4xf16>, %arg7 : vector<32xi32>,
                   %arg8 : vector<16xi32>, %arg9 : vector<4xi32>,
                   %arg10 : vector<2xi16>, %arg11 : vector<4xi16>,
                   %arg12 : vector<4xf64>, %arg13 : f64,
                   %arg14 : i64, %arg15 : vector<2xf32>,
                   %arg16: vector<8xbf16>, %arg17 : vector<8xf16>) {
  %r0 = rocdl.mfma.f32.32x32x1f32 %arg0, %arg1, %arg2, 0, 0, bcast_first_32 :
                            (f32, f32, vector<32xf32>) -> vector<32xf32>

  %r1 = rocdl.mfma.f32.16x16x1f32 %arg0, %arg1, %arg4, 0, 0, none :
                            (f32, f32, vector<16xf32>) -> vector<16xf32>

  %r2 = rocdl.mfma.f32.4x4x1f32 %arg0, %arg1, %arg5, 0, 0, none :
                            (f32, f32, vector<4xf32>) -> vector<4xf32>

  %r3= rocdl.mfma.f32.32x32x2f32 %arg0, %arg1, %arg4, 0, 0, none :
                            (f32, f32, vector<16xf32>) -> vector<16xf32>

  %r4 = rocdl.mfma.f32.16x16x4f32 %arg0, %arg1, %arg5, 0, 0, none :
                            (f32, f32, vector<4xf32>) -> vector<4xf32>

  %r5 = rocdl.mfma.f32.32x32x4f16 %arg6, %arg6, %arg2, 0, 0, none :
                            (vector<4xf16>, vector<4xf16>, vector<32xf32>) -> vector<32xf32>

  %r6 = rocdl.mfma.f32.16x16x4f16 %arg6, %arg6, %arg4, 0, 0, none :
                            (vector<4xf16>, vector<4xf16>, vector<16xf32>) -> vector<16xf32>

  %r7 = rocdl.mfma.f32.4x4x4f16 %arg6, %arg6, %arg5, 0, 0, none :
                            (vector<4xf16>, vector<4xf16>, vector<4xf32>) -> vector<4xf32>

  %r8 = rocdl.mfma.f32.32x32x8f16 %arg6, %arg6, %arg4, 0, 0, none :
                            (vector<4xf16>, vector<4xf16>, vector<16xf32>) -> vector<16xf32>

  %r9 = rocdl.mfma.f32.16x16x16f16 %arg6, %arg6, %arg5, 0, 0, none :
                            (vector<4xf16>, vector<4xf16>, vector<4xf32>) -> vector<4xf32>

  %r10 = rocdl.mfma.i32.32x32x4i8 %arg3, %arg3, %arg7, 0, 0, none :
                            (i32, i32, vector<32xi32>) -> vector<32xi32>

  %r11 = rocdl.mfma.i32.16x16x4i8 %arg3, %arg3, %arg8, 0, 0, none :
                            (i32, i32, vector<16xi32>) -> vector<16xi32>

  %r12 = rocdl.mfma.i32.4x4x4i8 %arg3, %arg3, %arg9, 0, 0, none :
                            (i32, i32, vector<4xi32>) -> vector<4xi32>

  %r13 = rocdl.mfma.i32.32x32x8i8 %arg3, %arg3, %arg8, 0, 0, none :
                            (i32, i32, vector<16xi32>) -> vector<16xi32>

  %r14 = rocdl.mfma.i32.16x16x16i8 %arg3, %arg3, %arg9, 0, 0, none :
                            (i32, i32, vector<4xi32>) -> vector<4xi32>

  %r15 = rocdl.mfma.f32.32x32x2bf16 %arg10, %arg10, %arg2, 0, 0, none :
                            (vector<2xi16>, vector<2xi16>, vector<32xf32>) -> vector<32xf32>

  %r16 = rocdl.mfma.f32.16x16x2bf16 %arg10, %arg10, %arg4, 0, 0, none :
                            (vector<2xi16>, vector<2xi16>, vector<16xf32>) -> vector<16xf32>

  %r17 = rocdl.mfma.f32.4x4x2bf16 %arg10, %arg10, %arg5, 0, 0, none :
                            (vector<2xi16>, vector<2xi16>, vector<4xf32>) -> vector<4xf32>

  %r18 = rocdl.mfma.f32.32x32x4bf16 %arg10, %arg10, %arg4, 0, 0, none :
                            (vector<2xi16>, vector<2xi16>, vector<16xf32>) -> vector<16xf32>

  %r19 = rocdl.mfma.f32.16x16x8bf16 %arg10, %arg10, %arg5, 0, 0, none :
                            (vector<2xi16>, vector<2xi16>, vector<4xf32>) -> vector<4xf32>


  %r20 = rocdl.mfma.f32.32x32x4bf16.1k %arg11, %arg11, %arg2, 0, 0, none :
                            (vector<4xi16>, vector<4xi16>, vector<32xf32>) -> vector<32xf32>

  %r21 = rocdl.mfma.f32.16x16x4bf16.1k %arg11, %arg11, %arg4, 0, 0, none :
                            (vector<4xi16>, vector<4xi16>, vector<16xf32>) -> vector<16xf32>

  %r22 = rocdl.mfma.f32.4x4x4bf16.1k %arg11, %arg11, %arg5, 0, 0, none :
                            (vector<4xi16>, vector<4xi16>, vector<4xf32>) -> vector<4xf32>

  %r23 = rocdl.mfma.f32.32x32x8bf16.1k %arg11, %arg11, %arg4, 0, 0, none :
                            (vector<4xi16>, vector<4xi16>, vector<16xf32>) -> vector<16xf32>

  %r24 = rocdl.mfma.f32.16x16x16bf16.1k %arg11, %arg11, %arg5, 0, 0, none :
                            (vector<4xi16>, vector<4xi16>, vector<4xf32>) -> vector<4xf32>

  %r25 = rocdl.mfma.f64.16x16x4f64 %arg13, %arg13, %arg12, 0, 0, neg_a|neg_b :
                            (f64, f64, vector<4xf64>) -> vector<4xf64>

  %r26 = rocdl.mfma.f64.4x4x4f64 %arg13, %arg13, %arg13, 0, 0, none :
                            (f64, f64, f64) -> f64

  %r27 = rocdl.mfma.i32.16x16x32.i8 %arg14, %arg14, %arg9, 0, 0, none :
                            (i64, i64, vector<4xi32>) -> vector<4xi32>

  %r28 = rocdl.mfma.i32.32x32x16.i8 %arg14, %arg14, %arg8, 0, 0, none :
                            (i64, i64, vector<16xi32>) -> vector<16xi32>

  %r29 = rocdl.mfma.f32.16x16x8.xf32 %arg15, %arg15, %arg5, 0, 0, none :
                            (vector<2xf32>, vector<2xf32>, vector<4xf32>) -> vector<4xf32>

  %r30 = rocdl.mfma.f32.32x32x4.xf32 %arg15, %arg15, %arg4, 0, 0, none :
                            (vector<2xf32>, vector<2xf32>, vector<16xf32>) -> vector<16xf32>

  %r31 = rocdl.mfma.f32.16x16x32.bf16 %arg16, %arg16, %arg5, 0, 0, none :
                              (vector<8xbf16>, vector<8xbf16>, vector<4xf32>) -> vector<4xf32>

  %r32 = rocdl.mfma.i32.16x16x64.i8 %arg9, %arg9, %arg9, 0, 0, none :
                              (vector<4xi32>, vector<4xi32>, vector<4xi32>) -> vector<4xi32>

  %r33 = rocdl.mfma.f32.16x16x32.f16 %arg17, %arg17, %arg5, 0, 0, none :
                               (vector<8xf16>, vector<8xf16>, vector<4xf32>) -> vector<4xf32>

  %r34 = rocdl.mfma.f32.32x32x16.bf16 %arg16, %arg16, %arg4, 0, 0, none :
                               (vector<8xbf16>, vector<8xbf16>, vector<16xf32>) -> vector<16xf32>

  %r35 = rocdl.mfma.i32.32x32x32.i8 %arg9, %arg9, %arg8, 0, 0, none :
                               (vector<4xi32>, vector<4xi32>, vector<16xi32>) -> vector<16xi32>

  %r36 = rocdl.mfma.f32.32x32x16.f16 %arg17, %arg17, %arg4, 0, 0, none :
                               (vector<8xf16>, vector<8xf16>, vector<16xf32>) -> vector<16xf32>

  llvm.return
}
"#,
            custom: r#"module {
  func.func @rocdl.xdlops(%arg0: f32, %arg1: f32, %arg2: vector<32xf32>, %arg3: i32, %arg4: vector<16xf32>, %arg5: vector<4xf32>, %arg6: vector<4xf16>, %arg7: vector<32xi32>, %arg8: vector<16xi32>, %arg9: vector<4xi32>, %arg10: vector<2xi16>, %arg11: vector<4xi16>, %arg12: vector<4xf64>, %arg13: f64, %arg14: i64, %arg15: vector<2xf32>, %arg16: vector<8xbf16>, %arg17: vector<8xf16>) {
    %0 = rocdl.mfma.f32.32x32x1f32 %arg0, %arg1, %arg2, 0, 0, bcast_first_32 : (f32, f32, vector<32xf32>) -> vector<32xf32>
    %1 = rocdl.mfma.f32.16x16x1f32 %arg0, %arg1, %arg4, 0, 0, none : (f32, f32, vector<16xf32>) -> vector<16xf32>
    %2 = rocdl.mfma.f32.4x4x1f32 %arg0, %arg1, %arg5, 0, 0, none : (f32, f32, vector<4xf32>) -> vector<4xf32>
    %3 = rocdl.mfma.f32.32x32x2f32 %arg0, %arg1, %arg4, 0, 0, none : (f32, f32, vector<16xf32>) -> vector<16xf32>
    %4 = rocdl.mfma.f32.16x16x4f32 %arg0, %arg1, %arg5, 0, 0, none : (f32, f32, vector<4xf32>) -> vector<4xf32>
    %5 = rocdl.mfma.f32.32x32x4f16 %arg6, %arg6, %arg2, 0, 0, none : (vector<4xf16>, vector<4xf16>, vector<32xf32>) -> vector<32xf32>
    %6 = rocdl.mfma.f32.16x16x4f16 %arg6, %arg6, %arg4, 0, 0, none : (vector<4xf16>, vector<4xf16>, vector<16xf32>) -> vector<16xf32>
    %7 = rocdl.mfma.f32.4x4x4f16 %arg6, %arg6, %arg5, 0, 0, none : (vector<4xf16>, vector<4xf16>, vector<4xf32>) -> vector<4xf32>
    %8 = rocdl.mfma.f32.32x32x8f16 %arg6, %arg6, %arg4, 0, 0, none : (vector<4xf16>, vector<4xf16>, vector<16xf32>) -> vector<16xf32>
    %9 = rocdl.mfma.f32.16x16x16f16 %arg6, %arg6, %arg5, 0, 0, none : (vector<4xf16>, vector<4xf16>, vector<4xf32>) -> vector<4xf32>
    %10 = rocdl.mfma.i32.32x32x4i8 %arg3, %arg3, %arg7, 0, 0, none : (i32, i32, vector<32xi32>) -> vector<32xi32>
    %11 = rocdl.mfma.i32.16x16x4i8 %arg3, %arg3, %arg8, 0, 0, none : (i32, i32, vector<16xi32>) -> vector<16xi32>
    %12 = rocdl.mfma.i32.4x4x4i8 %arg3, %arg3, %arg9, 0, 0, none : (i32, i32, vector<4xi32>) -> vector<4xi32>
    %13 = rocdl.mfma.i32.32x32x8i8 %arg3, %arg3, %arg8, 0, 0, none : (i32, i32, vector<16xi32>) -> vector<16xi32>
    %14 = rocdl.mfma.i32.16x16x16i8 %arg3, %arg3, %arg9, 0, 0, none : (i32, i32, vector<4xi32>) -> vector<4xi32>
    %15 = rocdl.mfma.f32.32x32x2bf16 %arg10, %arg10, %arg2, 0, 0, none : (vector<2xi16>, vector<2xi16>, vector<32xf32>) -> vector<32xf32>
    %16 = rocdl.mfma.f32.16x16x2bf16 %arg10, %arg10, %arg4, 0, 0, none : (vector<2xi16>, vector<2xi16>, vector<16xf32>) -> vector<16xf32>
    %17 = rocdl.mfma.f32.4x4x2bf16 %arg10, %arg10, %arg5, 0, 0, none : (vector<2xi16>, vector<2xi16>, vector<4xf32>) -> vector<4xf32>
    %18 = rocdl.mfma.f32.32x32x4bf16 %arg10, %arg10, %arg4, 0, 0, none : (vector<2xi16>, vector<2xi16>, vector<16xf32>) -> vector<16xf32>
    %19 = rocdl.mfma.f32.16x16x8bf16 %arg10, %arg10, %arg5, 0, 0, none : (vector<2xi16>, vector<2xi16>, vector<4xf32>) -> vector<4xf32>
    %20 = rocdl.mfma.f32.32x32x4bf16.1k %arg11, %arg11, %arg2, 0, 0, none : (vector<4xi16>, vector<4xi16>, vector<32xf32>) -> vector<32xf32>
    %21 = rocdl.mfma.f32.16x16x4bf16.1k %arg11, %arg11, %arg4, 0, 0, none : (vector<4xi16>, vector<4xi16>, vector<16xf32>) -> vector<16xf32>
    %22 = rocdl.mfma.f32.4x4x4bf16.1k %arg11, %arg11, %arg5, 0, 0, none : (vector<4xi16>, vector<4xi16>, vector<4xf32>) -> vector<4xf32>
    %23 = rocdl.mfma.f32.32x32x8bf16.1k %arg11, %arg11, %arg4, 0, 0, none : (vector<4xi16>, vector<4xi16>, vector<16xf32>) -> vector<16xf32>
    %24 = rocdl.mfma.f32.16x16x16bf16.1k %arg11, %arg11, %arg5, 0, 0, none : (vector<4xi16>, vector<4xi16>, vector<4xf32>) -> vector<4xf32>
    %25 = rocdl.mfma.f64.16x16x4f64 %arg13, %arg13, %arg12, 0, 0, neg_a|neg_b : (f64, f64, vector<4xf64>) -> vector<4xf64>
    %26 = rocdl.mfma.f64.4x4x4f64 %arg13, %arg13, %arg13, 0, 0, none : (f64, f64, f64) -> f64
    %27 = rocdl.mfma.i32.16x16x32.i8 %arg14, %arg14, %arg9, 0, 0, none : (i64, i64, vector<4xi32>) -> vector<4xi32>
    %28 = rocdl.mfma.i32.32x32x16.i8 %arg14, %arg14, %arg8, 0, 0, none : (i64, i64, vector<16xi32>) -> vector<16xi32>
    %29 = rocdl.mfma.f32.16x16x8.xf32 %arg15, %arg15, %arg5, 0, 0, none : (vector<2xf32>, vector<2xf32>, vector<4xf32>) -> vector<4xf32>
    %30 = rocdl.mfma.f32.32x32x4.xf32 %arg15, %arg15, %arg4, 0, 0, none : (vector<2xf32>, vector<2xf32>, vector<16xf32>) -> vector<16xf32>
    %31 = rocdl.mfma.f32.16x16x32.bf16 %arg16, %arg16, %arg5, 0, 0, none : (vector<8xbf16>, vector<8xbf16>, vector<4xf32>) -> vector<4xf32>
    %32 = rocdl.mfma.i32.16x16x64.i8 %arg9, %arg9, %arg9, 0, 0, none : (vector<4xi32>, vector<4xi32>, vector<4xi32>) -> vector<4xi32>
    %33 = rocdl.mfma.f32.16x16x32.f16 %arg17, %arg17, %arg5, 0, 0, none : (vector<8xf16>, vector<8xf16>, vector<4xf32>) -> vector<4xf32>
    %34 = rocdl.mfma.f32.32x32x16.bf16 %arg16, %arg16, %arg4, 0, 0, none : (vector<8xbf16>, vector<8xbf16>, vector<16xf32>) -> vector<16xf32>
    %35 = rocdl.mfma.i32.32x32x32.i8 %arg9, %arg9, %arg8, 0, 0, none : (vector<4xi32>, vector<4xi32>, vector<16xi32>) -> vector<16xi32>
    %36 = rocdl.mfma.f32.32x32x16.f16 %arg17, %arg17, %arg4, 0, 0, none : (vector<8xf16>, vector<8xf16>, vector<16xf32>) -> vector<16xf32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, vector<32xf32>, i32, vector<16xf32>, vector<4xf32>, vector<4xf16>, vector<32xi32>, vector<16xi32>, vector<4xi32>, vector<2xi16>, vector<4xi16>, vector<4xf64>, f64, i64, vector<2xf32>, vector<8xbf16>, vector<8xf16>) -> (), sym_name = "rocdl.xdlops"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: vector<32xf32>, %arg3: i32, %arg4: vector<16xf32>, %arg5: vector<4xf32>, %arg6: vector<4xf16>, %arg7: vector<32xi32>, %arg8: vector<16xi32>, %arg9: vector<4xi32>, %arg10: vector<2xi16>, %arg11: vector<4xi16>, %arg12: vector<4xf64>, %arg13: f64, %arg14: i64, %arg15: vector<2xf32>, %arg16: vector<8xbf16>, %arg17: vector<8xf16>):
    %0 = "rocdl.mfma.f32.32x32x1f32"(%arg0, %arg1, %arg2) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b bcast_first_32>, cbsz = 0 : i32}> : (f32, f32, vector<32xf32>) -> vector<32xf32>
    %1 = "rocdl.mfma.f32.16x16x1f32"(%arg0, %arg1, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (f32, f32, vector<16xf32>) -> vector<16xf32>
    %2 = "rocdl.mfma.f32.4x4x1f32"(%arg0, %arg1, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (f32, f32, vector<4xf32>) -> vector<4xf32>
    %3 = "rocdl.mfma.f32.32x32x2f32"(%arg0, %arg1, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (f32, f32, vector<16xf32>) -> vector<16xf32>
    %4 = "rocdl.mfma.f32.16x16x4f32"(%arg0, %arg1, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (f32, f32, vector<4xf32>) -> vector<4xf32>
    %5 = "rocdl.mfma.f32.32x32x4f16"(%arg6, %arg6, %arg2) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xf16>, vector<4xf16>, vector<32xf32>) -> vector<32xf32>
    %6 = "rocdl.mfma.f32.16x16x4f16"(%arg6, %arg6, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xf16>, vector<4xf16>, vector<16xf32>) -> vector<16xf32>
    %7 = "rocdl.mfma.f32.4x4x4f16"(%arg6, %arg6, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xf16>, vector<4xf16>, vector<4xf32>) -> vector<4xf32>
    %8 = "rocdl.mfma.f32.32x32x8f16"(%arg6, %arg6, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xf16>, vector<4xf16>, vector<16xf32>) -> vector<16xf32>
    %9 = "rocdl.mfma.f32.16x16x16f16"(%arg6, %arg6, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xf16>, vector<4xf16>, vector<4xf32>) -> vector<4xf32>
    %10 = "rocdl.mfma.i32.32x32x4i8"(%arg3, %arg3, %arg7) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i32, i32, vector<32xi32>) -> vector<32xi32>
    %11 = "rocdl.mfma.i32.16x16x4i8"(%arg3, %arg3, %arg8) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i32, i32, vector<16xi32>) -> vector<16xi32>
    %12 = "rocdl.mfma.i32.4x4x4i8"(%arg3, %arg3, %arg9) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i32, i32, vector<4xi32>) -> vector<4xi32>
    %13 = "rocdl.mfma.i32.32x32x8i8"(%arg3, %arg3, %arg8) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i32, i32, vector<16xi32>) -> vector<16xi32>
    %14 = "rocdl.mfma.i32.16x16x16i8"(%arg3, %arg3, %arg9) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i32, i32, vector<4xi32>) -> vector<4xi32>
    %15 = "rocdl.mfma.f32.32x32x2bf16"(%arg10, %arg10, %arg2) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<2xi16>, vector<2xi16>, vector<32xf32>) -> vector<32xf32>
    %16 = "rocdl.mfma.f32.16x16x2bf16"(%arg10, %arg10, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<2xi16>, vector<2xi16>, vector<16xf32>) -> vector<16xf32>
    %17 = "rocdl.mfma.f32.4x4x2bf16"(%arg10, %arg10, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<2xi16>, vector<2xi16>, vector<4xf32>) -> vector<4xf32>
    %18 = "rocdl.mfma.f32.32x32x4bf16"(%arg10, %arg10, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<2xi16>, vector<2xi16>, vector<16xf32>) -> vector<16xf32>
    %19 = "rocdl.mfma.f32.16x16x8bf16"(%arg10, %arg10, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<2xi16>, vector<2xi16>, vector<4xf32>) -> vector<4xf32>
    %20 = "rocdl.mfma.f32.32x32x4bf16.1k"(%arg11, %arg11, %arg2) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xi16>, vector<4xi16>, vector<32xf32>) -> vector<32xf32>
    %21 = "rocdl.mfma.f32.16x16x4bf16.1k"(%arg11, %arg11, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xi16>, vector<4xi16>, vector<16xf32>) -> vector<16xf32>
    %22 = "rocdl.mfma.f32.4x4x4bf16.1k"(%arg11, %arg11, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xi16>, vector<4xi16>, vector<4xf32>) -> vector<4xf32>
    %23 = "rocdl.mfma.f32.32x32x8bf16.1k"(%arg11, %arg11, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xi16>, vector<4xi16>, vector<16xf32>) -> vector<16xf32>
    %24 = "rocdl.mfma.f32.16x16x16bf16.1k"(%arg11, %arg11, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xi16>, vector<4xi16>, vector<4xf32>) -> vector<4xf32>
    %25 = "rocdl.mfma.f64.16x16x4f64"(%arg13, %arg13, %arg12) <{abid = 0 : i32, blgp = #rocdl<mfma_neg_modifier neg_a|neg_b>, cbsz = 0 : i32}> : (f64, f64, vector<4xf64>) -> vector<4xf64>
    %26 = "rocdl.mfma.f64.4x4x4f64"(%arg13, %arg13, %arg13) <{abid = 0 : i32, blgp = #rocdl<mfma_neg_modifier none>, cbsz = 0 : i32}> : (f64, f64, f64) -> f64
    %27 = "rocdl.mfma.i32.16x16x32.i8"(%arg14, %arg14, %arg9) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i64, i64, vector<4xi32>) -> vector<4xi32>
    %28 = "rocdl.mfma.i32.32x32x16.i8"(%arg14, %arg14, %arg8) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i64, i64, vector<16xi32>) -> vector<16xi32>
    %29 = "rocdl.mfma.f32.16x16x8.xf32"(%arg15, %arg15, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<2xf32>, vector<2xf32>, vector<4xf32>) -> vector<4xf32>
    %30 = "rocdl.mfma.f32.32x32x4.xf32"(%arg15, %arg15, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<2xf32>, vector<2xf32>, vector<16xf32>) -> vector<16xf32>
    %31 = "rocdl.mfma.f32.16x16x32.bf16"(%arg16, %arg16, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<8xbf16>, vector<8xbf16>, vector<4xf32>) -> vector<4xf32>
    %32 = "rocdl.mfma.i32.16x16x64.i8"(%arg9, %arg9, %arg9) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xi32>, vector<4xi32>, vector<4xi32>) -> vector<4xi32>
    %33 = "rocdl.mfma.f32.16x16x32.f16"(%arg17, %arg17, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<8xf16>, vector<8xf16>, vector<4xf32>) -> vector<4xf32>
    %34 = "rocdl.mfma.f32.32x32x16.bf16"(%arg16, %arg16, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<8xbf16>, vector<8xbf16>, vector<16xf32>) -> vector<16xf32>
    %35 = "rocdl.mfma.i32.32x32x32.i8"(%arg9, %arg9, %arg8) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xi32>, vector<4xi32>, vector<16xi32>) -> vector<16xi32>
    %36 = "rocdl.mfma.f32.32x32x16.f16"(%arg17, %arg17, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<8xf16>, vector<8xf16>, vector<16xf32>) -> vector<16xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_18 {
            input: r#"llvm.func @rocdl.xdlops(%arg0 : f32, %arg1 : f32,
                   %arg2 : vector<32 x f32>, %arg3: i32,
                   %arg4 : vector<16 x f32>, %arg5 : vector<4xf32>,
                   %arg6 : vector<4xf16>, %arg7 : vector<32 x i32>,
                   %arg8 : vector<16 x i32>, %arg9 : vector<4xi32>,
                   %arg10 : vector<2xi16>, %arg11 : i64,
                   %arg12 : vector<8xbf16>, %arg13 : vector<4xi32>,
                   %arg14 : vector<8xf16>, %arg15 : f64,
                   %arg16 : vector<4xf64>) -> vector<32 x f32> {

  %r0 = rocdl.mfma.f32.32x32x1f32 %arg0, %arg1, %arg2, 0, 0, bcast_first_32 :
                            (f32, f32, vector<32 x f32>) -> vector<32 x f32>

  %r1 = rocdl.mfma.f32.16x16x1f32 %arg0, %arg1, %arg4, 0, 0, none :
                            (f32, f32, vector<16 x f32>) -> vector<16 x f32>

  %r2 = rocdl.mfma.f32.16x16x4f32 %arg0, %arg1, %arg5, 0, 0, none :
                            (f32, f32, vector<4xf32>) -> vector<4xf32>

  %r3 = rocdl.mfma.f32.4x4x1f32 %arg0, %arg1, %arg5, 0, 0, none :
                            (f32, f32, vector<4xf32>) -> vector<4xf32>

  %r4= rocdl.mfma.f32.32x32x2f32 %arg0, %arg1, %arg4, 0, 0, none :
                            (f32, f32, vector<16 x f32>) -> vector<16 x f32>

  %r5 = rocdl.mfma.f32.32x32x4f16 %arg6, %arg6, %arg2, 0, 0, none :
                            (vector<4xf16>, vector<4xf16>, vector<32 x f32>) -> vector<32 x f32>

  %r6 = rocdl.mfma.f32.16x16x4f16 %arg6, %arg6, %arg4, 0, 0, none :
                            (vector<4xf16>, vector<4xf16>, vector<16 x f32>) -> vector<16 x f32>

  %r7 = rocdl.mfma.f32.4x4x4f16 %arg6, %arg6, %arg5, 0, 0, none :
                            (vector<4xf16>, vector<4xf16>, vector<4xf32>) -> vector<4xf32>

  %r8 = rocdl.mfma.f32.32x32x8f16 %arg6, %arg6, %arg4, 0, 0, none :
                            (vector<4xf16>, vector<4xf16>, vector<16 x f32>) -> vector<16 x f32>

  %r9 = rocdl.mfma.f32.16x16x16f16 %arg6, %arg6, %arg5, 0, 0, none :
                            (vector<4xf16>, vector<4xf16>, vector<4xf32>) -> vector<4xf32>

  %r10 = rocdl.mfma.i32.32x32x4i8 %arg3, %arg3, %arg7, 0, 0, none :
                            (i32, i32, vector<32 x i32>) -> vector<32 x i32>

  %r11 = rocdl.mfma.i32.16x16x4i8 %arg3, %arg3, %arg8, 0, 0, none :
                            (i32, i32, vector<16 x i32>) -> vector<16 x i32>

  %r12 = rocdl.mfma.i32.4x4x4i8 %arg3, %arg3, %arg9, 0, 0, none :
                            (i32, i32, vector<4xi32>) -> vector<4xi32>

  %r13 = rocdl.mfma.i32.32x32x8i8 %arg3, %arg3, %arg8, 0, 0, none :
                            (i32, i32, vector<16 x i32>) -> vector<16 x i32>

  %r14 = rocdl.mfma.i32.16x16x16i8 %arg3, %arg3, %arg9, 0, 0, none :
                            (i32, i32, vector<4xi32>) -> vector<4xi32>

  %r15 = rocdl.mfma.f32.32x32x2bf16 %arg10, %arg10, %arg2, 0, 0, none :
                            (vector<2xi16>, vector<2xi16>, vector<32 x f32>) -> vector<32 x f32>

  %r16 = rocdl.mfma.f32.16x16x2bf16 %arg10, %arg10, %arg4, 0, 0, none :
                            (vector<2xi16>, vector<2xi16>, vector<16 x f32>) -> vector<16 x f32>

  %r17 = rocdl.mfma.f32.4x4x2bf16 %arg10, %arg10, %arg5, 0, 0, none :
                            (vector<2xi16>, vector<2xi16>, vector<4xf32>) -> vector<4xf32>

  %r18 = rocdl.mfma.f32.32x32x4bf16 %arg10, %arg10, %arg4, 0, 0, none :
                            (vector<2xi16>, vector<2xi16>, vector<16 x f32>) -> vector<16 x f32>

  %r19 = rocdl.mfma.f32.16x16x8bf16 %arg10, %arg10, %arg5, 0, 0, none :
                            (vector<2xi16>, vector<2xi16>, vector<4xf32>) -> vector<4xf32>

  %r20 = rocdl.mfma.f32.16x16x32.bf8.bf8 %arg11, %arg11, %arg5, 0, 0, none :
                            (i64, i64, vector<4xf32>) -> vector<4xf32>

  %r21 = rocdl.mfma.f32.16x16x32.bf8.fp8 %arg11, %arg11, %arg5, 0, 0, none :
                            (i64, i64, vector<4xf32>) -> vector<4xf32>

  %r22 = rocdl.mfma.f32.16x16x32.fp8.bf8 %arg11, %arg11, %arg5, 0, 0, none :
                            (i64, i64, vector<4xf32>) -> vector<4xf32>

  %r23 = rocdl.mfma.f32.16x16x32.fp8.fp8 %arg11, %arg11, %arg5, 0, 0, none :
                            (i64, i64, vector<4xf32>) -> vector<4xf32>

  %r24 = rocdl.mfma.f32.32x32x16.bf8.bf8 %arg11, %arg11, %arg4, 0, 0, none :
                            (i64, i64, vector<16xf32>) -> vector<16xf32>

  %r25 = rocdl.mfma.f32.32x32x16.bf8.fp8 %arg11, %arg11, %arg4, 0, 0, none :
                            (i64, i64, vector<16xf32>) -> vector<16xf32>

  %r26 = rocdl.mfma.f32.32x32x16.fp8.bf8 %arg11, %arg11, %arg4, 0, 0, none :
                            (i64, i64, vector<16xf32>) -> vector<16xf32>

  %r27 = rocdl.mfma.f32.32x32x16.bf8.bf8 %arg11, %arg11, %arg4, 0, 0, none :
                            (i64, i64, vector<16xf32>) -> vector<16xf32>

  %r28 = rocdl.mfma.f32.16x16x32.bf16 %arg12, %arg12, %arg5, 0, 0, none :
                              (vector<8xbf16>, vector<8xbf16>, vector<4xf32>) -> vector<4xf32>

  %r29 = rocdl.mfma.i32.16x16x64.i8 %arg9, %arg9, %arg9, 0, 0, none :
                              (vector<4xi32>, vector<4xi32>, vector<4xi32>) -> vector<4xi32>

  %r30 = rocdl.mfma.f32.16x16x32.f16 %arg14, %arg14, %arg5, 0, 0, none :
                               (vector<8xf16>, vector<8xf16>, vector<4xf32>) -> vector<4xf32>

  %r31 = rocdl.mfma.f32.32x32x16.bf16 %arg12, %arg12, %arg4, 0, 0, none :
                               (vector<8xbf16>, vector<8xbf16>, vector<16xf32>) -> vector<16xf32>

  %r32 = rocdl.mfma.i32.32x32x32.i8 %arg9, %arg9, %arg8, 0, 0, none :
                               (vector<4xi32>, vector<4xi32>, vector<16xi32>) -> vector<16xi32>

  %r33 = rocdl.mfma.f32.32x32x16.f16 %arg14, %arg14, %arg4, 0, 0, none :
                               (vector<8xf16>, vector<8xf16>, vector<16xf32>) -> vector<16xf32>

  %r34 = rocdl.mfma.f64.16x16x4f64 %arg15, %arg15, %arg16, 0, 0, neg_a|neg_b :
                               (f64, f64, vector<4xf64>) -> vector<4xf64>

  llvm.return %r0 : vector<32 x f32>
}
"#,
            custom: r#"module {
  llvm.func @rocdl.xdlops(%arg0: f32, %arg1: f32, %arg2: vector<32xf32>, %arg3: i32, %arg4: vector<16xf32>, %arg5: vector<4xf32>, %arg6: vector<4xf16>, %arg7: vector<32xi32>, %arg8: vector<16xi32>, %arg9: vector<4xi32>, %arg10: vector<2xi16>, %arg11: i64, %arg12: vector<8xbf16>, %arg13: vector<4xi32>, %arg14: vector<8xf16>, %arg15: f64, %arg16: vector<4xf64>) -> vector<32xf32> {
    %0 = rocdl.mfma.f32.32x32x1f32 %arg0, %arg1, %arg2, 0, 0, bcast_first_32 : (f32, f32, vector<32xf32>) -> vector<32xf32>
    %1 = rocdl.mfma.f32.16x16x1f32 %arg0, %arg1, %arg4, 0, 0, none : (f32, f32, vector<16xf32>) -> vector<16xf32>
    %2 = rocdl.mfma.f32.16x16x4f32 %arg0, %arg1, %arg5, 0, 0, none : (f32, f32, vector<4xf32>) -> vector<4xf32>
    %3 = rocdl.mfma.f32.4x4x1f32 %arg0, %arg1, %arg5, 0, 0, none : (f32, f32, vector<4xf32>) -> vector<4xf32>
    %4 = rocdl.mfma.f32.32x32x2f32 %arg0, %arg1, %arg4, 0, 0, none : (f32, f32, vector<16xf32>) -> vector<16xf32>
    %5 = rocdl.mfma.f32.32x32x4f16 %arg6, %arg6, %arg2, 0, 0, none : (vector<4xf16>, vector<4xf16>, vector<32xf32>) -> vector<32xf32>
    %6 = rocdl.mfma.f32.16x16x4f16 %arg6, %arg6, %arg4, 0, 0, none : (vector<4xf16>, vector<4xf16>, vector<16xf32>) -> vector<16xf32>
    %7 = rocdl.mfma.f32.4x4x4f16 %arg6, %arg6, %arg5, 0, 0, none : (vector<4xf16>, vector<4xf16>, vector<4xf32>) -> vector<4xf32>
    %8 = rocdl.mfma.f32.32x32x8f16 %arg6, %arg6, %arg4, 0, 0, none : (vector<4xf16>, vector<4xf16>, vector<16xf32>) -> vector<16xf32>
    %9 = rocdl.mfma.f32.16x16x16f16 %arg6, %arg6, %arg5, 0, 0, none : (vector<4xf16>, vector<4xf16>, vector<4xf32>) -> vector<4xf32>
    %10 = rocdl.mfma.i32.32x32x4i8 %arg3, %arg3, %arg7, 0, 0, none : (i32, i32, vector<32xi32>) -> vector<32xi32>
    %11 = rocdl.mfma.i32.16x16x4i8 %arg3, %arg3, %arg8, 0, 0, none : (i32, i32, vector<16xi32>) -> vector<16xi32>
    %12 = rocdl.mfma.i32.4x4x4i8 %arg3, %arg3, %arg9, 0, 0, none : (i32, i32, vector<4xi32>) -> vector<4xi32>
    %13 = rocdl.mfma.i32.32x32x8i8 %arg3, %arg3, %arg8, 0, 0, none : (i32, i32, vector<16xi32>) -> vector<16xi32>
    %14 = rocdl.mfma.i32.16x16x16i8 %arg3, %arg3, %arg9, 0, 0, none : (i32, i32, vector<4xi32>) -> vector<4xi32>
    %15 = rocdl.mfma.f32.32x32x2bf16 %arg10, %arg10, %arg2, 0, 0, none : (vector<2xi16>, vector<2xi16>, vector<32xf32>) -> vector<32xf32>
    %16 = rocdl.mfma.f32.16x16x2bf16 %arg10, %arg10, %arg4, 0, 0, none : (vector<2xi16>, vector<2xi16>, vector<16xf32>) -> vector<16xf32>
    %17 = rocdl.mfma.f32.4x4x2bf16 %arg10, %arg10, %arg5, 0, 0, none : (vector<2xi16>, vector<2xi16>, vector<4xf32>) -> vector<4xf32>
    %18 = rocdl.mfma.f32.32x32x4bf16 %arg10, %arg10, %arg4, 0, 0, none : (vector<2xi16>, vector<2xi16>, vector<16xf32>) -> vector<16xf32>
    %19 = rocdl.mfma.f32.16x16x8bf16 %arg10, %arg10, %arg5, 0, 0, none : (vector<2xi16>, vector<2xi16>, vector<4xf32>) -> vector<4xf32>
    %20 = rocdl.mfma.f32.16x16x32.bf8.bf8 %arg11, %arg11, %arg5, 0, 0, none : (i64, i64, vector<4xf32>) -> vector<4xf32>
    %21 = rocdl.mfma.f32.16x16x32.bf8.fp8 %arg11, %arg11, %arg5, 0, 0, none : (i64, i64, vector<4xf32>) -> vector<4xf32>
    %22 = rocdl.mfma.f32.16x16x32.fp8.bf8 %arg11, %arg11, %arg5, 0, 0, none : (i64, i64, vector<4xf32>) -> vector<4xf32>
    %23 = rocdl.mfma.f32.16x16x32.fp8.fp8 %arg11, %arg11, %arg5, 0, 0, none : (i64, i64, vector<4xf32>) -> vector<4xf32>
    %24 = rocdl.mfma.f32.32x32x16.bf8.bf8 %arg11, %arg11, %arg4, 0, 0, none : (i64, i64, vector<16xf32>) -> vector<16xf32>
    %25 = rocdl.mfma.f32.32x32x16.bf8.fp8 %arg11, %arg11, %arg4, 0, 0, none : (i64, i64, vector<16xf32>) -> vector<16xf32>
    %26 = rocdl.mfma.f32.32x32x16.fp8.bf8 %arg11, %arg11, %arg4, 0, 0, none : (i64, i64, vector<16xf32>) -> vector<16xf32>
    %27 = rocdl.mfma.f32.32x32x16.bf8.bf8 %arg11, %arg11, %arg4, 0, 0, none : (i64, i64, vector<16xf32>) -> vector<16xf32>
    %28 = rocdl.mfma.f32.16x16x32.bf16 %arg12, %arg12, %arg5, 0, 0, none : (vector<8xbf16>, vector<8xbf16>, vector<4xf32>) -> vector<4xf32>
    %29 = rocdl.mfma.i32.16x16x64.i8 %arg9, %arg9, %arg9, 0, 0, none : (vector<4xi32>, vector<4xi32>, vector<4xi32>) -> vector<4xi32>
    %30 = rocdl.mfma.f32.16x16x32.f16 %arg14, %arg14, %arg5, 0, 0, none : (vector<8xf16>, vector<8xf16>, vector<4xf32>) -> vector<4xf32>
    %31 = rocdl.mfma.f32.32x32x16.bf16 %arg12, %arg12, %arg4, 0, 0, none : (vector<8xbf16>, vector<8xbf16>, vector<16xf32>) -> vector<16xf32>
    %32 = rocdl.mfma.i32.32x32x32.i8 %arg9, %arg9, %arg8, 0, 0, none : (vector<4xi32>, vector<4xi32>, vector<16xi32>) -> vector<16xi32>
    %33 = rocdl.mfma.f32.32x32x16.f16 %arg14, %arg14, %arg4, 0, 0, none : (vector<8xf16>, vector<8xf16>, vector<16xf32>) -> vector<16xf32>
    %34 = rocdl.mfma.f64.16x16x4f64 %arg15, %arg15, %arg16, 0, 0, neg_a|neg_b : (f64, f64, vector<4xf64>) -> vector<4xf64>
    llvm.return %0 : vector<32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<32xf32> (f32, f32, vector<32xf32>, i32, vector<16xf32>, vector<4xf32>, vector<4xf16>, vector<32xi32>, vector<16xi32>, vector<4xi32>, vector<2xi16>, i64, vector<8xbf16>, vector<4xi32>, vector<8xf16>, f64, vector<4xf64>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.xdlops", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: vector<32xf32>, %arg3: i32, %arg4: vector<16xf32>, %arg5: vector<4xf32>, %arg6: vector<4xf16>, %arg7: vector<32xi32>, %arg8: vector<16xi32>, %arg9: vector<4xi32>, %arg10: vector<2xi16>, %arg11: i64, %arg12: vector<8xbf16>, %arg13: vector<4xi32>, %arg14: vector<8xf16>, %arg15: f64, %arg16: vector<4xf64>):
    %0 = "rocdl.mfma.f32.32x32x1f32"(%arg0, %arg1, %arg2) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b bcast_first_32>, cbsz = 0 : i32}> : (f32, f32, vector<32xf32>) -> vector<32xf32>
    %1 = "rocdl.mfma.f32.16x16x1f32"(%arg0, %arg1, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (f32, f32, vector<16xf32>) -> vector<16xf32>
    %2 = "rocdl.mfma.f32.16x16x4f32"(%arg0, %arg1, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (f32, f32, vector<4xf32>) -> vector<4xf32>
    %3 = "rocdl.mfma.f32.4x4x1f32"(%arg0, %arg1, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (f32, f32, vector<4xf32>) -> vector<4xf32>
    %4 = "rocdl.mfma.f32.32x32x2f32"(%arg0, %arg1, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (f32, f32, vector<16xf32>) -> vector<16xf32>
    %5 = "rocdl.mfma.f32.32x32x4f16"(%arg6, %arg6, %arg2) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xf16>, vector<4xf16>, vector<32xf32>) -> vector<32xf32>
    %6 = "rocdl.mfma.f32.16x16x4f16"(%arg6, %arg6, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xf16>, vector<4xf16>, vector<16xf32>) -> vector<16xf32>
    %7 = "rocdl.mfma.f32.4x4x4f16"(%arg6, %arg6, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xf16>, vector<4xf16>, vector<4xf32>) -> vector<4xf32>
    %8 = "rocdl.mfma.f32.32x32x8f16"(%arg6, %arg6, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xf16>, vector<4xf16>, vector<16xf32>) -> vector<16xf32>
    %9 = "rocdl.mfma.f32.16x16x16f16"(%arg6, %arg6, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xf16>, vector<4xf16>, vector<4xf32>) -> vector<4xf32>
    %10 = "rocdl.mfma.i32.32x32x4i8"(%arg3, %arg3, %arg7) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i32, i32, vector<32xi32>) -> vector<32xi32>
    %11 = "rocdl.mfma.i32.16x16x4i8"(%arg3, %arg3, %arg8) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i32, i32, vector<16xi32>) -> vector<16xi32>
    %12 = "rocdl.mfma.i32.4x4x4i8"(%arg3, %arg3, %arg9) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i32, i32, vector<4xi32>) -> vector<4xi32>
    %13 = "rocdl.mfma.i32.32x32x8i8"(%arg3, %arg3, %arg8) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i32, i32, vector<16xi32>) -> vector<16xi32>
    %14 = "rocdl.mfma.i32.16x16x16i8"(%arg3, %arg3, %arg9) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i32, i32, vector<4xi32>) -> vector<4xi32>
    %15 = "rocdl.mfma.f32.32x32x2bf16"(%arg10, %arg10, %arg2) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<2xi16>, vector<2xi16>, vector<32xf32>) -> vector<32xf32>
    %16 = "rocdl.mfma.f32.16x16x2bf16"(%arg10, %arg10, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<2xi16>, vector<2xi16>, vector<16xf32>) -> vector<16xf32>
    %17 = "rocdl.mfma.f32.4x4x2bf16"(%arg10, %arg10, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<2xi16>, vector<2xi16>, vector<4xf32>) -> vector<4xf32>
    %18 = "rocdl.mfma.f32.32x32x4bf16"(%arg10, %arg10, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<2xi16>, vector<2xi16>, vector<16xf32>) -> vector<16xf32>
    %19 = "rocdl.mfma.f32.16x16x8bf16"(%arg10, %arg10, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<2xi16>, vector<2xi16>, vector<4xf32>) -> vector<4xf32>
    %20 = "rocdl.mfma.f32.16x16x32.bf8.bf8"(%arg11, %arg11, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i64, i64, vector<4xf32>) -> vector<4xf32>
    %21 = "rocdl.mfma.f32.16x16x32.bf8.fp8"(%arg11, %arg11, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i64, i64, vector<4xf32>) -> vector<4xf32>
    %22 = "rocdl.mfma.f32.16x16x32.fp8.bf8"(%arg11, %arg11, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i64, i64, vector<4xf32>) -> vector<4xf32>
    %23 = "rocdl.mfma.f32.16x16x32.fp8.fp8"(%arg11, %arg11, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i64, i64, vector<4xf32>) -> vector<4xf32>
    %24 = "rocdl.mfma.f32.32x32x16.bf8.bf8"(%arg11, %arg11, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i64, i64, vector<16xf32>) -> vector<16xf32>
    %25 = "rocdl.mfma.f32.32x32x16.bf8.fp8"(%arg11, %arg11, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i64, i64, vector<16xf32>) -> vector<16xf32>
    %26 = "rocdl.mfma.f32.32x32x16.fp8.bf8"(%arg11, %arg11, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i64, i64, vector<16xf32>) -> vector<16xf32>
    %27 = "rocdl.mfma.f32.32x32x16.bf8.bf8"(%arg11, %arg11, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i64, i64, vector<16xf32>) -> vector<16xf32>
    %28 = "rocdl.mfma.f32.16x16x32.bf16"(%arg12, %arg12, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<8xbf16>, vector<8xbf16>, vector<4xf32>) -> vector<4xf32>
    %29 = "rocdl.mfma.i32.16x16x64.i8"(%arg9, %arg9, %arg9) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xi32>, vector<4xi32>, vector<4xi32>) -> vector<4xi32>
    %30 = "rocdl.mfma.f32.16x16x32.f16"(%arg14, %arg14, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<8xf16>, vector<8xf16>, vector<4xf32>) -> vector<4xf32>
    %31 = "rocdl.mfma.f32.32x32x16.bf16"(%arg12, %arg12, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<8xbf16>, vector<8xbf16>, vector<16xf32>) -> vector<16xf32>
    %32 = "rocdl.mfma.i32.32x32x32.i8"(%arg9, %arg9, %arg8) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xi32>, vector<4xi32>, vector<16xi32>) -> vector<16xi32>
    %33 = "rocdl.mfma.f32.32x32x16.f16"(%arg14, %arg14, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<8xf16>, vector<8xf16>, vector<16xf32>) -> vector<16xf32>
    %34 = "rocdl.mfma.f64.16x16x4f64"(%arg15, %arg15, %arg16) <{abid = 0 : i32, blgp = #rocdl<mfma_neg_modifier neg_a|neg_b>, cbsz = 0 : i32}> : (f64, f64, vector<4xf64>) -> vector<4xf64>
    "llvm.return"(%0) : (vector<32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_19 {
            input: r#"llvm.func @rocdl.wmma(%arg0 : vector<8xf32>, %arg1 : vector<16 x f16>, %arg2 : vector<16 x i16>, %arg3 : vector<8 x i32>,
                      %arg4 : vector<2xi32>, %arg5 : vector<4xi32>, %arg6 : vector<4xf32>, %arg7 : vector<8xf16>, %arg8 : vector<8xi16>,
                      %arg9 : vector<32xf16>, %arg10 : vector<16xf32>, %arg11 : vector<4xf32>, %arg12 : vector<32xf32>, %arg13 : vector<64xf32>,
                      %arg14 : vector<64xi32>, %arg15 : vector<64xf16>, %arg16 : vector<16xbf16>, %arg17 : vector<32xbf16>) -> vector<8xf32> {

  // ---- Wave32 -----
  // f16 -> f32
  %r0 = rocdl.wmma.f32.16x16x16.f16 %arg1, %arg1, %arg0 : (vector<16xf16>, vector<16xf16>, vector<8xf32>) -> vector<8xf32>

  // bf16 -> f32
  %r1 = rocdl.wmma.f32.16x16x16.bf16 %arg2, %arg2, %arg0 : (vector<16xi16>, vector<16xi16>, vector<8xf32>) -> vector<8xf32>

  // f16 -> f16 (OPSEL = {0,1})
  %r2 = rocdl.wmma.f16.16x16x16.f16 %arg1, %arg1, %arg1 {opsel = false} : (vector<16xf16>, vector<16xf16>, vector<16xf16>) -> vector<16xf16>

  // bf16 -> bf16 (OPSEL = {0,1})
  %r4 = rocdl.wmma.bf16.16x16x16.bf16 %arg2, %arg2, %arg2 {opsel = false} : (vector<16xi16>, vector<16xi16>, vector<16xi16>) -> vector<16xi16>

  // int8 -> int32 (signA = {0,1}, signB = {0,1}, clamp = {0,1})
  %r5 = rocdl.wmma.i32.16x16x16.iu8 %arg5, %arg5, %arg3 {signA = false, signB = false, clamp = false} : (vector<4xi32>, vector<4xi32>, vector<8xi32>) -> vector<8xi32>

  // int4 -> int32 (signA = {0,1}, signB = {0,1}, clamp = {0,1})
  %r6 = rocdl.wmma.i32.16x16x16.iu4 %arg4, %arg4, %arg3 {signA = false, signB = false, clamp = false} : (vector<2xi32>, vector<2xi32>, vector<8xi32>) -> vector<8xi32>

  // int4 -> int32 (signA = {0,1}, signB = {0,1}, clamp = {0,1})
  %r6.gfx12 = rocdl.wmma.i32.16x16x32.iu4 %arg4, %arg4, %arg3 {signA = false, signB = false, clamp = false} : (vector<2xi32>, vector<2xi32>, vector<8xi32>) -> vector<8xi32>

  // Test signA=true, signB=false for iu8
  %r5a = rocdl.wmma.i32.16x16x16.iu8 %arg5, %arg5, %arg3 {signA = true, signB = false, clamp = false} : (vector<4xi32>, vector<4xi32>, vector<8xi32>) -> vector<8xi32>

  // Test signA=false, signB=true for iu8
  %r5b = rocdl.wmma.i32.16x16x16.iu8 %arg5, %arg5, %arg3 {signA = false, signB = true, clamp = false} : (vector<4xi32>, vector<4xi32>, vector<8xi32>) -> vector<8xi32>

  // Test signA=true, signB=true, clamp=true for iu8
  %r5c = rocdl.wmma.i32.16x16x16.iu8 %arg5, %arg5, %arg3 {signA = true, signB = true, clamp = true} : (vector<4xi32>, vector<4xi32>, vector<8xi32>) -> vector<8xi32>

  // Test signA=true, signB=false for iu4
  %r6a = rocdl.wmma.i32.16x16x16.iu4 %arg4, %arg4, %arg3 {signA = true, signB = false, clamp = false} : (vector<2xi32>, vector<2xi32>, vector<8xi32>) -> vector<8xi32>

  // Test signA=false, signB=true, clamp=true for iu4
  %r6b = rocdl.wmma.i32.16x16x16.iu4 %arg4, %arg4, %arg3 {signA = false, signB = true, clamp = true} : (vector<2xi32>, vector<2xi32>, vector<8xi32>) -> vector<8xi32>

  // Test signA=true, signB=true for iu4 gfx12
  %r6c = rocdl.wmma.i32.16x16x32.iu4 %arg4, %arg4, %arg3 {signA = true, signB = true, clamp = false} : (vector<2xi32>, vector<2xi32>, vector<8xi32>) -> vector<8xi32>

  // f32 -> f32
  %r1.gfx1250 = rocdl.wmma.f32.16x16x4.f32 %arg10, %arg10, %arg11, modC = none : (vector<16xf32>, vector<16xf32>, vector<4xf32>) -> vector<4xf32>

  // f16 -> f32
  %r2.gfx1250 = rocdl.wmma.f32.16x16x32.f16 %arg1, %arg1, %arg12, modC = none : (vector<16xf16>, vector<16xf16>, vector<32xf32>) -> vector<32xf32>

  // bf16 -> f32
  %r3.gfx1250 = rocdl.wmma.f32.16x16x32.bf16 %arg16, %arg16, %arg12, modC = none : (vector<16xbf16>, vector<16xbf16>, vector<32xf32>) -> vector<32xf32>

  // f16 -> f16
  %r4.gfx1250 = rocdl.wmma.f16.16x16x32.f16 %arg1, %arg1, %arg9, modC = none : (vector<16xf16>, vector<16xf16>, vector<32xf16>) -> vector<32xf16>

  // bf16 -> bf16
  %r5.gfx1250 = rocdl.wmma.bf16.16x16x32.bf16 %arg16, %arg16, %arg17, modC = none : (vector<16xbf16>, vector<16xbf16>, vector<32xbf16>) -> vector<32xbf16>

  // bf16 -> bf16 / f32
  %r6.gfx1250 = rocdl.wmma.bf16f32.16x16x32.bf16 %arg16, %arg16, %arg12, modC = none : (vector<16xbf16>, vector<16xbf16>, vector<32xf32>) -> vector<32xbf16>

  // f8/bf8 -> f16/f32
  %r7.gfx1250 = rocdl.wmma.f32.16x16x64.fp8_fp8 %arg5, %arg5, %arg13, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>

  %r8.gfx1250 = rocdl.wmma.f32.16x16x64.fp8_bf8 %arg5, %arg5, %arg13, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>

  %r9.gfx1250 = rocdl.wmma.f32.16x16x64.bf8_fp8 %arg5, %arg5, %arg13, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>

  %r10.gfx1250 = rocdl.wmma.f32.16x16x64.bf8_bf8 %arg5, %arg5, %arg13, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>

  %r11.gfx1250 = rocdl.wmma.f16.16x16x64.fp8_fp8 %arg5, %arg5, %arg15, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>

  %r12.gfx1250 = rocdl.wmma.f16.16x16x64.fp8_bf8 %arg5, %arg5, %arg15, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>

  %r13.gfx1250 = rocdl.wmma.f16.16x16x64.bf8_fp8 %arg5, %arg5, %arg15, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>

  %r14.gfx1250 = rocdl.wmma.f16.16x16x64.bf8_bf8 %arg5, %arg5, %arg15, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>

  %r15.gfx1250 = rocdl.wmma.f32.16x16x128.fp8_fp8 %arg5, %arg5, %arg13, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>

  %r16.gfx1250 = rocdl.wmma.f32.16x16x128.fp8_bf8 %arg5, %arg5, %arg13, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>

  %r17.gfx1250 = rocdl.wmma.f32.16x16x128.bf8_fp8 %arg5, %arg5, %arg13, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>

  %r18.gfx1250 = rocdl.wmma.f32.16x16x128.bf8_bf8 %arg5, %arg5, %arg13, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>

  %r19.gfx1250 = rocdl.wmma.f16.16x16x128.fp8_fp8 %arg5, %arg5, %arg15, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>

  %r20.gfx1250 = rocdl.wmma.f16.16x16x128.fp8_bf8 %arg5, %arg5, %arg15, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>

  %r21.gfx1250 = rocdl.wmma.f16.16x16x128.bf8_fp8 %arg5, %arg5, %arg15, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>

  %r22.gfx1250 = rocdl.wmma.f16.16x16x128.bf8_bf8 %arg5, %arg5, %arg15, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>

  // iu8 -> i32
  %r23.gfx1250 = rocdl.wmma.i32.16x16x64.iu8 %arg5, %arg5, %arg14 {signA = false, signB = false, clamp=false} : (vector<4xi32>, vector<4xi32>, vector<64xi32>) -> vector<64xi32>

  // Test signA=true, signB=true for iu8 gfx1250
  %r23a.gfx1250 = rocdl.wmma.i32.16x16x64.iu8 %arg5, %arg5, %arg14 {signA = true, signB = true, clamp=false} : (vector<4xi32>, vector<4xi32>, vector<64xi32>) -> vector<64xi32>

  // Test signA=true, signB=false, reuseA=true, reuseB=true for iu8 gfx1250
  %r23b.gfx1250 = rocdl.wmma.i32.16x16x64.iu8 %arg5, %arg5, %arg14 {signA = true, signB = false, reuseA = true, reuseB = true, clamp=false} : (vector<4xi32>, vector<4xi32>, vector<64xi32>) -> vector<64xi32>

  // Test modC=1 for f32 gfx1250
  %r1a.gfx1250 = rocdl.wmma.f32.16x16x4.f32 %arg10, %arg10, %arg11, modC = neg : (vector<16xf32>, vector<16xf32>, vector<4xf32>) -> vector<4xf32>

  // Test with modC=2 and reuseA=true for f16 gfx1250
  %r2a.gfx1250 = rocdl.wmma.f32.16x16x32.f16 %arg1, %arg1, %arg12, modC = abs {reuseA = true} : (vector<16xf16>, vector<16xf16>, vector<32xf32>) -> vector<32xf32>

  // Test with modC=3 and reuseB=true for bf16 gfx1250
  %r3a.gfx1250 = rocdl.wmma.f32.16x16x32.bf16 %arg16, %arg16, %arg12, modC = neg_abs {reuseB = true} : (vector<16xbf16>, vector<16xbf16>, vector<32xf32>) -> vector<32xf32>

  // ---- Wave64 -----

  // f16 -> f32
  %r7 = rocdl.wmma.f32.16x16x16.f16 %arg1, %arg1, %arg6 : (vector<16xf16>, vector<16xf16>, vector<4xf32>) -> vector<4xf32>

  // bf16 -> f32
  %r8 = rocdl.wmma.f32.16x16x16.bf16 %arg2, %arg2, %arg6 : (vector<16xi16>, vector<16xi16>, vector<4xf32>) -> vector<4xf32>

  // f16 -> f16 (OPSEL = {0,1})
  %r9 = rocdl.wmma.f16.16x16x16.f16 %arg1, %arg1, %arg7 {opsel = false} : (vector<16xf16>, vector<16xf16>, vector<8xf16>) -> vector<8xf16>

  // bf16 -> bf16 (OPSEL = {0,1})
  %r11 = rocdl.wmma.bf16.16x16x16.bf16 %arg2, %arg2, %arg8 {opsel = false} : (vector<16xi16>, vector<16xi16>, vector<8xi16>) -> vector<8xi16>

  // int8 -> int32 (signA = {0,1}, signB = {0,1}, clamp = {0,1})
  %r12 = rocdl.wmma.i32.16x16x16.iu8 %arg5, %arg5, %arg5 {signA = false, signB = false, clamp = true} : (vector<4xi32>, vector<4xi32>, vector<4xi32>) -> vector<4xi32>

  // int4 -> int32 (signA = {0,1}, signB = {0,1}, clamp = {0,1})
  %r13 = rocdl.wmma.i32.16x16x16.iu4 %arg4, %arg4, %arg5 {signA = false, signB = false, clamp = true} : (vector<2xi32>, vector<2xi32>, vector<4xi32>) -> vector<4xi32>

  llvm.return %r0 : vector<8xf32>
}
"#,
            custom: r#"module {
  llvm.func @rocdl.wmma(%arg0: vector<8xf32>, %arg1: vector<16xf16>, %arg2: vector<16xi16>, %arg3: vector<8xi32>, %arg4: vector<2xi32>, %arg5: vector<4xi32>, %arg6: vector<4xf32>, %arg7: vector<8xf16>, %arg8: vector<8xi16>, %arg9: vector<32xf16>, %arg10: vector<16xf32>, %arg11: vector<4xf32>, %arg12: vector<32xf32>, %arg13: vector<64xf32>, %arg14: vector<64xi32>, %arg15: vector<64xf16>, %arg16: vector<16xbf16>, %arg17: vector<32xbf16>) -> vector<8xf32> {
    %0 = rocdl.wmma.f32.16x16x16.f16 %arg1, %arg1, %arg0 : (vector<16xf16>, vector<16xf16>, vector<8xf32>) -> vector<8xf32>
    %1 = rocdl.wmma.f32.16x16x16.bf16 %arg2, %arg2, %arg0 : (vector<16xi16>, vector<16xi16>, vector<8xf32>) -> vector<8xf32>
    %2 = rocdl.wmma.f16.16x16x16.f16 %arg1, %arg1, %arg1 : (vector<16xf16>, vector<16xf16>, vector<16xf16>) -> vector<16xf16>
    %3 = rocdl.wmma.bf16.16x16x16.bf16 %arg2, %arg2, %arg2 : (vector<16xi16>, vector<16xi16>, vector<16xi16>) -> vector<16xi16>
    %4 = rocdl.wmma.i32.16x16x16.iu8 %arg5, %arg5, %arg3 : (vector<4xi32>, vector<4xi32>, vector<8xi32>) -> vector<8xi32>
    %5 = rocdl.wmma.i32.16x16x16.iu4 %arg4, %arg4, %arg3 : (vector<2xi32>, vector<2xi32>, vector<8xi32>) -> vector<8xi32>
    %6 = rocdl.wmma.i32.16x16x32.iu4 %arg4, %arg4, %arg3 : (vector<2xi32>, vector<2xi32>, vector<8xi32>) -> vector<8xi32>
    %7 = rocdl.wmma.i32.16x16x16.iu8 %arg5, %arg5, %arg3 {signA = true} : (vector<4xi32>, vector<4xi32>, vector<8xi32>) -> vector<8xi32>
    %8 = rocdl.wmma.i32.16x16x16.iu8 %arg5, %arg5, %arg3 {signB = true} : (vector<4xi32>, vector<4xi32>, vector<8xi32>) -> vector<8xi32>
    %9 = rocdl.wmma.i32.16x16x16.iu8 %arg5, %arg5, %arg3 {clamp = true, signA = true, signB = true} : (vector<4xi32>, vector<4xi32>, vector<8xi32>) -> vector<8xi32>
    %10 = rocdl.wmma.i32.16x16x16.iu4 %arg4, %arg4, %arg3 {signA = true} : (vector<2xi32>, vector<2xi32>, vector<8xi32>) -> vector<8xi32>
    %11 = rocdl.wmma.i32.16x16x16.iu4 %arg4, %arg4, %arg3 {clamp = true, signB = true} : (vector<2xi32>, vector<2xi32>, vector<8xi32>) -> vector<8xi32>
    %12 = rocdl.wmma.i32.16x16x32.iu4 %arg4, %arg4, %arg3 {signA = true, signB = true} : (vector<2xi32>, vector<2xi32>, vector<8xi32>) -> vector<8xi32>
    %13 = rocdl.wmma.f32.16x16x4.f32 %arg10, %arg10, %arg11, modC = none : (vector<16xf32>, vector<16xf32>, vector<4xf32>) -> vector<4xf32>
    %14 = rocdl.wmma.f32.16x16x32.f16 %arg1, %arg1, %arg12, modC = none : (vector<16xf16>, vector<16xf16>, vector<32xf32>) -> vector<32xf32>
    %15 = rocdl.wmma.f32.16x16x32.bf16 %arg16, %arg16, %arg12, modC = none : (vector<16xbf16>, vector<16xbf16>, vector<32xf32>) -> vector<32xf32>
    %16 = rocdl.wmma.f16.16x16x32.f16 %arg1, %arg1, %arg9, modC = none : (vector<16xf16>, vector<16xf16>, vector<32xf16>) -> vector<32xf16>
    %17 = rocdl.wmma.bf16.16x16x32.bf16 %arg16, %arg16, %arg17, modC = none : (vector<16xbf16>, vector<16xbf16>, vector<32xbf16>) -> vector<32xbf16>
    %18 = rocdl.wmma.bf16f32.16x16x32.bf16 %arg16, %arg16, %arg12, modC = none : (vector<16xbf16>, vector<16xbf16>, vector<32xf32>) -> vector<32xbf16>
    %19 = rocdl.wmma.f32.16x16x64.fp8_fp8 %arg5, %arg5, %arg13, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>
    %20 = rocdl.wmma.f32.16x16x64.fp8_bf8 %arg5, %arg5, %arg13, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>
    %21 = rocdl.wmma.f32.16x16x64.bf8_fp8 %arg5, %arg5, %arg13, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>
    %22 = rocdl.wmma.f32.16x16x64.bf8_bf8 %arg5, %arg5, %arg13, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>
    %23 = rocdl.wmma.f16.16x16x64.fp8_fp8 %arg5, %arg5, %arg15, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>
    %24 = rocdl.wmma.f16.16x16x64.fp8_bf8 %arg5, %arg5, %arg15, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>
    %25 = rocdl.wmma.f16.16x16x64.bf8_fp8 %arg5, %arg5, %arg15, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>
    %26 = rocdl.wmma.f16.16x16x64.bf8_bf8 %arg5, %arg5, %arg15, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>
    %27 = rocdl.wmma.f32.16x16x128.fp8_fp8 %arg5, %arg5, %arg13, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>
    %28 = rocdl.wmma.f32.16x16x128.fp8_bf8 %arg5, %arg5, %arg13, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>
    %29 = rocdl.wmma.f32.16x16x128.bf8_fp8 %arg5, %arg5, %arg13, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>
    %30 = rocdl.wmma.f32.16x16x128.bf8_bf8 %arg5, %arg5, %arg13, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>
    %31 = rocdl.wmma.f16.16x16x128.fp8_fp8 %arg5, %arg5, %arg15, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>
    %32 = rocdl.wmma.f16.16x16x128.fp8_bf8 %arg5, %arg5, %arg15, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>
    %33 = rocdl.wmma.f16.16x16x128.bf8_fp8 %arg5, %arg5, %arg15, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>
    %34 = rocdl.wmma.f16.16x16x128.bf8_bf8 %arg5, %arg5, %arg15, modC = none : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>
    %35 = rocdl.wmma.i32.16x16x64.iu8 %arg5, %arg5, %arg14 : (vector<4xi32>, vector<4xi32>, vector<64xi32>) -> vector<64xi32>
    %36 = rocdl.wmma.i32.16x16x64.iu8 %arg5, %arg5, %arg14 {signA = true, signB = true} : (vector<4xi32>, vector<4xi32>, vector<64xi32>) -> vector<64xi32>
    %37 = rocdl.wmma.i32.16x16x64.iu8 %arg5, %arg5, %arg14 {reuseA = true, reuseB = true, signA = true} : (vector<4xi32>, vector<4xi32>, vector<64xi32>) -> vector<64xi32>
    %38 = rocdl.wmma.f32.16x16x4.f32 %arg10, %arg10, %arg11, modC = neg : (vector<16xf32>, vector<16xf32>, vector<4xf32>) -> vector<4xf32>
    %39 = rocdl.wmma.f32.16x16x32.f16 %arg1, %arg1, %arg12, modC = abs {reuseA = true} : (vector<16xf16>, vector<16xf16>, vector<32xf32>) -> vector<32xf32>
    %40 = rocdl.wmma.f32.16x16x32.bf16 %arg16, %arg16, %arg12, modC = neg_abs {reuseB = true} : (vector<16xbf16>, vector<16xbf16>, vector<32xf32>) -> vector<32xf32>
    %41 = rocdl.wmma.f32.16x16x16.f16 %arg1, %arg1, %arg6 : (vector<16xf16>, vector<16xf16>, vector<4xf32>) -> vector<4xf32>
    %42 = rocdl.wmma.f32.16x16x16.bf16 %arg2, %arg2, %arg6 : (vector<16xi16>, vector<16xi16>, vector<4xf32>) -> vector<4xf32>
    %43 = rocdl.wmma.f16.16x16x16.f16 %arg1, %arg1, %arg7 : (vector<16xf16>, vector<16xf16>, vector<8xf16>) -> vector<8xf16>
    %44 = rocdl.wmma.bf16.16x16x16.bf16 %arg2, %arg2, %arg8 : (vector<16xi16>, vector<16xi16>, vector<8xi16>) -> vector<8xi16>
    %45 = rocdl.wmma.i32.16x16x16.iu8 %arg5, %arg5, %arg5 {clamp = true} : (vector<4xi32>, vector<4xi32>, vector<4xi32>) -> vector<4xi32>
    %46 = rocdl.wmma.i32.16x16x16.iu4 %arg4, %arg4, %arg5 {clamp = true} : (vector<2xi32>, vector<2xi32>, vector<4xi32>) -> vector<4xi32>
    llvm.return %0 : vector<8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<8xf32> (vector<8xf32>, vector<16xf16>, vector<16xi16>, vector<8xi32>, vector<2xi32>, vector<4xi32>, vector<4xf32>, vector<8xf16>, vector<8xi16>, vector<32xf16>, vector<16xf32>, vector<4xf32>, vector<32xf32>, vector<64xf32>, vector<64xi32>, vector<64xf16>, vector<16xbf16>, vector<32xbf16>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.wmma", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<8xf32>, %arg1: vector<16xf16>, %arg2: vector<16xi16>, %arg3: vector<8xi32>, %arg4: vector<2xi32>, %arg5: vector<4xi32>, %arg6: vector<4xf32>, %arg7: vector<8xf16>, %arg8: vector<8xi16>, %arg9: vector<32xf16>, %arg10: vector<16xf32>, %arg11: vector<4xf32>, %arg12: vector<32xf32>, %arg13: vector<64xf32>, %arg14: vector<64xi32>, %arg15: vector<64xf16>, %arg16: vector<16xbf16>, %arg17: vector<32xbf16>):
    %0 = "rocdl.wmma.f32.16x16x16.f16"(%arg1, %arg1, %arg0) : (vector<16xf16>, vector<16xf16>, vector<8xf32>) -> vector<8xf32>
    %1 = "rocdl.wmma.f32.16x16x16.bf16"(%arg2, %arg2, %arg0) : (vector<16xi16>, vector<16xi16>, vector<8xf32>) -> vector<8xf32>
    %2 = "rocdl.wmma.f16.16x16x16.f16"(%arg1, %arg1, %arg1) <{opsel = false}> : (vector<16xf16>, vector<16xf16>, vector<16xf16>) -> vector<16xf16>
    %3 = "rocdl.wmma.bf16.16x16x16.bf16"(%arg2, %arg2, %arg2) <{opsel = false}> : (vector<16xi16>, vector<16xi16>, vector<16xi16>) -> vector<16xi16>
    %4 = "rocdl.wmma.i32.16x16x16.iu8"(%arg5, %arg5, %arg3) <{clamp = false, signA = false, signB = false}> : (vector<4xi32>, vector<4xi32>, vector<8xi32>) -> vector<8xi32>
    %5 = "rocdl.wmma.i32.16x16x16.iu4"(%arg4, %arg4, %arg3) <{clamp = false, signA = false, signB = false}> : (vector<2xi32>, vector<2xi32>, vector<8xi32>) -> vector<8xi32>
    %6 = "rocdl.wmma.i32.16x16x32.iu4"(%arg4, %arg4, %arg3) <{clamp = false, signA = false, signB = false}> : (vector<2xi32>, vector<2xi32>, vector<8xi32>) -> vector<8xi32>
    %7 = "rocdl.wmma.i32.16x16x16.iu8"(%arg5, %arg5, %arg3) <{clamp = false, signA = true, signB = false}> : (vector<4xi32>, vector<4xi32>, vector<8xi32>) -> vector<8xi32>
    %8 = "rocdl.wmma.i32.16x16x16.iu8"(%arg5, %arg5, %arg3) <{clamp = false, signA = false, signB = true}> : (vector<4xi32>, vector<4xi32>, vector<8xi32>) -> vector<8xi32>
    %9 = "rocdl.wmma.i32.16x16x16.iu8"(%arg5, %arg5, %arg3) <{clamp = true, signA = true, signB = true}> : (vector<4xi32>, vector<4xi32>, vector<8xi32>) -> vector<8xi32>
    %10 = "rocdl.wmma.i32.16x16x16.iu4"(%arg4, %arg4, %arg3) <{clamp = false, signA = true, signB = false}> : (vector<2xi32>, vector<2xi32>, vector<8xi32>) -> vector<8xi32>
    %11 = "rocdl.wmma.i32.16x16x16.iu4"(%arg4, %arg4, %arg3) <{clamp = true, signA = false, signB = true}> : (vector<2xi32>, vector<2xi32>, vector<8xi32>) -> vector<8xi32>
    %12 = "rocdl.wmma.i32.16x16x32.iu4"(%arg4, %arg4, %arg3) <{clamp = false, signA = true, signB = true}> : (vector<2xi32>, vector<2xi32>, vector<8xi32>) -> vector<8xi32>
    %13 = "rocdl.wmma.f32.16x16x4.f32"(%arg10, %arg10, %arg11) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<16xf32>, vector<16xf32>, vector<4xf32>) -> vector<4xf32>
    %14 = "rocdl.wmma.f32.16x16x32.f16"(%arg1, %arg1, %arg12) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<16xf16>, vector<16xf16>, vector<32xf32>) -> vector<32xf32>
    %15 = "rocdl.wmma.f32.16x16x32.bf16"(%arg16, %arg16, %arg12) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<16xbf16>, vector<16xbf16>, vector<32xf32>) -> vector<32xf32>
    %16 = "rocdl.wmma.f16.16x16x32.f16"(%arg1, %arg1, %arg9) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<16xf16>, vector<16xf16>, vector<32xf16>) -> vector<32xf16>
    %17 = "rocdl.wmma.bf16.16x16x32.bf16"(%arg16, %arg16, %arg17) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<16xbf16>, vector<16xbf16>, vector<32xbf16>) -> vector<32xbf16>
    %18 = "rocdl.wmma.bf16f32.16x16x32.bf16"(%arg16, %arg16, %arg12) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<16xbf16>, vector<16xbf16>, vector<32xf32>) -> vector<32xbf16>
    %19 = "rocdl.wmma.f32.16x16x64.fp8_fp8"(%arg5, %arg5, %arg13) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>
    %20 = "rocdl.wmma.f32.16x16x64.fp8_bf8"(%arg5, %arg5, %arg13) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>
    %21 = "rocdl.wmma.f32.16x16x64.bf8_fp8"(%arg5, %arg5, %arg13) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>
    %22 = "rocdl.wmma.f32.16x16x64.bf8_bf8"(%arg5, %arg5, %arg13) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>
    %23 = "rocdl.wmma.f16.16x16x64.fp8_fp8"(%arg5, %arg5, %arg15) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>
    %24 = "rocdl.wmma.f16.16x16x64.fp8_bf8"(%arg5, %arg5, %arg15) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>
    %25 = "rocdl.wmma.f16.16x16x64.bf8_fp8"(%arg5, %arg5, %arg15) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>
    %26 = "rocdl.wmma.f16.16x16x64.bf8_bf8"(%arg5, %arg5, %arg15) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>
    %27 = "rocdl.wmma.f32.16x16x128.fp8_fp8"(%arg5, %arg5, %arg13) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>
    %28 = "rocdl.wmma.f32.16x16x128.fp8_bf8"(%arg5, %arg5, %arg13) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>
    %29 = "rocdl.wmma.f32.16x16x128.bf8_fp8"(%arg5, %arg5, %arg13) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>
    %30 = "rocdl.wmma.f32.16x16x128.bf8_bf8"(%arg5, %arg5, %arg13) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xf32>) -> vector<64xf32>
    %31 = "rocdl.wmma.f16.16x16x128.fp8_fp8"(%arg5, %arg5, %arg15) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>
    %32 = "rocdl.wmma.f16.16x16x128.fp8_bf8"(%arg5, %arg5, %arg15) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>
    %33 = "rocdl.wmma.f16.16x16x128.bf8_fp8"(%arg5, %arg5, %arg15) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>
    %34 = "rocdl.wmma.f16.16x16x128.bf8_bf8"(%arg5, %arg5, %arg15) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xf16>) -> vector<64xf16>
    %35 = "rocdl.wmma.i32.16x16x64.iu8"(%arg5, %arg5, %arg14) <{clamp = false, reuseA = false, reuseB = false, signA = false, signB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xi32>) -> vector<64xi32>
    %36 = "rocdl.wmma.i32.16x16x64.iu8"(%arg5, %arg5, %arg14) <{clamp = false, reuseA = false, reuseB = false, signA = true, signB = true}> : (vector<4xi32>, vector<4xi32>, vector<64xi32>) -> vector<64xi32>
    %37 = "rocdl.wmma.i32.16x16x64.iu8"(%arg5, %arg5, %arg14) <{clamp = false, reuseA = true, reuseB = true, signA = true, signB = false}> : (vector<4xi32>, vector<4xi32>, vector<64xi32>) -> vector<64xi32>
    %38 = "rocdl.wmma.f32.16x16x4.f32"(%arg10, %arg10, %arg11) <{modC = #rocdl<wmma_c_modifier neg>, reuseA = false, reuseB = false}> : (vector<16xf32>, vector<16xf32>, vector<4xf32>) -> vector<4xf32>
    %39 = "rocdl.wmma.f32.16x16x32.f16"(%arg1, %arg1, %arg12) <{modC = #rocdl<wmma_c_modifier abs>, reuseA = true, reuseB = false}> : (vector<16xf16>, vector<16xf16>, vector<32xf32>) -> vector<32xf32>
    %40 = "rocdl.wmma.f32.16x16x32.bf16"(%arg16, %arg16, %arg12) <{modC = #rocdl<wmma_c_modifier neg_abs>, reuseA = false, reuseB = true}> : (vector<16xbf16>, vector<16xbf16>, vector<32xf32>) -> vector<32xf32>
    %41 = "rocdl.wmma.f32.16x16x16.f16"(%arg1, %arg1, %arg6) : (vector<16xf16>, vector<16xf16>, vector<4xf32>) -> vector<4xf32>
    %42 = "rocdl.wmma.f32.16x16x16.bf16"(%arg2, %arg2, %arg6) : (vector<16xi16>, vector<16xi16>, vector<4xf32>) -> vector<4xf32>
    %43 = "rocdl.wmma.f16.16x16x16.f16"(%arg1, %arg1, %arg7) <{opsel = false}> : (vector<16xf16>, vector<16xf16>, vector<8xf16>) -> vector<8xf16>
    %44 = "rocdl.wmma.bf16.16x16x16.bf16"(%arg2, %arg2, %arg8) <{opsel = false}> : (vector<16xi16>, vector<16xi16>, vector<8xi16>) -> vector<8xi16>
    %45 = "rocdl.wmma.i32.16x16x16.iu8"(%arg5, %arg5, %arg5) <{clamp = true, signA = false, signB = false}> : (vector<4xi32>, vector<4xi32>, vector<4xi32>) -> vector<4xi32>
    %46 = "rocdl.wmma.i32.16x16x16.iu4"(%arg4, %arg4, %arg5) <{clamp = true, signA = false, signB = false}> : (vector<2xi32>, vector<2xi32>, vector<4xi32>) -> vector<4xi32>
    "llvm.return"(%0) : (vector<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_20 {
            input: r#"llvm.func @rocdl.smfmac(%arg0 : i32,
                   %arg1 : vector<4 x f16>,
                   %arg2 : vector<8 x f16>,
                   %arg3 : vector<4 x f32>,
                   %arg4 : vector<16 x f32>,
                   %arg5 : vector<4 x i16>,
                   %arg6 : vector<8 x i16>,
                   %arg7 : vector<2xi32>,
                   %arg8 : vector<4xi32>,
                   %arg9 : vector<16xi32>,
                   %arg10 : vector<16 x f16>,
                   %arg11 : vector<8 x bf16>,
                   %arg12 : vector<16 x bf16>,
                   %arg13 : vector<8 x i32>) -> vector<4 x f32> {
  %index = llvm.mlir.constant(42 : i32) : i32

  %r0 = rocdl.smfmac.f32.16x16x32.f16 %arg1, %arg2, %arg3, %index, 0, 0 :
                                (vector<4xf16>, vector<8xf16>, vector<4xf32>, i32) -> vector<4xf32>

  %r1 = rocdl.smfmac.f32.32x32x16.f16 %arg1, %arg2, %arg4, %index, 0, 0 :
                                (vector<4xf16>, vector<8xf16>, vector<16xf32>, i32) -> vector<16xf32>

  %r2 = rocdl.smfmac.f32.16x16x32.bf16 %arg5, %arg6, %arg3, %index, 0, 0 :
                                (vector<4xi16>, vector<8xi16>, vector<4xf32>, i32) -> vector<4xf32>

  %r3 = rocdl.smfmac.f32.32x32x16.bf16 %arg5, %arg6, %arg4, %index, 0, 0 :
                                (vector<4xi16>, vector<8xi16>, vector<16xf32>, i32) -> vector<16xf32>

  %r4 = rocdl.smfmac.i32.16x16x64.i8 %arg7, %arg8, %arg8, %index, 0, 0 :
                                (vector<2xi32>, vector<4xi32>, vector<4xi32>, i32) -> vector<4xi32>

  %r5 = rocdl.smfmac.i32.32x32x32.i8 %arg7, %arg8, %arg9, %index, 0, 0 :
                                (vector<2xi32>, vector<4xi32>, vector<16xi32>, i32) -> vector<16xi32>

  %r6 = rocdl.smfmac.f32.16x16x64.bf8.bf8 %arg7, %arg8, %arg3, %index, 0, 0 :
                                (vector<2xi32>, vector<4xi32>, vector<4xf32>, i32) -> vector<4xf32>

  %r7 = rocdl.smfmac.f32.16x16x64.bf8.fp8 %arg7, %arg8, %arg3, %index, 0, 0 :
                                (vector<2xi32>, vector<4xi32>, vector<4xf32>, i32) -> vector<4xf32>

  %r8 = rocdl.smfmac.f32.16x16x64.fp8.bf8 %arg7, %arg8, %arg3, %index, 0, 0 :
                                (vector<2xi32>, vector<4xi32>, vector<4xf32>, i32) -> vector<4xf32>

  %r9 = rocdl.smfmac.f32.16x16x64.fp8.fp8 %arg7, %arg8, %arg3, %index, 0, 0 :
                                (vector<2xi32>, vector<4xi32>, vector<4xf32>, i32) -> vector<4xf32>

  %r10 = rocdl.smfmac.f32.32x32x32.bf8.bf8 %arg7, %arg8, %arg4, %index, 0, 0 :
                                (vector<2xi32>, vector<4xi32>, vector<16xf32>, i32) -> vector<16xf32>

  %r11 = rocdl.smfmac.f32.32x32x32.bf8.fp8 %arg7, %arg8, %arg4, %index, 0, 0 :
                                (vector<2xi32>, vector<4xi32>, vector<16xf32>, i32) -> vector<16xf32>

  %r12 = rocdl.smfmac.f32.32x32x32.fp8.bf8 %arg7, %arg8, %arg4, %index, 0, 0 :
                                (vector<2xi32>, vector<4xi32>, vector<16xf32>, i32) -> vector<16xf32>

  %r13 = rocdl.smfmac.f32.32x32x32.fp8.fp8 %arg7, %arg8, %arg4, %index, 0, 0 :
                                (vector<2xi32>, vector<4xi32>, vector<16xf32>, i32) -> vector<16xf32>

  %r14 = rocdl.smfmac.f32.16x16x64.f16 %arg2, %arg10, %arg3, %index, 0, 0 :
                                (vector<8xf16>, vector<16xf16>, vector<4xf32>, i32) -> vector<4xf32>

  %r15 = rocdl.smfmac.f32.32x32x32.f16 %arg2, %arg10, %arg4, %index, 0, 0 :
                                (vector<8xf16>, vector<16xf16>, vector<16xf32>, i32) -> vector<16xf32>

  %r16 = rocdl.smfmac.f32.16x16x64.bf16 %arg11, %arg12, %arg3, %index, 0, 0 :
                                (vector<8xbf16>, vector<16xbf16>, vector<4xf32>, i32) -> vector<4xf32>

  %r17 = rocdl.smfmac.f32.32x32x32.bf16 %arg11, %arg12, %arg4, %index, 0, 0 :
                                (vector<8xbf16>, vector<16xbf16>, vector<16xf32>, i32) -> vector<16xf32>

  %r18 = rocdl.smfmac.i32.16x16x128.i8 %arg8, %arg13, %arg8, %index, 0, 0 :
                                (vector<4xi32>, vector<8xi32>, vector<4xi32>, i32) -> vector<4xi32>

  %r19 = rocdl.smfmac.f32.16x16x128.bf8.bf8 %arg8, %arg13, %arg3, %index, 0, 0 :
                                (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32) -> vector<4xf32>

  %r20 = rocdl.smfmac.f32.16x16x128.bf8.fp8 %arg8, %arg13, %arg3, %index, 0, 0 :
                                (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32) -> vector<4xf32>

  %r21 = rocdl.smfmac.f32.16x16x128.fp8.bf8 %arg8, %arg13, %arg3, %index, 0, 0 :
                                (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32) -> vector<4xf32>

  %r22 = rocdl.smfmac.f32.16x16x128.fp8.fp8 %arg8, %arg13, %arg3, %index, 0, 0 :
                                (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32) -> vector<4xf32>

  %r23 = rocdl.smfmac.i32.32x32x64.i8 %arg8, %arg13, %arg9, %index, 0, 0 :
                                (vector<4xi32>, vector<8xi32>, vector<16xi32>, i32) -> vector<16xi32>

  %r24 = rocdl.smfmac.f32.32x32x64.bf8.bf8 %arg8, %arg13, %arg4, %index, 0, 0 :
                                (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32) -> vector<16xf32>

  %r25 = rocdl.smfmac.f32.32x32x64.bf8.fp8 %arg8, %arg13, %arg4, %index, 0, 0 :
                                (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32) -> vector<16xf32>

  %r26 = rocdl.smfmac.f32.32x32x64.fp8.bf8 %arg8, %arg13, %arg4, %index, 0, 0 :
                                (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32) -> vector<16xf32>

  %r27 = rocdl.smfmac.f32.32x32x64.fp8.fp8 %arg8, %arg13, %arg4, %index, 0, 0 :
                                (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32) -> vector<16xf32>

  llvm.return %r0 : vector<4 x f32>
}
"#,
            custom: r#"module {
  llvm.func @rocdl.smfmac(%arg0: i32, %arg1: vector<4xf16>, %arg2: vector<8xf16>, %arg3: vector<4xf32>, %arg4: vector<16xf32>, %arg5: vector<4xi16>, %arg6: vector<8xi16>, %arg7: vector<2xi32>, %arg8: vector<4xi32>, %arg9: vector<16xi32>, %arg10: vector<16xf16>, %arg11: vector<8xbf16>, %arg12: vector<16xbf16>, %arg13: vector<8xi32>) -> vector<4xf32> {
    %0 = llvm.mlir.constant(42 : i32) : i32
    %1 = rocdl.smfmac.f32.16x16x32.f16 %arg1, %arg2, %arg3, %0, 0, 0 : (vector<4xf16>, vector<8xf16>, vector<4xf32>, i32) -> vector<4xf32>
    %2 = rocdl.smfmac.f32.32x32x16.f16 %arg1, %arg2, %arg4, %0, 0, 0 : (vector<4xf16>, vector<8xf16>, vector<16xf32>, i32) -> vector<16xf32>
    %3 = rocdl.smfmac.f32.16x16x32.bf16 %arg5, %arg6, %arg3, %0, 0, 0 : (vector<4xi16>, vector<8xi16>, vector<4xf32>, i32) -> vector<4xf32>
    %4 = rocdl.smfmac.f32.32x32x16.bf16 %arg5, %arg6, %arg4, %0, 0, 0 : (vector<4xi16>, vector<8xi16>, vector<16xf32>, i32) -> vector<16xf32>
    %5 = rocdl.smfmac.i32.16x16x64.i8 %arg7, %arg8, %arg8, %0, 0, 0 : (vector<2xi32>, vector<4xi32>, vector<4xi32>, i32) -> vector<4xi32>
    %6 = rocdl.smfmac.i32.32x32x32.i8 %arg7, %arg8, %arg9, %0, 0, 0 : (vector<2xi32>, vector<4xi32>, vector<16xi32>, i32) -> vector<16xi32>
    %7 = rocdl.smfmac.f32.16x16x64.bf8.bf8 %arg7, %arg8, %arg3, %0, 0, 0 : (vector<2xi32>, vector<4xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %8 = rocdl.smfmac.f32.16x16x64.bf8.fp8 %arg7, %arg8, %arg3, %0, 0, 0 : (vector<2xi32>, vector<4xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %9 = rocdl.smfmac.f32.16x16x64.fp8.bf8 %arg7, %arg8, %arg3, %0, 0, 0 : (vector<2xi32>, vector<4xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %10 = rocdl.smfmac.f32.16x16x64.fp8.fp8 %arg7, %arg8, %arg3, %0, 0, 0 : (vector<2xi32>, vector<4xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %11 = rocdl.smfmac.f32.32x32x32.bf8.bf8 %arg7, %arg8, %arg4, %0, 0, 0 : (vector<2xi32>, vector<4xi32>, vector<16xf32>, i32) -> vector<16xf32>
    %12 = rocdl.smfmac.f32.32x32x32.bf8.fp8 %arg7, %arg8, %arg4, %0, 0, 0 : (vector<2xi32>, vector<4xi32>, vector<16xf32>, i32) -> vector<16xf32>
    %13 = rocdl.smfmac.f32.32x32x32.fp8.bf8 %arg7, %arg8, %arg4, %0, 0, 0 : (vector<2xi32>, vector<4xi32>, vector<16xf32>, i32) -> vector<16xf32>
    %14 = rocdl.smfmac.f32.32x32x32.fp8.fp8 %arg7, %arg8, %arg4, %0, 0, 0 : (vector<2xi32>, vector<4xi32>, vector<16xf32>, i32) -> vector<16xf32>
    %15 = rocdl.smfmac.f32.16x16x64.f16 %arg2, %arg10, %arg3, %0, 0, 0 : (vector<8xf16>, vector<16xf16>, vector<4xf32>, i32) -> vector<4xf32>
    %16 = rocdl.smfmac.f32.32x32x32.f16 %arg2, %arg10, %arg4, %0, 0, 0 : (vector<8xf16>, vector<16xf16>, vector<16xf32>, i32) -> vector<16xf32>
    %17 = rocdl.smfmac.f32.16x16x64.bf16 %arg11, %arg12, %arg3, %0, 0, 0 : (vector<8xbf16>, vector<16xbf16>, vector<4xf32>, i32) -> vector<4xf32>
    %18 = rocdl.smfmac.f32.32x32x32.bf16 %arg11, %arg12, %arg4, %0, 0, 0 : (vector<8xbf16>, vector<16xbf16>, vector<16xf32>, i32) -> vector<16xf32>
    %19 = rocdl.smfmac.i32.16x16x128.i8 %arg8, %arg13, %arg8, %0, 0, 0 : (vector<4xi32>, vector<8xi32>, vector<4xi32>, i32) -> vector<4xi32>
    %20 = rocdl.smfmac.f32.16x16x128.bf8.bf8 %arg8, %arg13, %arg3, %0, 0, 0 : (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %21 = rocdl.smfmac.f32.16x16x128.bf8.fp8 %arg8, %arg13, %arg3, %0, 0, 0 : (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %22 = rocdl.smfmac.f32.16x16x128.fp8.bf8 %arg8, %arg13, %arg3, %0, 0, 0 : (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %23 = rocdl.smfmac.f32.16x16x128.fp8.fp8 %arg8, %arg13, %arg3, %0, 0, 0 : (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %24 = rocdl.smfmac.i32.32x32x64.i8 %arg8, %arg13, %arg9, %0, 0, 0 : (vector<4xi32>, vector<8xi32>, vector<16xi32>, i32) -> vector<16xi32>
    %25 = rocdl.smfmac.f32.32x32x64.bf8.bf8 %arg8, %arg13, %arg4, %0, 0, 0 : (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32) -> vector<16xf32>
    %26 = rocdl.smfmac.f32.32x32x64.bf8.fp8 %arg8, %arg13, %arg4, %0, 0, 0 : (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32) -> vector<16xf32>
    %27 = rocdl.smfmac.f32.32x32x64.fp8.bf8 %arg8, %arg13, %arg4, %0, 0, 0 : (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32) -> vector<16xf32>
    %28 = rocdl.smfmac.f32.32x32x64.fp8.fp8 %arg8, %arg13, %arg4, %0, 0, 0 : (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32) -> vector<16xf32>
    llvm.return %1 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<4xf32> (i32, vector<4xf16>, vector<8xf16>, vector<4xf32>, vector<16xf32>, vector<4xi16>, vector<8xi16>, vector<2xi32>, vector<4xi32>, vector<16xi32>, vector<16xf16>, vector<8xbf16>, vector<16xbf16>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.smfmac", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: vector<4xf16>, %arg2: vector<8xf16>, %arg3: vector<4xf32>, %arg4: vector<16xf32>, %arg5: vector<4xi16>, %arg6: vector<8xi16>, %arg7: vector<2xi32>, %arg8: vector<4xi32>, %arg9: vector<16xi32>, %arg10: vector<16xf16>, %arg11: vector<8xbf16>, %arg12: vector<16xbf16>, %arg13: vector<8xi32>):
    %0 = "llvm.mlir.constant"() <{value = 42 : i32}> : () -> i32
    %1 = "rocdl.smfmac.f32.16x16x32.f16"(%arg1, %arg2, %arg3, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<4xf16>, vector<8xf16>, vector<4xf32>, i32) -> vector<4xf32>
    %2 = "rocdl.smfmac.f32.32x32x16.f16"(%arg1, %arg2, %arg4, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<4xf16>, vector<8xf16>, vector<16xf32>, i32) -> vector<16xf32>
    %3 = "rocdl.smfmac.f32.16x16x32.bf16"(%arg5, %arg6, %arg3, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<4xi16>, vector<8xi16>, vector<4xf32>, i32) -> vector<4xf32>
    %4 = "rocdl.smfmac.f32.32x32x16.bf16"(%arg5, %arg6, %arg4, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<4xi16>, vector<8xi16>, vector<16xf32>, i32) -> vector<16xf32>
    %5 = "rocdl.smfmac.i32.16x16x64.i8"(%arg7, %arg8, %arg8, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<2xi32>, vector<4xi32>, vector<4xi32>, i32) -> vector<4xi32>
    %6 = "rocdl.smfmac.i32.32x32x32.i8"(%arg7, %arg8, %arg9, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<2xi32>, vector<4xi32>, vector<16xi32>, i32) -> vector<16xi32>
    %7 = "rocdl.smfmac.f32.16x16x64.bf8.bf8"(%arg7, %arg8, %arg3, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<2xi32>, vector<4xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %8 = "rocdl.smfmac.f32.16x16x64.bf8.fp8"(%arg7, %arg8, %arg3, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<2xi32>, vector<4xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %9 = "rocdl.smfmac.f32.16x16x64.fp8.bf8"(%arg7, %arg8, %arg3, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<2xi32>, vector<4xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %10 = "rocdl.smfmac.f32.16x16x64.fp8.fp8"(%arg7, %arg8, %arg3, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<2xi32>, vector<4xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %11 = "rocdl.smfmac.f32.32x32x32.bf8.bf8"(%arg7, %arg8, %arg4, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<2xi32>, vector<4xi32>, vector<16xf32>, i32) -> vector<16xf32>
    %12 = "rocdl.smfmac.f32.32x32x32.bf8.fp8"(%arg7, %arg8, %arg4, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<2xi32>, vector<4xi32>, vector<16xf32>, i32) -> vector<16xf32>
    %13 = "rocdl.smfmac.f32.32x32x32.fp8.bf8"(%arg7, %arg8, %arg4, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<2xi32>, vector<4xi32>, vector<16xf32>, i32) -> vector<16xf32>
    %14 = "rocdl.smfmac.f32.32x32x32.fp8.fp8"(%arg7, %arg8, %arg4, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<2xi32>, vector<4xi32>, vector<16xf32>, i32) -> vector<16xf32>
    %15 = "rocdl.smfmac.f32.16x16x64.f16"(%arg2, %arg10, %arg3, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<8xf16>, vector<16xf16>, vector<4xf32>, i32) -> vector<4xf32>
    %16 = "rocdl.smfmac.f32.32x32x32.f16"(%arg2, %arg10, %arg4, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<8xf16>, vector<16xf16>, vector<16xf32>, i32) -> vector<16xf32>
    %17 = "rocdl.smfmac.f32.16x16x64.bf16"(%arg11, %arg12, %arg3, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<8xbf16>, vector<16xbf16>, vector<4xf32>, i32) -> vector<4xf32>
    %18 = "rocdl.smfmac.f32.32x32x32.bf16"(%arg11, %arg12, %arg4, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<8xbf16>, vector<16xbf16>, vector<16xf32>, i32) -> vector<16xf32>
    %19 = "rocdl.smfmac.i32.16x16x128.i8"(%arg8, %arg13, %arg8, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<4xi32>, vector<8xi32>, vector<4xi32>, i32) -> vector<4xi32>
    %20 = "rocdl.smfmac.f32.16x16x128.bf8.bf8"(%arg8, %arg13, %arg3, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %21 = "rocdl.smfmac.f32.16x16x128.bf8.fp8"(%arg8, %arg13, %arg3, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %22 = "rocdl.smfmac.f32.16x16x128.fp8.bf8"(%arg8, %arg13, %arg3, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %23 = "rocdl.smfmac.f32.16x16x128.fp8.fp8"(%arg8, %arg13, %arg3, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32) -> vector<4xf32>
    %24 = "rocdl.smfmac.i32.32x32x64.i8"(%arg8, %arg13, %arg9, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<4xi32>, vector<8xi32>, vector<16xi32>, i32) -> vector<16xi32>
    %25 = "rocdl.smfmac.f32.32x32x64.bf8.bf8"(%arg8, %arg13, %arg4, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32) -> vector<16xf32>
    %26 = "rocdl.smfmac.f32.32x32x64.bf8.fp8"(%arg8, %arg13, %arg4, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32) -> vector<16xf32>
    %27 = "rocdl.smfmac.f32.32x32x64.fp8.bf8"(%arg8, %arg13, %arg4, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32) -> vector<16xf32>
    %28 = "rocdl.smfmac.f32.32x32x64.fp8.fp8"(%arg8, %arg13, %arg4, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32) -> vector<16xf32>
    "llvm.return"(%1) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_21 {
            input: r#"llvm.func @rocdl.mfma.scale.f32.16x16x128.f8f6f4(%arg0 : i32,
                   %arg1 : vector<4 x f32>, %arg2 : vector<8xi32>,
                   %arg3 : vector<6xi32>, %arg4 : vector<4xi32>) {

  // fp8 * fp8
  %r00 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg2, %arg1, fp8_e4m3, fp8_e4m3, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // fp8 * bf8
  %r01 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg2, %arg1, fp8_e4m3, fp8_e5m2, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // fp8 * fp6
  %r02 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg3, %arg1, fp8_e4m3, fp6_e2m3, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // fp8 * bf6
  %r03 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg3, %arg1, fp8_e4m3, fp6_e3m2, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // fp8 * fp4
  %r04 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg4, %arg1, fp8_e4m3, fp4_e2m1, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<4xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // bf8 * fp8
  %r10 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg2, %arg1, fp8_e5m2, fp8_e4m3, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // bf8 * bf8
  %r11 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg2, %arg1, fp8_e5m2, fp8_e5m2, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // bf8 * fp6
  %r12 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg3, %arg1, fp8_e5m2, fp6_e2m3, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // bf8 * bf6
  %r13 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg3, %arg1, fp8_e5m2, fp6_e3m2, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // bf8 * fp4
  %r14 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg4, %arg1, fp8_e5m2, fp4_e2m1, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<4xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // fp6 * fp8
  %r20 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg2, %arg1, fp6_e2m3, fp8_e4m3, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // fp6 * bf8
  %r21 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg2, %arg1, fp6_e2m3, fp8_e5m2, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // fp6 * fp6
  %r22 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg3, %arg1, fp6_e2m3, fp6_e2m3, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // fp6 * bf6
  %r23 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg3, %arg1, fp6_e2m3, fp6_e3m2, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // fp6 * fp4
  %r24 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg4, %arg1, fp6_e2m3, fp4_e2m1, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<4xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // bf6 * fp8
  %r30 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg2, %arg1, fp6_e3m2, fp8_e4m3, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // bf6 * bf8
  %r31 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg2, %arg1, fp6_e3m2, fp8_e5m2, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // bf6 * fp6
  %r32 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg3, %arg1, fp6_e3m2, fp6_e2m3, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // bf6 * bf6
  %r33 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg3, %arg1, fp6_e3m2, fp6_e3m2, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // bf6 * fp4
  %r34 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg4, %arg1, fp6_e3m2, fp4_e2m1, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<4xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // fp4 * fp8
  %r40 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg4, %arg2, %arg1, fp4_e2m1, fp8_e4m3, 0, %arg0, 0, %arg0 :
                              (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // fp4 * bf8
  %r41 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg4, %arg2, %arg1, fp4_e2m1, fp8_e5m2, 0, %arg0, 0, %arg0 :
                              (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // fp4 * fp6
  %r42 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg4, %arg3, %arg1, fp4_e2m1, fp6_e2m3, 0, %arg0, 0, %arg0 :
                              (vector<4xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // fp4 * bf6
  %r43 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg4, %arg3, %arg1, fp4_e2m1, fp6_e3m2, 0, %arg0, 0, %arg0 :
                              (vector<4xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  // fp4 * fp4
  %r44 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg4, %arg4, %arg1, fp4_e2m1, fp4_e2m1, 0, %arg0, 0, %arg0 :
                              (vector<4xi32>, vector<4xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl.mfma.scale.f32.16x16x128.f8f6f4(%arg0: i32, %arg1: vector<4xf32>, %arg2: vector<8xi32>, %arg3: vector<6xi32>, %arg4: vector<4xi32>) {
    %0 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg2, %arg1, fp8_e4m3, fp8_e4m3, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %1 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg2, %arg1, fp8_e4m3, fp8_e5m2, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %2 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg3, %arg1, fp8_e4m3, fp6_e2m3, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %3 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg3, %arg1, fp8_e4m3, fp6_e3m2, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %4 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg4, %arg1, fp8_e4m3, fp4_e2m1, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<4xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %5 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg2, %arg1, fp8_e5m2, fp8_e4m3, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %6 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg2, %arg1, fp8_e5m2, fp8_e5m2, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %7 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg3, %arg1, fp8_e5m2, fp6_e2m3, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %8 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg3, %arg1, fp8_e5m2, fp6_e3m2, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %9 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg2, %arg4, %arg1, fp8_e5m2, fp4_e2m1, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<4xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %10 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg2, %arg1, fp6_e2m3, fp8_e4m3, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %11 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg2, %arg1, fp6_e2m3, fp8_e5m2, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %12 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg3, %arg1, fp6_e2m3, fp6_e2m3, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %13 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg3, %arg1, fp6_e2m3, fp6_e3m2, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %14 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg4, %arg1, fp6_e2m3, fp4_e2m1, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<4xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %15 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg2, %arg1, fp6_e3m2, fp8_e4m3, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %16 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg2, %arg1, fp6_e3m2, fp8_e5m2, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %17 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg3, %arg1, fp6_e3m2, fp6_e2m3, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %18 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg3, %arg1, fp6_e3m2, fp6_e3m2, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %19 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg3, %arg4, %arg1, fp6_e3m2, fp4_e2m1, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<4xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %20 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg4, %arg2, %arg1, fp4_e2m1, fp8_e4m3, 0, %arg0, 0, %arg0 : (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %21 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg4, %arg2, %arg1, fp4_e2m1, fp8_e5m2, 0, %arg0, 0, %arg0 : (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %22 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg4, %arg3, %arg1, fp4_e2m1, fp6_e2m3, 0, %arg0, 0, %arg0 : (vector<4xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %23 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg4, %arg3, %arg1, fp4_e2m1, fp6_e3m2, 0, %arg0, 0, %arg0 : (vector<4xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %24 = rocdl.mfma.scale.f32.16x16x128.f8f6f4 %arg4, %arg4, %arg1, fp4_e2m1, fp4_e2m1, 0, %arg0, 0, %arg0 : (vector<4xi32>, vector<4xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<4xf32>, vector<8xi32>, vector<6xi32>, vector<4xi32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.mfma.scale.f32.16x16x128.f8f6f4", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: vector<4xf32>, %arg2: vector<8xi32>, %arg3: vector<6xi32>, %arg4: vector<4xi32>):
    %0 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg2, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e4m3>, cbsz = #rocdl<matrix_format fp8_e4m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %1 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg2, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e5m2>, cbsz = #rocdl<matrix_format fp8_e4m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %2 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg2, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e2m3>, cbsz = #rocdl<matrix_format fp8_e4m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %3 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg2, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e3m2>, cbsz = #rocdl<matrix_format fp8_e4m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %4 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg2, %arg4, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp4_e2m1>, cbsz = #rocdl<matrix_format fp8_e4m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<4xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %5 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg2, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e4m3>, cbsz = #rocdl<matrix_format fp8_e5m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %6 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg2, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e5m2>, cbsz = #rocdl<matrix_format fp8_e5m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %7 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg2, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e2m3>, cbsz = #rocdl<matrix_format fp8_e5m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %8 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg2, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e3m2>, cbsz = #rocdl<matrix_format fp8_e5m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %9 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg2, %arg4, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp4_e2m1>, cbsz = #rocdl<matrix_format fp8_e5m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<4xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %10 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg3, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e4m3>, cbsz = #rocdl<matrix_format fp6_e2m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %11 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg3, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e5m2>, cbsz = #rocdl<matrix_format fp6_e2m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %12 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg3, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e2m3>, cbsz = #rocdl<matrix_format fp6_e2m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %13 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg3, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e3m2>, cbsz = #rocdl<matrix_format fp6_e2m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %14 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg3, %arg4, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp4_e2m1>, cbsz = #rocdl<matrix_format fp6_e2m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<4xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %15 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg3, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e4m3>, cbsz = #rocdl<matrix_format fp6_e3m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %16 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg3, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e5m2>, cbsz = #rocdl<matrix_format fp6_e3m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %17 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg3, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e2m3>, cbsz = #rocdl<matrix_format fp6_e3m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %18 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg3, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e3m2>, cbsz = #rocdl<matrix_format fp6_e3m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %19 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg3, %arg4, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp4_e2m1>, cbsz = #rocdl<matrix_format fp6_e3m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<4xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %20 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg4, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e4m3>, cbsz = #rocdl<matrix_format fp4_e2m1>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %21 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg4, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e5m2>, cbsz = #rocdl<matrix_format fp4_e2m1>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<4xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %22 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg4, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e2m3>, cbsz = #rocdl<matrix_format fp4_e2m1>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<4xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %23 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg4, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e3m2>, cbsz = #rocdl<matrix_format fp4_e2m1>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<4xi32>, vector<6xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %24 = "rocdl.mfma.scale.f32.16x16x128.f8f6f4"(%arg4, %arg4, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp4_e2m1>, cbsz = #rocdl<matrix_format fp4_e2m1>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<4xi32>, vector<4xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_22 {
            input: r#"llvm.func @rocdl.mfma.scale.f32.32x32x64.f8f6f4(%arg0 : i32,
                   %arg1 : vector<16 x f32>, %arg2 : vector<8xi32>,
                   %arg3 : vector<6xi32>, %arg4 : vector<4xi32>) {

  // fp8 * fp8
  %r00 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg2, %arg1, fp8_e4m3, fp8_e4m3, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // fp8 * bf8
  %r01 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg2, %arg1, fp8_e4m3, fp8_e5m2, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // fp8 * fp6
  %r02 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg3, %arg1, fp8_e4m3, fp6_e2m3, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // fp8 * bf6
  %r03 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg3, %arg1, fp8_e4m3, fp6_e3m2, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // fp8 * fp4
  %r04 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg4, %arg1, fp8_e4m3, fp4_e2m1, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // bf8 * fp8
  %r10 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg2, %arg1, fp8_e5m2, fp8_e4m3, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // bf8 * bf8
  %r11 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg2, %arg1, fp8_e5m2, fp8_e5m2, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // bf8 * fp6
  %r12 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg3, %arg1, fp8_e5m2, fp6_e2m3, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // bf8 * bf6
  %r13 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg3, %arg1, fp8_e5m2, fp6_e3m2, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // bf8 * fp4
  %r14 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg4, %arg1, fp8_e5m2, fp4_e2m1, 0, %arg0, 0, %arg0 :
                              (vector<8xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // fp6 * fp8
  %r20 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg2, %arg1, fp6_e2m3, fp8_e4m3, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // fp6 * bf8
  %r21 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg2, %arg1, fp6_e2m3, fp8_e5m2, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // fp6 * fp6
  %r22 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg3, %arg1, fp6_e2m3, fp6_e2m3, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // fp6 * bf6
  %r23 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg3, %arg1, fp6_e2m3, fp6_e3m2, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // fp6 * fp4
  %r24 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg4, %arg1, fp6_e2m3, fp4_e2m1, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // bf6 * fp8
  %r30 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg2, %arg1, fp6_e3m2, fp8_e4m3, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // bf6 * bf8
  %r31 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg2, %arg1, fp6_e3m2, fp8_e5m2, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // bf6 * fp6
  %r32 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg3, %arg1, fp6_e3m2, fp6_e2m3, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // bf6 * bf6
  %r33 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg3, %arg1, fp6_e3m2, fp6_e3m2, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // bf6 * fp4
  %r34 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg4, %arg1, fp6_e3m2, fp4_e2m1, 0, %arg0, 0, %arg0 :
                              (vector<6xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // fp4 * fp8
  %r40 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg4, %arg2, %arg1, fp4_e2m1, fp8_e4m3, 0, %arg0, 0, %arg0 :
                              (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // fp4 * bf8
  %r41 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg4, %arg2, %arg1, fp4_e2m1, fp8_e5m2, 0, %arg0, 0, %arg0 :
                              (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // fp4 * fp6
  %r42 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg4, %arg3, %arg1, fp4_e2m1, fp6_e2m3, 0, %arg0, 0, %arg0 :
                              (vector<4xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // fp4 * bf6
  %r43 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg4, %arg3, %arg1, fp4_e2m1, fp6_e3m2, 0, %arg0, 0, %arg0 :
                              (vector<4xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  // fp4 * fp4
  %r44 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg4, %arg4, %arg1, fp4_e2m1, fp4_e2m1, 0, %arg0, 0, %arg0 :
                              (vector<4xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl.mfma.scale.f32.32x32x64.f8f6f4(%arg0: i32, %arg1: vector<16xf32>, %arg2: vector<8xi32>, %arg3: vector<6xi32>, %arg4: vector<4xi32>) {
    %0 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg2, %arg1, fp8_e4m3, fp8_e4m3, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %1 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg2, %arg1, fp8_e4m3, fp8_e5m2, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %2 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg3, %arg1, fp8_e4m3, fp6_e2m3, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %3 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg3, %arg1, fp8_e4m3, fp6_e3m2, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %4 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg4, %arg1, fp8_e4m3, fp4_e2m1, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %5 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg2, %arg1, fp8_e5m2, fp8_e4m3, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %6 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg2, %arg1, fp8_e5m2, fp8_e5m2, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %7 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg3, %arg1, fp8_e5m2, fp6_e2m3, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %8 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg3, %arg1, fp8_e5m2, fp6_e3m2, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %9 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg2, %arg4, %arg1, fp8_e5m2, fp4_e2m1, 0, %arg0, 0, %arg0 : (vector<8xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %10 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg2, %arg1, fp6_e2m3, fp8_e4m3, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %11 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg2, %arg1, fp6_e2m3, fp8_e5m2, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %12 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg3, %arg1, fp6_e2m3, fp6_e2m3, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %13 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg3, %arg1, fp6_e2m3, fp6_e3m2, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %14 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg4, %arg1, fp6_e2m3, fp4_e2m1, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %15 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg2, %arg1, fp6_e3m2, fp8_e4m3, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %16 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg2, %arg1, fp6_e3m2, fp8_e5m2, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %17 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg3, %arg1, fp6_e3m2, fp6_e2m3, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %18 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg3, %arg1, fp6_e3m2, fp6_e3m2, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %19 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg3, %arg4, %arg1, fp6_e3m2, fp4_e2m1, 0, %arg0, 0, %arg0 : (vector<6xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %20 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg4, %arg2, %arg1, fp4_e2m1, fp8_e4m3, 0, %arg0, 0, %arg0 : (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %21 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg4, %arg2, %arg1, fp4_e2m1, fp8_e5m2, 0, %arg0, 0, %arg0 : (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %22 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg4, %arg3, %arg1, fp4_e2m1, fp6_e2m3, 0, %arg0, 0, %arg0 : (vector<4xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %23 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg4, %arg3, %arg1, fp4_e2m1, fp6_e3m2, 0, %arg0, 0, %arg0 : (vector<4xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %24 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %arg4, %arg4, %arg1, fp4_e2m1, fp4_e2m1, 0, %arg0, 0, %arg0 : (vector<4xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<16xf32>, vector<8xi32>, vector<6xi32>, vector<4xi32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.mfma.scale.f32.32x32x64.f8f6f4", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: vector<16xf32>, %arg2: vector<8xi32>, %arg3: vector<6xi32>, %arg4: vector<4xi32>):
    %0 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg2, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e4m3>, cbsz = #rocdl<matrix_format fp8_e4m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %1 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg2, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e5m2>, cbsz = #rocdl<matrix_format fp8_e4m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %2 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg2, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e2m3>, cbsz = #rocdl<matrix_format fp8_e4m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %3 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg2, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e3m2>, cbsz = #rocdl<matrix_format fp8_e4m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %4 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg2, %arg4, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp4_e2m1>, cbsz = #rocdl<matrix_format fp8_e4m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %5 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg2, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e4m3>, cbsz = #rocdl<matrix_format fp8_e5m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %6 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg2, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e5m2>, cbsz = #rocdl<matrix_format fp8_e5m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %7 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg2, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e2m3>, cbsz = #rocdl<matrix_format fp8_e5m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %8 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg2, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e3m2>, cbsz = #rocdl<matrix_format fp8_e5m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %9 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg2, %arg4, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp4_e2m1>, cbsz = #rocdl<matrix_format fp8_e5m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<8xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %10 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg3, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e4m3>, cbsz = #rocdl<matrix_format fp6_e2m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %11 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg3, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e5m2>, cbsz = #rocdl<matrix_format fp6_e2m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %12 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg3, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e2m3>, cbsz = #rocdl<matrix_format fp6_e2m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %13 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg3, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e3m2>, cbsz = #rocdl<matrix_format fp6_e2m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %14 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg3, %arg4, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp4_e2m1>, cbsz = #rocdl<matrix_format fp6_e2m3>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %15 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg3, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e4m3>, cbsz = #rocdl<matrix_format fp6_e3m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %16 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg3, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e5m2>, cbsz = #rocdl<matrix_format fp6_e3m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %17 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg3, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e2m3>, cbsz = #rocdl<matrix_format fp6_e3m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %18 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg3, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e3m2>, cbsz = #rocdl<matrix_format fp6_e3m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %19 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg3, %arg4, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp4_e2m1>, cbsz = #rocdl<matrix_format fp6_e3m2>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<6xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %20 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg4, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e4m3>, cbsz = #rocdl<matrix_format fp4_e2m1>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %21 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg4, %arg2, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp8_e5m2>, cbsz = #rocdl<matrix_format fp4_e2m1>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<4xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %22 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg4, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e2m3>, cbsz = #rocdl<matrix_format fp4_e2m1>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<4xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %23 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg4, %arg3, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp6_e3m2>, cbsz = #rocdl<matrix_format fp4_e2m1>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<4xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %24 = "rocdl.mfma.scale.f32.32x32x64.f8f6f4"(%arg4, %arg4, %arg1, %arg0, %arg0) <{blgp = #rocdl<matrix_format fp4_e2m1>, cbsz = #rocdl<matrix_format fp4_e2m1>, opselA = 0 : i32, opselB = 0 : i32}> : (vector<4xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_23 {
            input: r#"llvm.func @rocdl_special_regs() -> i32 {
  %1 = rocdl.workitem.id.x : i32
  %2 = rocdl.workitem.id.y : i32
  %3 = rocdl.workitem.id.z : i32
  %4 = rocdl.workgroup.id.x : i32
  %5 = rocdl.workgroup.id.y : i32
  %6 = rocdl.workgroup.id.z : i32
  %7 = rocdl.cluster.id.x : i32
  %8 = rocdl.cluster.id.y : i32
  %9 = rocdl.cluster.id.z : i32
  %10 = rocdl.cluster.workgroup.id.x range <i32, 0, 16> : i32
  %11 = rocdl.cluster.workgroup.id.y range <i32, 0, 16> : i32
  %12 = rocdl.cluster.workgroup.id.z range <i32, 0, 16> : i32

  %13 = rocdl.workitem.id.x range <i32, 0, 64> : i32

  %14 = rocdl.wave.id : i32

  %15 = rocdl.wave.id range <i32, 32, 65> : i32

  %16 = rocdl.wavefrontsize : i32

  %17 = rocdl.wavefrontsize range <i32, 32, 65> : i32

  llvm.return %1 : i32
}

func.func @rocdl.math.ops(%a: f32, %b: f16, %c: bf16) {
  %tanh0 = rocdl.tanh %a f32 -> f32
  %tanh1 = rocdl.tanh %b f16 -> f16
  %tanh2 = rocdl.tanh %c bf16 -> bf16

  %sin0 = rocdl.sin %a f32 -> f32
  %sin1 = rocdl.sin %b f16 -> f16
  %sin2 = rocdl.sin %c bf16 -> bf16

  %cos0 = rocdl.cos %a f32 -> f32
  %cos1 = rocdl.cos %b f16 -> f16
  %cos2 = rocdl.cos %c bf16 -> bf16

  %rcp0 = rocdl.rcp %a f32 -> f32
  %rcp1 = rocdl.rcp %b f16 -> f16
  %rcp2 = rocdl.rcp %c bf16 -> bf16

  %exp2_0 = rocdl.exp2 %a f32 -> f32
  %exp2_1 = rocdl.exp2 %b f16 -> f16
  %exp2_2 = rocdl.exp2 %c bf16 -> bf16

  %log0 = rocdl.log %a f32 -> f32
  %log1 = rocdl.log %b f16 -> f16
  %log2 = rocdl.log %c bf16 -> bf16

  %sqrt0 = rocdl.sqrt %a f32 -> f32
  %sqrt1 = rocdl.sqrt %b f16 -> f16
  %sqrt2 = rocdl.sqrt %c bf16 -> bf16

  %rsq0 = rocdl.rsq %a f32 -> f32
  %rsq1 = rocdl.rsq %b f16 -> f16
  %rsq2 = rocdl.rsq %c bf16 -> bf16
  llvm.return
}

llvm.func @rocdl.load.tr.ops(%gl_ptr : !llvm.ptr<1>, %ds_ptr : !llvm.ptr<3>) {

  rocdl.global.load.tr4.b64 %gl_ptr : !llvm.ptr<1> -> vector<2xi32>
  rocdl.global.load.tr.b64 %gl_ptr : !llvm.ptr<1> -> vector<2xi32>
  rocdl.global.load.tr6.b96 %gl_ptr : !llvm.ptr<1> -> vector<3xi32>
  rocdl.global.load.tr.b128 %gl_ptr : !llvm.ptr<1> -> vector<8xi16>
  rocdl.global.load.tr.b128 %gl_ptr : !llvm.ptr<1> -> vector<8xf16>
  rocdl.global.load.tr.b128 %gl_ptr : !llvm.ptr<1> -> vector<8xbf16>

  rocdl.ds.load.tr4.b64 %ds_ptr : !llvm.ptr<3> -> vector<2xi32>
  rocdl.ds.load.tr8.b64 %ds_ptr : !llvm.ptr<3> -> vector<2xi32>
  rocdl.ds.load.tr6.b96 %ds_ptr : !llvm.ptr<3> -> vector<3xi32>
  rocdl.ds.load.tr16.b128 %ds_ptr : !llvm.ptr<3> -> vector<8xi16>
  rocdl.ds.load.tr16.b128 %ds_ptr : !llvm.ptr<3> -> vector<8xf16>
  rocdl.ds.load.tr16.b128 %ds_ptr : !llvm.ptr<3> -> vector<8xbf16>
  llvm.return
}

llvm.func @rocdl.global.load.async.to.lds(%src : !llvm.ptr<1>, %dst: !llvm.ptr<3>) {
  rocdl.global.load.async.to.lds.b8 %src, %dst, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
  rocdl.global.load.async.to.lds.b32 %src, %dst, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
  rocdl.global.load.async.to.lds.b64 %src, %dst, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
  rocdl.global.load.async.to.lds.b128 %src, %dst, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
  llvm.return
}

llvm.func @rocdl.ds.read.tr(%ptr : !llvm.ptr<3>) -> vector<4xf16> {
  %r0 = rocdl.ds.read.tr4.b64 %ptr : !llvm.ptr<3> -> vector<2xi32>
  %r1 = rocdl.ds.read.tr6.b96 %ptr : !llvm.ptr<3> -> vector<3xi32>
  %r2 = rocdl.ds.read.tr8.b64 %ptr : !llvm.ptr<3> -> vector<2xi32>
  %r3 = rocdl.ds.read.tr16.b64 %ptr : !llvm.ptr<3> -> vector<4xf16>
  %r4 = rocdl.ds.read.tr16.b64 %ptr : !llvm.ptr<3> -> vector<4xbf16>
  llvm.return %r3 : vector<4xf16>
}

llvm.func @rocdl.global.store.async.from.lds(%dst : !llvm.ptr<1>, %src: !llvm.ptr<3>) {
  rocdl.global.store.async.from.lds.b8 %dst, %src, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
  rocdl.global.store.async.from.lds.b32 %dst, %src, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
  rocdl.global.store.async.from.lds.b64 %dst, %src, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
  rocdl.global.store.async.from.lds.b128 %dst, %src, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
  llvm.return
}

llvm.func @rocdl.cluster.load.async.to.lds(%src : !llvm.ptr<1>, %dst: !llvm.ptr<3>, %mask: i32) {
  rocdl.cluster.load.async.to.lds.b8 %src, %dst, 0, 0, %mask : !llvm.ptr<1>, !llvm.ptr<3>
  rocdl.cluster.load.async.to.lds.b32 %src, %dst, 0, 0, %mask : !llvm.ptr<1>, !llvm.ptr<3>
  rocdl.cluster.load.async.to.lds.b64 %src, %dst, 0, 0, %mask : !llvm.ptr<1>, !llvm.ptr<3>
  rocdl.cluster.load.async.to.lds.b128 %src, %dst, 0, 0, %mask : !llvm.ptr<1>, !llvm.ptr<3>
  llvm.return
}

llvm.func @rocdl.wmma.fp8(%arg0 : vector<2 x i32>, %arg1 : vector<8xf32>) -> vector<8xf32> {
  %r0 = rocdl.wmma.f32.16x16x16.fp8_fp8 %arg0, %arg0, %arg1: (vector<2xi32>, vector<2xi32>, vector<8xf32>) -> vector<8xf32>

  %r1 = rocdl.wmma.f32.16x16x16.fp8_bf8 %arg0, %arg0, %arg1: (vector<2xi32>, vector<2xi32>, vector<8xf32>) -> vector<8xf32>

  %r2 = rocdl.wmma.f32.16x16x16.bf8_bf8 %arg0, %arg0, %arg1: (vector<2xi32>, vector<2xi32>, vector<8xf32>) -> vector<8xf32>

  %r3 = rocdl.wmma.f32.16x16x16.bf8_fp8 %arg0, %arg0, %arg1: (vector<2xi32>, vector<2xi32>, vector<8xf32>) -> vector<8xf32>

  llvm.return %r0 : vector<8 x f32>
}

llvm.func @rocdl.raw.ptr.buffer.f32(%rsrc : !llvm.ptr<8>,
                       %offset : i32, %soffset : i32,
                       %aux : i32, %vdata1 : f32,
                       %vdata2 : vector<2xf32>, %vdata4 : vector<4xf32>) {



  %r1 = rocdl.raw.ptr.buffer.load %rsrc, %offset, %soffset, 0 : f32
  %r2 = rocdl.raw.ptr.buffer.load %rsrc, %offset, %soffset, 0 : vector<2xf32>
  %r4 = rocdl.raw.ptr.buffer.load %rsrc, %offset, %soffset, 0 : vector<4xf32>

  rocdl.raw.ptr.buffer.store %vdata1, %rsrc, %offset, %soffset, 0 : f32
  rocdl.raw.ptr.buffer.store %vdata2, %rsrc, %offset, %soffset, 0 : vector<2xf32>
  rocdl.raw.ptr.buffer.store %vdata4, %rsrc, %offset, %offset, 0 : vector<4xf32>

  %atomic_fadd = rocdl.raw.ptr.buffer.atomic.fadd %vdata1, %rsrc, %offset, %soffset, 0 : f32
  %atomic_fmax = rocdl.raw.ptr.buffer.atomic.fmax %vdata1, %rsrc, %offset, %soffset, 0 : f32

  llvm.return
}

llvm.func @rocdl.raw.ptr.buffer.i32(%rsrc : !llvm.ptr<8>,
                       %offset : i32, %soffset : i32,
                       %aux : i32, %vdata1 : i32,
                       %vdata2 : vector<2xi32>, %vdata4 : vector<4xi32>) {

  %smax = rocdl.raw.ptr.buffer.atomic.smax %vdata1, %rsrc, %offset, %soffset, 0 : i32
  %umin = rocdl.raw.ptr.buffer.atomic.umin %vdata1, %rsrc, %offset, %soffset, 0 : i32
  %val = rocdl.raw.ptr.buffer.atomic.cmpswap %vdata1, %vdata1, %rsrc, %offset, %soffset, 0 : i32
  llvm.return
}

llvm.func @rocdl.cachepolicy.enums(%rsrc : vector<4xi32>, %offset : i32,
                                   %soffset : i32, %vdata : i32,
                                   %ptr : !llvm.ptr<1>) {
  %r = rocdl.raw.buffer.load %rsrc, %offset, %soffset, pre_gfx12<glc|slc> : i32
  %r942 = rocdl.raw.buffer.load %rsrc, %offset, %soffset, gfx942<sc0|nt> : i32
  rocdl.global.prefetch %ptr, gfx12<nt_rt|scope_se> : !llvm.ptr<1>
  rocdl.global.prefetch %ptr, gfx12<scope_sys|scal> : !llvm.ptr<1>
  rocdl.raw.buffer.atomic.smax %vdata, %rsrc, %offset, %soffset, gfx12_atomic<nv> : i32
  rocdl.raw.buffer.atomic.smax %vdata, %rsrc, %offset, %soffset, 2 : i32
  llvm.return
}

llvm.func @rocdl.atomic.barriers.arrive(%ptr : !llvm.ptr<3>, %val : i64) {
  rocdl.ds.atomic.async.barrier.arrive.b64 %ptr : !llvm.ptr<3>
  %res = rocdl.ds.atomic.barrier.arrive.rtn.b64 %ptr, %val : !llvm.ptr<3>, i64 -> i64
  llvm.return
}

llvm.func @rocdl.raw.ptr.buffer.load.lds(%rsrc : !llvm.ptr<8>, %dstLds : !llvm.ptr<3>,
                       %size: i32, %voffset : i32, %soffset : i32, %offset : i32,
                       %aux : i32) {
  rocdl.raw.ptr.buffer.load.lds %rsrc, %dstLds, %size, %voffset, %soffset, %offset, 0

  llvm.return
}

llvm.func @rocdl.raw.ptr.buffer.load.async.lds(%rsrc : !llvm.ptr<8>, %dstLds : !llvm.ptr<3>,
                       %size: i32, %voffset : i32, %soffset : i32, %offset : i32,
                       %aux : i32) {
  rocdl.raw.ptr.buffer.load.async.lds %rsrc, %dstLds, %size, %voffset, %soffset, %offset, 0

  llvm.return
}

llvm.func @rocdl.lane_id() -> i32 {
  %0 = llvm.mlir.constant(-1 : i32) : i32
  %1 = llvm.mlir.constant(0 : i32) : i32
  %2 = rocdl.mbcnt.lo %0, %1 {res_attrs = [{llvm.noundef, llvm.range = #llvm.constant_range<i32, 0, 32>}]} : (i32, i32) -> i32
  %3 = rocdl.mbcnt.hi %0, %2 {res_attrs = [{llvm.noundef, llvm.range = #llvm.constant_range<i32, 0, 64>}]} : (i32, i32) -> i32
  llvm.return %3 : i32
}

func.func @rocdl.barrier() {
  rocdl.barrier
  llvm.return
}

func.func @rocdl_iglp_opt() {
  rocdl.iglp.opt 0
  llvm.return
}

func.func @rocdl.setprio() {
  rocdl.s.setprio 0
  llvm.return
}

func.func @rocdl.wave_barrier() {
  rocdl.wave.barrier
  llvm.return
}

llvm.func @rocdl.ballot32(%pred : i1) -> i32 {
  %0 = rocdl.ballot %pred : i32
  llvm.return %0 : i32
}

llvm.func @rocdl.flat.prefetch(%ptr : !llvm.ptr) {
  rocdl.flat.prefetch %ptr, 0 : !llvm.ptr
  llvm.return
}

func.func @rocdl.fmed3.scalar(%a: f32, %b: f32, %c: f32) -> f32 {
  %0 = rocdl.fmed3 %a, %b, %c : f32
  llvm.return %0 : f32
}

llvm.func @rocdl.global.load.lds(%src : !llvm.ptr<1>, %dst: !llvm.ptr<3>) {
  rocdl.global.load.lds %src, %dst, 4, 0, 0
  llvm.return
}

func.func @rocdl_sched_group_barrier() {
  rocdl.sched.group.barrier mfma_wmma, 1, 0
  rocdl.sched.group.barrier ldsdma, 2, 3
  llvm.return
}

func.func @rocdl.sched_barrier() {
  rocdl.sched.barrier none
  rocdl.sched.barrier valu|all_vmem
  rocdl.sched.barrier ldsdma
  rocdl.sched.barrier all
  llvm.return
}

llvm.func @rocdl.load.async.to.lds(%src : !llvm.ptr<7>, %dst: !llvm.ptr<3>) {
  rocdl.load.async.to.lds %src, %dst, 4, 0, 0 : !llvm.ptr<7>, !llvm.ptr<3>
  llvm.return
}

llvm.func @rocdl.bpermute(%src : i32) -> i32 {
  %index = llvm.mlir.constant(10 : i32) : i32
  %0 = rocdl.ds_bpermute %index, %src : (i32, i32) -> i32
  llvm.return %0 : i32
}

llvm.func @rocdl.global.load.async.lds(%src : !llvm.ptr<1>, %dst: !llvm.ptr<3>) {
  rocdl.global.load.async.lds %src, %dst, 4, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
  llvm.return
}

llvm.func @rocdl.swizzle(%src : i32) -> i32 {
  %offset = llvm.mlir.constant(100 : i32) : i32
  %0 = rocdl.ds_swizzle %src, %offset : (i32, i32) -> i32
  llvm.return %0 : i32
}

llvm.func @rocdl_16bit_packed_floats(%sourceA: f32, %sourceB: f32) -> vector<2xf16> {
  %source = rocdl.cvt.pkrtz %sourceA, %sourceB  : vector<2xf16>
  llvm.return %source : vector<2xf16>
}

llvm.func @rocdl.make.buffer.rsrc.p7.p1(%ptr : !llvm.ptr<1>,
                                  %stride : i16,
                                  %numRecords : i64,
                                  %flags : i32) -> !llvm.ptr<7> {
  %rsrc = rocdl.make.buffer.rsrc %ptr, %stride, %numRecords, %flags : <1> to <7>
  llvm.return %rsrc : !llvm.ptr<7>
}

llvm.func @rocdl.tensor.load.to.lds(%dgroup0 : vector<4xi32>, %dgroup1 : vector<8xi32>,
                                    %dgroup2 : vector<4xi32>, %dgroup3 : vector<4xi32>,
                                    %dgroup4 : vector<8xi32>) {
  rocdl.tensor.load.to.lds %dgroup0, %dgroup1, %dgroup2, %dgroup3, %dgroup4, 0 : vector<4xi32>, vector<8xi32>
  llvm.return
}

llvm.func @rocdl.tensor.store.from.lds(%dgroup0 : vector<4xi32>, %dgroup1 : vector<8xi32>,
                                       %dgroup2 : vector<4xi32>, %dgroup3 : vector<4xi32>,
                                       %dgroup4 : vector<8xi32>) {
  rocdl.tensor.store.from.lds %dgroup0, %dgroup1, %dgroup2, %dgroup3, %dgroup4, 0 : vector<4xi32>, vector<8xi32>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl_special_regs() -> i32 {
    %0 = rocdl.workitem.id.x : i32
    %1 = rocdl.workitem.id.y : i32
    %2 = rocdl.workitem.id.z : i32
    %3 = rocdl.workgroup.id.x : i32
    %4 = rocdl.workgroup.id.y : i32
    %5 = rocdl.workgroup.id.z : i32
    %6 = rocdl.cluster.id.x : i32
    %7 = rocdl.cluster.id.y : i32
    %8 = rocdl.cluster.id.z : i32
    %9 = rocdl.cluster.workgroup.id.x range <i32, 0, 16> : i32
    %10 = rocdl.cluster.workgroup.id.y range <i32, 0, 16> : i32
    %11 = rocdl.cluster.workgroup.id.z range <i32, 0, 16> : i32
    %12 = rocdl.workitem.id.x range <i32, 0, 64> : i32
    %13 = rocdl.wave.id : i32
    %14 = rocdl.wave.id range <i32, 32, 65> : i32
    %15 = rocdl.wavefrontsize : i32
    %16 = rocdl.wavefrontsize range <i32, 32, 65> : i32
    llvm.return %0 : i32
  }
  func.func @rocdl.math.ops(%arg0: f32, %arg1: f16, %arg2: bf16) {
    %0 = rocdl.tanh %arg0 f32 -> f32
    %1 = rocdl.tanh %arg1 f16 -> f16
    %2 = rocdl.tanh %arg2 bf16 -> bf16
    %3 = rocdl.sin %arg0 f32 -> f32
    %4 = rocdl.sin %arg1 f16 -> f16
    %5 = rocdl.sin %arg2 bf16 -> bf16
    %6 = rocdl.cos %arg0 f32 -> f32
    %7 = rocdl.cos %arg1 f16 -> f16
    %8 = rocdl.cos %arg2 bf16 -> bf16
    %9 = rocdl.rcp %arg0 f32 -> f32
    %10 = rocdl.rcp %arg1 f16 -> f16
    %11 = rocdl.rcp %arg2 bf16 -> bf16
    %12 = rocdl.exp2 %arg0 f32 -> f32
    %13 = rocdl.exp2 %arg1 f16 -> f16
    %14 = rocdl.exp2 %arg2 bf16 -> bf16
    %15 = rocdl.log %arg0 f32 -> f32
    %16 = rocdl.log %arg1 f16 -> f16
    %17 = rocdl.log %arg2 bf16 -> bf16
    %18 = rocdl.sqrt %arg0 f32 -> f32
    %19 = rocdl.sqrt %arg1 f16 -> f16
    %20 = rocdl.sqrt %arg2 bf16 -> bf16
    %21 = rocdl.rsq %arg0 f32 -> f32
    %22 = rocdl.rsq %arg1 f16 -> f16
    %23 = rocdl.rsq %arg2 bf16 -> bf16
    llvm.return
  }
  llvm.func @rocdl.load.tr.ops(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>) {
    %0 = rocdl.global.load.tr4.b64 %arg0 : !llvm.ptr<1> -> vector<2xi32>
    %1 = rocdl.global.load.tr.b64 %arg0 : !llvm.ptr<1> -> vector<2xi32>
    %2 = rocdl.global.load.tr6.b96 %arg0 : !llvm.ptr<1> -> vector<3xi32>
    %3 = rocdl.global.load.tr.b128 %arg0 : !llvm.ptr<1> -> vector<8xi16>
    %4 = rocdl.global.load.tr.b128 %arg0 : !llvm.ptr<1> -> vector<8xf16>
    %5 = rocdl.global.load.tr.b128 %arg0 : !llvm.ptr<1> -> vector<8xbf16>
    %6 = rocdl.ds.load.tr4.b64 %arg1 : !llvm.ptr<3> -> vector<2xi32>
    %7 = rocdl.ds.load.tr8.b64 %arg1 : !llvm.ptr<3> -> vector<2xi32>
    %8 = rocdl.ds.load.tr6.b96 %arg1 : !llvm.ptr<3> -> vector<3xi32>
    %9 = rocdl.ds.load.tr16.b128 %arg1 : !llvm.ptr<3> -> vector<8xi16>
    %10 = rocdl.ds.load.tr16.b128 %arg1 : !llvm.ptr<3> -> vector<8xf16>
    %11 = rocdl.ds.load.tr16.b128 %arg1 : !llvm.ptr<3> -> vector<8xbf16>
    llvm.return
  }
  llvm.func @rocdl.global.load.async.to.lds(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>) {
    rocdl.global.load.async.to.lds.b8 %arg0, %arg1, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
    rocdl.global.load.async.to.lds.b32 %arg0, %arg1, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
    rocdl.global.load.async.to.lds.b64 %arg0, %arg1, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
    rocdl.global.load.async.to.lds.b128 %arg0, %arg1, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
    llvm.return
  }
  llvm.func @rocdl.ds.read.tr(%arg0: !llvm.ptr<3>) -> vector<4xf16> {
    %0 = rocdl.ds.read.tr4.b64 %arg0 : <3> -> vector<2xi32>
    %1 = rocdl.ds.read.tr6.b96 %arg0 : <3> -> vector<3xi32>
    %2 = rocdl.ds.read.tr8.b64 %arg0 : <3> -> vector<2xi32>
    %3 = rocdl.ds.read.tr16.b64 %arg0 : <3> -> vector<4xf16>
    %4 = rocdl.ds.read.tr16.b64 %arg0 : <3> -> vector<4xbf16>
    llvm.return %3 : vector<4xf16>
  }
  llvm.func @rocdl.global.store.async.from.lds(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>) {
    rocdl.global.store.async.from.lds.b8 %arg0, %arg1, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
    rocdl.global.store.async.from.lds.b32 %arg0, %arg1, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
    rocdl.global.store.async.from.lds.b64 %arg0, %arg1, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
    rocdl.global.store.async.from.lds.b128 %arg0, %arg1, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
    llvm.return
  }
  llvm.func @rocdl.cluster.load.async.to.lds(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>, %arg2: i32) {
    rocdl.cluster.load.async.to.lds.b8 %arg0, %arg1, 0, 0, %arg2 : !llvm.ptr<1>, !llvm.ptr<3>
    rocdl.cluster.load.async.to.lds.b32 %arg0, %arg1, 0, 0, %arg2 : !llvm.ptr<1>, !llvm.ptr<3>
    rocdl.cluster.load.async.to.lds.b64 %arg0, %arg1, 0, 0, %arg2 : !llvm.ptr<1>, !llvm.ptr<3>
    rocdl.cluster.load.async.to.lds.b128 %arg0, %arg1, 0, 0, %arg2 : !llvm.ptr<1>, !llvm.ptr<3>
    llvm.return
  }
  llvm.func @rocdl.wmma.fp8(%arg0: vector<2xi32>, %arg1: vector<8xf32>) -> vector<8xf32> {
    %0 = rocdl.wmma.f32.16x16x16.fp8_fp8 %arg0, %arg0, %arg1 : (vector<2xi32>, vector<2xi32>, vector<8xf32>) -> vector<8xf32>
    %1 = rocdl.wmma.f32.16x16x16.fp8_bf8 %arg0, %arg0, %arg1 : (vector<2xi32>, vector<2xi32>, vector<8xf32>) -> vector<8xf32>
    %2 = rocdl.wmma.f32.16x16x16.bf8_bf8 %arg0, %arg0, %arg1 : (vector<2xi32>, vector<2xi32>, vector<8xf32>) -> vector<8xf32>
    %3 = rocdl.wmma.f32.16x16x16.bf8_fp8 %arg0, %arg0, %arg1 : (vector<2xi32>, vector<2xi32>, vector<8xf32>) -> vector<8xf32>
    llvm.return %0 : vector<8xf32>
  }
  llvm.func @rocdl.raw.ptr.buffer.f32(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: f32, %arg5: vector<2xf32>, %arg6: vector<4xf32>) {
    %0 = rocdl.raw.ptr.buffer.load %arg0, %arg1, %arg2, 0 : f32
    %1 = rocdl.raw.ptr.buffer.load %arg0, %arg1, %arg2, 0 : vector<2xf32>
    %2 = rocdl.raw.ptr.buffer.load %arg0, %arg1, %arg2, 0 : vector<4xf32>
    rocdl.raw.ptr.buffer.store %arg4, %arg0, %arg1, %arg2, 0 : f32
    rocdl.raw.ptr.buffer.store %arg5, %arg0, %arg1, %arg2, 0 : vector<2xf32>
    rocdl.raw.ptr.buffer.store %arg6, %arg0, %arg1, %arg1, 0 : vector<4xf32>
    %3 = rocdl.raw.ptr.buffer.atomic.fadd %arg4, %arg0, %arg1, %arg2, 0 : f32
    %4 = rocdl.raw.ptr.buffer.atomic.fmax %arg4, %arg0, %arg1, %arg2, 0 : f32
    llvm.return
  }
  llvm.func @rocdl.raw.ptr.buffer.i32(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: vector<2xi32>, %arg6: vector<4xi32>) {
    %0 = rocdl.raw.ptr.buffer.atomic.smax %arg4, %arg0, %arg1, %arg2, 0 : i32
    %1 = rocdl.raw.ptr.buffer.atomic.umin %arg4, %arg0, %arg1, %arg2, 0 : i32
    %2 = rocdl.raw.ptr.buffer.atomic.cmpswap %arg4, %arg4, %arg0, %arg1, %arg2, 0 : i32
    llvm.return
  }
  llvm.func @rocdl.cachepolicy.enums(%arg0: vector<4xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: !llvm.ptr<1>) {
    %0 = rocdl.raw.buffer.load %arg0, %arg1, %arg2, pre_gfx12<glc|slc> : i32
    %1 = rocdl.raw.buffer.load %arg0, %arg1, %arg2, gfx942<sc0|nt> : i32
    rocdl.global.prefetch %arg4, gfx12<nt_rt|scope_se> : !llvm.ptr<1>
    rocdl.global.prefetch %arg4, gfx12<scope_sys|scal> : !llvm.ptr<1>
    %2 = rocdl.raw.buffer.atomic.smax %arg3, %arg0, %arg1, %arg2, gfx12_atomic<nv> : i32
    %3 = rocdl.raw.buffer.atomic.smax %arg3, %arg0, %arg1, %arg2, 2 : i32
    llvm.return
  }
  llvm.func @rocdl.atomic.barriers.arrive(%arg0: !llvm.ptr<3>, %arg1: i64) {
    rocdl.ds.atomic.async.barrier.arrive.b64 %arg0 : !llvm.ptr<3>
    %0 = rocdl.ds.atomic.barrier.arrive.rtn.b64 %arg0, %arg1 : !llvm.ptr<3>, i64 -> i64
    llvm.return
  }
  llvm.func @rocdl.raw.ptr.buffer.load.lds(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32) {
    rocdl.raw.ptr.buffer.load.lds %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, 0
    llvm.return
  }
  llvm.func @rocdl.raw.ptr.buffer.load.async.lds(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32) {
    rocdl.raw.ptr.buffer.load.async.lds %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, 0
    llvm.return
  }
  llvm.func @rocdl.lane_id() -> i32 {
    %0 = llvm.mlir.constant(-1 : i32) : i32
    %1 = llvm.mlir.constant(0 : i32) : i32
    %2 = rocdl.mbcnt.lo %0, %1 {res_attrs = [{llvm.noundef, llvm.range = #llvm.constant_range<i32, 0, 32>}]} : (i32, i32) -> i32
    %3 = rocdl.mbcnt.hi %0, %2 {res_attrs = [{llvm.noundef, llvm.range = #llvm.constant_range<i32, 0, 64>}]} : (i32, i32) -> i32
    llvm.return %3 : i32
  }
  func.func @rocdl.barrier() {
    rocdl.barrier
    llvm.return
  }
  func.func @rocdl_iglp_opt() {
    rocdl.iglp.opt 0
    llvm.return
  }
  func.func @rocdl.setprio() {
    rocdl.s.setprio 0
    llvm.return
  }
  func.func @rocdl.wave_barrier() {
    rocdl.wave.barrier
    llvm.return
  }
  llvm.func @rocdl.ballot32(%arg0: i1) -> i32 {
    %0 = rocdl.ballot %arg0 : i32
    llvm.return %0 : i32
  }
  llvm.func @rocdl.flat.prefetch(%arg0: !llvm.ptr) {
    rocdl.flat.prefetch %arg0, 0 : !llvm.ptr
    llvm.return
  }
  func.func @rocdl.fmed3.scalar(%arg0: f32, %arg1: f32, %arg2: f32) -> f32 {
    %0 = rocdl.fmed3 %arg0, %arg1, %arg2 : f32
    llvm.return %0 : f32
  }
  llvm.func @rocdl.global.load.lds(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>) {
    rocdl.global.load.lds %arg0, %arg1, 4, 0, 0
    llvm.return
  }
  func.func @rocdl_sched_group_barrier() {
    rocdl.sched.group.barrier mfma_wmma, 1, 0
    rocdl.sched.group.barrier ldsdma, 2, 3
    llvm.return
  }
  func.func @rocdl.sched_barrier() {
    rocdl.sched.barrier none
    rocdl.sched.barrier valu|all_vmem
    rocdl.sched.barrier ldsdma
    rocdl.sched.barrier all
    llvm.return
  }
  llvm.func @rocdl.load.async.to.lds(%arg0: !llvm.ptr<7>, %arg1: !llvm.ptr<3>) {
    rocdl.load.async.to.lds %arg0, %arg1, 4, 0, 0 : !llvm.ptr<7>, !llvm.ptr<3>
    llvm.return
  }
  llvm.func @rocdl.bpermute(%arg0: i32) -> i32 {
    %0 = llvm.mlir.constant(10 : i32) : i32
    %1 = rocdl.ds_bpermute %0, %arg0 : (i32, i32) -> i32
    llvm.return %1 : i32
  }
  llvm.func @rocdl.global.load.async.lds(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>) {
    rocdl.global.load.async.lds %arg0, %arg1, 4, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
    llvm.return
  }
  llvm.func @rocdl.swizzle(%arg0: i32) -> i32 {
    %0 = llvm.mlir.constant(100 : i32) : i32
    %1 = rocdl.ds_swizzle %arg0, %0 : (i32, i32) -> i32
    llvm.return %1 : i32
  }
  llvm.func @rocdl_16bit_packed_floats(%arg0: f32, %arg1: f32) -> vector<2xf16> {
    %0 = rocdl.cvt.pkrtz %arg0, %arg1 : vector<2xf16>
    llvm.return %0 : vector<2xf16>
  }
  llvm.func @rocdl.make.buffer.rsrc.p7.p1(%arg0: !llvm.ptr<1>, %arg1: i16, %arg2: i64, %arg3: i32) -> !llvm.ptr<7> {
    %0 = rocdl.make.buffer.rsrc %arg0, %arg1, %arg2, %arg3 : <1> to <7>
    llvm.return %0 : !llvm.ptr<7>
  }
  llvm.func @rocdl.tensor.load.to.lds(%arg0: vector<4xi32>, %arg1: vector<8xi32>, %arg2: vector<4xi32>, %arg3: vector<4xi32>, %arg4: vector<8xi32>) {
    rocdl.tensor.load.to.lds %arg0, %arg1, %arg2, %arg3, %arg4, 0 : vector<4xi32>, vector<8xi32>
    llvm.return
  }
  llvm.func @rocdl.tensor.store.from.lds(%arg0: vector<4xi32>, %arg1: vector<8xi32>, %arg2: vector<4xi32>, %arg3: vector<4xi32>, %arg4: vector<8xi32>) {
    rocdl.tensor.store.from.lds %arg0, %arg1, %arg2, %arg3, %arg4, 0 : vector<4xi32>, vector<8xi32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl_special_regs", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %70 = "rocdl.workitem.id.x"() : () -> i32
    %71 = "rocdl.workitem.id.y"() : () -> i32
    %72 = "rocdl.workitem.id.z"() : () -> i32
    %73 = "rocdl.workgroup.id.x"() : () -> i32
    %74 = "rocdl.workgroup.id.y"() : () -> i32
    %75 = "rocdl.workgroup.id.z"() : () -> i32
    %76 = "rocdl.cluster.id.x"() : () -> i32
    %77 = "rocdl.cluster.id.y"() : () -> i32
    %78 = "rocdl.cluster.id.z"() : () -> i32
    %79 = "rocdl.cluster.workgroup.id.x"() <{range = #llvm.constant_range<i32, 0, 16>}> : () -> i32
    %80 = "rocdl.cluster.workgroup.id.y"() <{range = #llvm.constant_range<i32, 0, 16>}> : () -> i32
    %81 = "rocdl.cluster.workgroup.id.z"() <{range = #llvm.constant_range<i32, 0, 16>}> : () -> i32
    %82 = "rocdl.workitem.id.x"() <{range = #llvm.constant_range<i32, 0, 64>}> : () -> i32
    %83 = "rocdl.wave.id"() : () -> i32
    %84 = "rocdl.wave.id"() <{range = #llvm.constant_range<i32, 32, 65>}> : () -> i32
    %85 = "rocdl.wavefrontsize"() : () -> i32
    %86 = "rocdl.wavefrontsize"() <{range = #llvm.constant_range<i32, 32, 65>}> : () -> i32
    "llvm.return"(%70) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f16, bf16) -> (), sym_name = "rocdl.math.ops"}> ({
  ^bb0(%arg76: f32, %arg77: f16, %arg78: bf16):
    %46 = "rocdl.tanh"(%arg76) : (f32) -> f32
    %47 = "rocdl.tanh"(%arg77) : (f16) -> f16
    %48 = "rocdl.tanh"(%arg78) : (bf16) -> bf16
    %49 = "rocdl.sin"(%arg76) : (f32) -> f32
    %50 = "rocdl.sin"(%arg77) : (f16) -> f16
    %51 = "rocdl.sin"(%arg78) : (bf16) -> bf16
    %52 = "rocdl.cos"(%arg76) : (f32) -> f32
    %53 = "rocdl.cos"(%arg77) : (f16) -> f16
    %54 = "rocdl.cos"(%arg78) : (bf16) -> bf16
    %55 = "rocdl.rcp"(%arg76) : (f32) -> f32
    %56 = "rocdl.rcp"(%arg77) : (f16) -> f16
    %57 = "rocdl.rcp"(%arg78) : (bf16) -> bf16
    %58 = "rocdl.exp2"(%arg76) : (f32) -> f32
    %59 = "rocdl.exp2"(%arg77) : (f16) -> f16
    %60 = "rocdl.exp2"(%arg78) : (bf16) -> bf16
    %61 = "rocdl.log"(%arg76) : (f32) -> f32
    %62 = "rocdl.log"(%arg77) : (f16) -> f16
    %63 = "rocdl.log"(%arg78) : (bf16) -> bf16
    %64 = "rocdl.sqrt"(%arg76) : (f32) -> f32
    %65 = "rocdl.sqrt"(%arg77) : (f16) -> f16
    %66 = "rocdl.sqrt"(%arg78) : (bf16) -> bf16
    %67 = "rocdl.rsq"(%arg76) : (f32) -> f32
    %68 = "rocdl.rsq"(%arg77) : (f16) -> f16
    %69 = "rocdl.rsq"(%arg78) : (bf16) -> bf16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.load.tr.ops", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg74: !llvm.ptr<1>, %arg75: !llvm.ptr<3>):
    %34 = "rocdl.global.load.tr4.b64"(%arg74) : (!llvm.ptr<1>) -> vector<2xi32>
    %35 = "rocdl.global.load.tr.b64"(%arg74) : (!llvm.ptr<1>) -> vector<2xi32>
    %36 = "rocdl.global.load.tr6.b96"(%arg74) : (!llvm.ptr<1>) -> vector<3xi32>
    %37 = "rocdl.global.load.tr.b128"(%arg74) : (!llvm.ptr<1>) -> vector<8xi16>
    %38 = "rocdl.global.load.tr.b128"(%arg74) : (!llvm.ptr<1>) -> vector<8xf16>
    %39 = "rocdl.global.load.tr.b128"(%arg74) : (!llvm.ptr<1>) -> vector<8xbf16>
    %40 = "rocdl.ds.load.tr4.b64"(%arg75) : (!llvm.ptr<3>) -> vector<2xi32>
    %41 = "rocdl.ds.load.tr8.b64"(%arg75) : (!llvm.ptr<3>) -> vector<2xi32>
    %42 = "rocdl.ds.load.tr6.b96"(%arg75) : (!llvm.ptr<3>) -> vector<3xi32>
    %43 = "rocdl.ds.load.tr16.b128"(%arg75) : (!llvm.ptr<3>) -> vector<8xi16>
    %44 = "rocdl.ds.load.tr16.b128"(%arg75) : (!llvm.ptr<3>) -> vector<8xf16>
    %45 = "rocdl.ds.load.tr16.b128"(%arg75) : (!llvm.ptr<3>) -> vector<8xbf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.global.load.async.to.lds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg72: !llvm.ptr<1>, %arg73: !llvm.ptr<3>):
    "rocdl.global.load.async.to.lds.b8"(%arg72, %arg73) <{aux = 0 : i32, offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "rocdl.global.load.async.to.lds.b32"(%arg72, %arg73) <{aux = 0 : i32, offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "rocdl.global.load.async.to.lds.b64"(%arg72, %arg73) <{aux = 0 : i32, offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "rocdl.global.load.async.to.lds.b128"(%arg72, %arg73) <{aux = 0 : i32, offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<4xf16> (ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.ds.read.tr", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg71: !llvm.ptr<3>):
    %29 = "rocdl.ds.read.tr4.b64"(%arg71) : (!llvm.ptr<3>) -> vector<2xi32>
    %30 = "rocdl.ds.read.tr6.b96"(%arg71) : (!llvm.ptr<3>) -> vector<3xi32>
    %31 = "rocdl.ds.read.tr8.b64"(%arg71) : (!llvm.ptr<3>) -> vector<2xi32>
    %32 = "rocdl.ds.read.tr16.b64"(%arg71) : (!llvm.ptr<3>) -> vector<4xf16>
    %33 = "rocdl.ds.read.tr16.b64"(%arg71) : (!llvm.ptr<3>) -> vector<4xbf16>
    "llvm.return"(%32) : (vector<4xf16>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.global.store.async.from.lds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg69: !llvm.ptr<1>, %arg70: !llvm.ptr<3>):
    "rocdl.global.store.async.from.lds.b8"(%arg69, %arg70) <{aux = 0 : i32, offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "rocdl.global.store.async.from.lds.b32"(%arg69, %arg70) <{aux = 0 : i32, offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "rocdl.global.store.async.from.lds.b64"(%arg69, %arg70) <{aux = 0 : i32, offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "rocdl.global.store.async.from.lds.b128"(%arg69, %arg70) <{aux = 0 : i32, offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, ptr<3>, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.cluster.load.async.to.lds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg66: !llvm.ptr<1>, %arg67: !llvm.ptr<3>, %arg68: i32):
    "rocdl.cluster.load.async.to.lds.b8"(%arg66, %arg67, %arg68) <{cpol = 0 : i32, offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> ()
    "rocdl.cluster.load.async.to.lds.b32"(%arg66, %arg67, %arg68) <{cpol = 0 : i32, offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> ()
    "rocdl.cluster.load.async.to.lds.b64"(%arg66, %arg67, %arg68) <{cpol = 0 : i32, offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> ()
    "rocdl.cluster.load.async.to.lds.b128"(%arg66, %arg67, %arg68) <{cpol = 0 : i32, offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<8xf32> (vector<2xi32>, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.wmma.fp8", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg64: vector<2xi32>, %arg65: vector<8xf32>):
    %25 = "rocdl.wmma.f32.16x16x16.fp8_fp8"(%arg64, %arg64, %arg65) : (vector<2xi32>, vector<2xi32>, vector<8xf32>) -> vector<8xf32>
    %26 = "rocdl.wmma.f32.16x16x16.fp8_bf8"(%arg64, %arg64, %arg65) : (vector<2xi32>, vector<2xi32>, vector<8xf32>) -> vector<8xf32>
    %27 = "rocdl.wmma.f32.16x16x16.bf8_bf8"(%arg64, %arg64, %arg65) : (vector<2xi32>, vector<2xi32>, vector<8xf32>) -> vector<8xf32>
    %28 = "rocdl.wmma.f32.16x16x16.bf8_fp8"(%arg64, %arg64, %arg65) : (vector<2xi32>, vector<2xi32>, vector<8xf32>) -> vector<8xf32>
    "llvm.return"(%25) : (vector<8xf32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, i32, i32, i32, f32, vector<2xf32>, vector<4xf32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg57: !llvm.ptr<8>, %arg58: i32, %arg59: i32, %arg60: i32, %arg61: f32, %arg62: vector<2xf32>, %arg63: vector<4xf32>):
    %20 = "rocdl.raw.ptr.buffer.load"(%arg57, %arg58, %arg59) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> f32
    %21 = "rocdl.raw.ptr.buffer.load"(%arg57, %arg58, %arg59) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> vector<2xf32>
    %22 = "rocdl.raw.ptr.buffer.load"(%arg57, %arg58, %arg59) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> vector<4xf32>
    "rocdl.raw.ptr.buffer.store"(%arg61, %arg57, %arg58, %arg59) <{aux = 0 : i32}> : (f32, !llvm.ptr<8>, i32, i32) -> ()
    "rocdl.raw.ptr.buffer.store"(%arg62, %arg57, %arg58, %arg59) <{aux = 0 : i32}> : (vector<2xf32>, !llvm.ptr<8>, i32, i32) -> ()
    "rocdl.raw.ptr.buffer.store"(%arg63, %arg57, %arg58, %arg58) <{aux = 0 : i32}> : (vector<4xf32>, !llvm.ptr<8>, i32, i32) -> ()
    %23 = "rocdl.raw.ptr.buffer.atomic.fadd"(%arg61, %arg57, %arg58, %arg59) <{aux = 0 : i32}> : (f32, !llvm.ptr<8>, i32, i32) -> f32
    %24 = "rocdl.raw.ptr.buffer.atomic.fmax"(%arg61, %arg57, %arg58, %arg59) <{aux = 0 : i32}> : (f32, !llvm.ptr<8>, i32, i32) -> f32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, i32, i32, i32, i32, vector<2xi32>, vector<4xi32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.i32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg50: !llvm.ptr<8>, %arg51: i32, %arg52: i32, %arg53: i32, %arg54: i32, %arg55: vector<2xi32>, %arg56: vector<4xi32>):
    %17 = "rocdl.raw.ptr.buffer.atomic.smax"(%arg54, %arg50, %arg51, %arg52) <{aux = 0 : i32}> : (i32, !llvm.ptr<8>, i32, i32) -> i32
    %18 = "rocdl.raw.ptr.buffer.atomic.umin"(%arg54, %arg50, %arg51, %arg52) <{aux = 0 : i32}> : (i32, !llvm.ptr<8>, i32, i32) -> i32
    %19 = "rocdl.raw.ptr.buffer.atomic.cmpswap"(%arg54, %arg54, %arg50, %arg51, %arg52) <{aux = 0 : i32}> : (i32, i32, !llvm.ptr<8>, i32, i32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<4xi32>, i32, i32, i32, ptr<1>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.cachepolicy.enums", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg45: vector<4xi32>, %arg46: i32, %arg47: i32, %arg48: i32, %arg49: !llvm.ptr<1>):
    %13 = "rocdl.raw.buffer.load"(%arg45, %arg46, %arg47) <{aux = #rocdl<pre_gfx12_cache_policy glc|slc>}> : (vector<4xi32>, i32, i32) -> i32
    %14 = "rocdl.raw.buffer.load"(%arg45, %arg46, %arg47) <{aux = #rocdl<gfx942_cache_policy sc0|nt>}> : (vector<4xi32>, i32, i32) -> i32
    "rocdl.global.prefetch"(%arg49) <{cachePolicy = #rocdl<gfx12_cache_policy nt_rt|scope_se>}> : (!llvm.ptr<1>) -> ()
    "rocdl.global.prefetch"(%arg49) <{cachePolicy = #rocdl<gfx12_cache_policy scope_sys|scal>}> : (!llvm.ptr<1>) -> ()
    %15 = "rocdl.raw.buffer.atomic.smax"(%arg48, %arg45, %arg46, %arg47) <{aux = #rocdl<gfx12_atomic_cache_policy nv>}> : (i32, vector<4xi32>, i32, i32) -> i32
    %16 = "rocdl.raw.buffer.atomic.smax"(%arg48, %arg45, %arg46, %arg47) <{aux = 2 : i32}> : (i32, vector<4xi32>, i32, i32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i64)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.atomic.barriers.arrive", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg43: !llvm.ptr<3>, %arg44: i64):
    "rocdl.ds.atomic.async.barrier.arrive.b64"(%arg43) : (!llvm.ptr<3>) -> ()
    %12 = "rocdl.ds.atomic.barrier.arrive.rtn.b64"(%arg43, %arg44) : (!llvm.ptr<3>, i64) -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, ptr<3>, i32, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.load.lds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg36: !llvm.ptr<8>, %arg37: !llvm.ptr<3>, %arg38: i32, %arg39: i32, %arg40: i32, %arg41: i32, %arg42: i32):
    "rocdl.raw.ptr.buffer.load.lds"(%arg36, %arg37, %arg38, %arg39, %arg40, %arg41) <{aux = 0 : i32}> : (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, ptr<3>, i32, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.load.async.lds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg29: !llvm.ptr<8>, %arg30: !llvm.ptr<3>, %arg31: i32, %arg32: i32, %arg33: i32, %arg34: i32, %arg35: i32):
    "rocdl.raw.ptr.buffer.load.async.lds"(%arg29, %arg30, %arg31, %arg32, %arg33, %arg34) <{aux = 0 : i32}> : (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.lane_id", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %8 = "llvm.mlir.constant"() <{value = -1 : i32}> : () -> i32
    %9 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %10 = "rocdl.mbcnt.lo"(%8, %9) <{res_attrs = [{llvm.noundef, llvm.range = #llvm.constant_range<i32, 0, 32>}]}> : (i32, i32) -> i32
    %11 = "rocdl.mbcnt.hi"(%8, %10) <{res_attrs = [{llvm.noundef, llvm.range = #llvm.constant_range<i32, 0, 64>}]}> : (i32, i32) -> i32
    "llvm.return"(%11) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "rocdl.barrier"}> ({
    "rocdl.barrier"() : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "rocdl_iglp_opt"}> ({
    "rocdl.iglp.opt"() <{variant = 0 : i32}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "rocdl.setprio"}> ({
    "rocdl.s.setprio"() <{priority = 0 : i16}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "rocdl.wave_barrier"}> ({
    "rocdl.wave.barrier"() : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i1)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.ballot32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg28: i1):
    %7 = "rocdl.ballot"(%arg28) : (i1) -> i32
    "llvm.return"(%7) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.flat.prefetch", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg27: !llvm.ptr):
    "rocdl.flat.prefetch"(%arg27) <{cachePolicy = 0 : i32}> : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32, f32) -> f32, sym_name = "rocdl.fmed3.scalar"}> ({
  ^bb0(%arg24: f32, %arg25: f32, %arg26: f32):
    %6 = "rocdl.fmed3"(%arg24, %arg25, %arg26) : (f32, f32, f32) -> f32
    "llvm.return"(%6) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.global.load.lds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg22: !llvm.ptr<1>, %arg23: !llvm.ptr<3>):
    "rocdl.global.load.lds"(%arg22, %arg23) <{aux = 0 : i32, offset = 0 : i32, size = 4 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "rocdl_sched_group_barrier"}> ({
    "rocdl.sched.group.barrier"() <{groupId = 0 : i32, mask = #rocdl<sched_group_mask mfma_wmma>, size = 1 : i32}> : () -> ()
    "rocdl.sched.group.barrier"() <{groupId = 3 : i32, mask = #rocdl<sched_group_mask ldsdma>, size = 2 : i32}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "rocdl.sched_barrier"}> ({
    "rocdl.sched.barrier"() <{mask = #rocdl<sched_group_mask none>}> : () -> ()
    "rocdl.sched.barrier"() <{mask = #rocdl<sched_group_mask valu|all_vmem>}> : () -> ()
    "rocdl.sched.barrier"() <{mask = #rocdl<sched_group_mask ldsdma>}> : () -> ()
    "rocdl.sched.barrier"() <{mask = #rocdl<sched_group_mask all>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<7>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.load.async.to.lds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg20: !llvm.ptr<7>, %arg21: !llvm.ptr<3>):
    "rocdl.load.async.to.lds"(%arg20, %arg21) <{aux = 0 : i32, offset = 0 : i32, size = 4 : i32}> : (!llvm.ptr<7>, !llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.bpermute", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg19: i32):
    %4 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
    %5 = "rocdl.ds_bpermute"(%4, %arg19) : (i32, i32) -> i32
    "llvm.return"(%5) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.global.load.async.lds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg17: !llvm.ptr<1>, %arg18: !llvm.ptr<3>):
    "rocdl.global.load.async.lds"(%arg17, %arg18) <{aux = 0 : i32, offset = 0 : i32, size = 4 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.swizzle", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg16: i32):
    %2 = "llvm.mlir.constant"() <{value = 100 : i32}> : () -> i32
    %3 = "rocdl.ds_swizzle"(%arg16, %2) : (i32, i32) -> i32
    "llvm.return"(%3) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xf16> (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_16bit_packed_floats", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg14: f32, %arg15: f32):
    %1 = "rocdl.cvt.pkrtz"(%arg14, %arg15) : (f32, f32) -> vector<2xf16>
    "llvm.return"(%1) : (vector<2xf16>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr<7> (ptr<1>, i16, i64, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.make.buffer.rsrc.p7.p1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg10: !llvm.ptr<1>, %arg11: i16, %arg12: i64, %arg13: i32):
    %0 = "rocdl.make.buffer.rsrc"(%arg10, %arg11, %arg12, %arg13) : (!llvm.ptr<1>, i16, i64, i32) -> !llvm.ptr<7>
    "llvm.return"(%0) : (!llvm.ptr<7>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<4xi32>, vector<8xi32>, vector<4xi32>, vector<4xi32>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.tensor.load.to.lds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg5: vector<4xi32>, %arg6: vector<8xi32>, %arg7: vector<4xi32>, %arg8: vector<4xi32>, %arg9: vector<8xi32>):
    "rocdl.tensor.load.to.lds"(%arg5, %arg6, %arg7, %arg8, %arg9) <{cachePolicy = 0 : i32}> : (vector<4xi32>, vector<8xi32>, vector<4xi32>, vector<4xi32>, vector<8xi32>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<4xi32>, vector<8xi32>, vector<4xi32>, vector<4xi32>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.tensor.store.from.lds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<4xi32>, %arg1: vector<8xi32>, %arg2: vector<4xi32>, %arg3: vector<4xi32>, %arg4: vector<8xi32>):
    "rocdl.tensor.store.from.lds"(%arg0, %arg1, %arg2, %arg3, %arg4) <{cachePolicy = 0 : i32}> : (vector<4xi32>, vector<8xi32>, vector<4xi32>, vector<4xi32>, vector<8xi32>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_24 {
            input: r#"func.func @f(%a0: f32) {
  %r = "rocdl.exp"(%a0) : (f32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32) {
    %0 = rocdl.exp %arg0 f32 -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32):
    %0 = "rocdl.exp"(%arg0) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_25 {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "rocdl.update.dpp"(%a0, %a1) <{dppCtrl = 0 : i32, rowMask = 0 : i32, bankMask = 0 : i32, boundCtrl = 0 : i1}> : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = rocdl.update.dpp %arg0, %arg1 with 0, 0, 0, false : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "rocdl.update.dpp"(%arg0, %arg1) <{bankMask = 0 : i32, boundCtrl = false, dppCtrl = 0 : i32, rowMask = 0 : i32}> : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rocdl_dialect_cover_26 {
            input: r#"llvm.func @f(%a: i64, %b: i64, %c: vector<16xf32>) -> vector<16xf32> {
  %r = rocdl.mfma.f32.32x32x16.fp8.fp8 %a, %b, %c, 0, 0, none : (i64, i64, vector<16xf32>) -> vector<16xf32>
  llvm.return %r : vector<16xf32>
}
"#,
            custom: r#"module {
  llvm.func @f(%arg0: i64, %arg1: i64, %arg2: vector<16xf32>) -> vector<16xf32> {
    %0 = rocdl.mfma.f32.32x32x16.fp8.fp8 %arg0, %arg1, %arg2, 0, 0, none : (i64, i64, vector<16xf32>) -> vector<16xf32>
    llvm.return %0 : vector<16xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<16xf32> (i64, i64, vector<16xf32>)>, linkage = #llvm.linkage<external>, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i64, %arg1: i64, %arg2: vector<16xf32>):
    %0 = "rocdl.mfma.f32.32x32x16.fp8.fp8"(%arg0, %arg1, %arg2) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i64, i64, vector<16xf32>) -> vector<16xf32>
    "llvm.return"(%0) : (vector<16xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
