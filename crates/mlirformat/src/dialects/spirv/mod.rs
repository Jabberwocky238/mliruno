//! The `spirv` dialect, as upstream's `SPIRVOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::op as hand;

use crate::op::named;
use crate::op::str_of;
use crate::op::visible;
use crate::Attribute;
use crate::op::Op;
use crate::Str;
use crate::mlir;
use crate::parse::Parser;
use crate::parse::R;
use crate::print::Printer;
use crate::spirv;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use crate::op::Content;
use crate::Extended;
use crate::Type;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::ValueId;

mod _syntax;
pub use _syntax::*;
mod _types;
pub use _types::*;
mod _availability;
mod _availability_tables;
pub use _availability::{availability, enum_class, enum_mnemonic, enum_text, enum_value, implied_capabilities, Availability};
mod access_chain;
pub use access_chain::*;
mod all;
pub use all::*;
mod any;
pub use any::*;
mod arm_graph;
pub use arm_graph::*;
mod arm_graph_constant;
pub use arm_graph_constant::*;
mod arm_graph_entry_point;
pub use arm_graph_entry_point::*;
mod arm_graph_outputs;
pub use arm_graph_outputs::*;
mod atomic_and;
pub use atomic_and::*;
mod atomic_compare_exchange;
pub use atomic_compare_exchange::*;
mod atomic_compare_exchange_weak;
pub use atomic_compare_exchange_weak::*;
mod atomic_exchange;
pub use atomic_exchange::*;
mod atomic_i_add;
pub use atomic_i_add::*;
mod atomic_i_decrement;
pub use atomic_i_decrement::*;
mod atomic_i_increment;
pub use atomic_i_increment::*;
mod atomic_i_sub;
pub use atomic_i_sub::*;
mod atomic_load;
pub use atomic_load::*;
mod atomic_or;
pub use atomic_or::*;
mod atomic_s_max;
pub use atomic_s_max::*;
mod atomic_s_min;
pub use atomic_s_min::*;
mod atomic_store;
pub use atomic_store::*;
mod atomic_u_max;
pub use atomic_u_max::*;
mod atomic_u_min;
pub use atomic_u_min::*;
mod atomic_xor;
pub use atomic_xor::*;
mod bit_count;
pub use bit_count::*;
mod bit_field_insert;
pub use bit_field_insert::*;
mod bit_field_s_extract;
pub use bit_field_s_extract::*;
mod bit_field_u_extract;
pub use bit_field_u_extract::*;
mod bit_reverse;
pub use bit_reverse::*;
mod bitcast;
pub use bitcast::*;
mod bitwise_and;
pub use bitwise_and::*;
mod bitwise_or;
pub use bitwise_or::*;
mod bitwise_xor;
pub use bitwise_xor::*;
mod branch;
pub use branch::*;
mod branch_conditional;
pub use branch_conditional::*;
mod cl_acos;
pub use cl_acos::*;
mod cl_acosh;
pub use cl_acosh::*;
mod cl_asin;
pub use cl_asin::*;
mod cl_asinh;
pub use cl_asinh::*;
mod cl_atan;
pub use cl_atan::*;
mod cl_atan2;
pub use cl_atan2::*;
mod cl_atanh;
pub use cl_atanh::*;
mod cl_cbrt;
pub use cl_cbrt::*;
mod cl_ceil;
pub use cl_ceil::*;
mod cl_clz;
pub use cl_clz::*;
mod cl_copysign;
pub use cl_copysign::*;
mod cl_cos;
pub use cl_cos::*;
mod cl_cosh;
pub use cl_cosh::*;
mod cl_erf;
pub use cl_erf::*;
mod cl_erfc;
pub use cl_erfc::*;
mod cl_exp;
pub use cl_exp::*;
mod cl_exp10;
pub use cl_exp10::*;
mod cl_exp2;
pub use cl_exp2::*;
mod cl_expm1;
pub use cl_expm1::*;
mod cl_fabs;
pub use cl_fabs::*;
mod cl_fdim;
pub use cl_fdim::*;
mod cl_floor;
pub use cl_floor::*;
mod cl_fma;
pub use cl_fma::*;
mod cl_fmax;
pub use cl_fmax::*;
mod cl_fmin;
pub use cl_fmin::*;
mod cl_fmod;
pub use cl_fmod::*;
mod cl_hypot;
pub use cl_hypot::*;
mod cl_ldexp;
pub use cl_ldexp::*;
mod cl_log;
pub use cl_log::*;
mod cl_log10;
pub use cl_log10::*;
mod cl_log1p;
pub use cl_log1p::*;
mod cl_log2;
pub use cl_log2::*;
mod cl_mix;
pub use cl_mix::*;
mod cl_pow;
pub use cl_pow::*;
mod cl_pown;
pub use cl_pown::*;
mod cl_printf;
pub use cl_printf::*;
mod cl_rint;
pub use cl_rint::*;
mod cl_rootn;
pub use cl_rootn::*;
mod cl_round;
pub use cl_round::*;
mod cl_rsqrt;
pub use cl_rsqrt::*;
mod cl_s_abs;
pub use cl_s_abs::*;
mod cl_s_max;
pub use cl_s_max::*;
mod cl_s_min;
pub use cl_s_min::*;
mod cl_sin;
pub use cl_sin::*;
mod cl_sinh;
pub use cl_sinh::*;
mod cl_sqrt;
pub use cl_sqrt::*;
mod cl_tan;
pub use cl_tan::*;
mod cl_tanh;
pub use cl_tanh::*;
mod cl_trunc;
pub use cl_trunc::*;
mod cl_u_max;
pub use cl_u_max::*;
mod cl_u_min;
pub use cl_u_min::*;
mod composite_construct;
pub use composite_construct::*;
mod composite_extract;
pub use composite_extract::*;
mod composite_insert;
pub use composite_insert::*;
mod constant;
pub use constant::*;
mod control_barrier;
pub use control_barrier::*;
mod convert_f_to_s;
pub use convert_f_to_s::*;
mod convert_f_to_u;
pub use convert_f_to_u::*;
mod convert_ptr_to_u;
pub use convert_ptr_to_u::*;
mod convert_s_to_f;
pub use convert_s_to_f::*;
mod convert_u_to_f;
pub use convert_u_to_f::*;
mod convert_u_to_ptr;
pub use convert_u_to_ptr::*;
mod copy_memory;
pub use copy_memory::*;
mod dot;
pub use dot::*;
mod emit_vertex;
pub use emit_vertex::*;
mod end_primitive;
pub use end_primitive::*;
mod entry_point;
pub use entry_point::*;
mod execution_mode;
pub use execution_mode::*;
mod execution_mode_id;
pub use execution_mode_id::*;
mod experimental_ml_call;
pub use experimental_ml_call::*;
mod ext_atomic_f_add;
pub use ext_atomic_f_add::*;
mod ext_constant_composite_replicate;
pub use ext_constant_composite_replicate::*;
mod ext_emit_mesh_tasks;
pub use ext_emit_mesh_tasks::*;
mod ext_set_mesh_outputs;
pub use ext_set_mesh_outputs::*;
mod ext_spec_constant_composite_replicate;
pub use ext_spec_constant_composite_replicate::*;
mod f_add;
pub use f_add::*;
mod f_convert;
pub use f_convert::*;
mod f_div;
pub use f_div::*;
mod f_mod;
pub use f_mod::*;
mod f_mul;
pub use f_mul::*;
mod f_negate;
pub use f_negate::*;
mod f_ord_equal;
pub use f_ord_equal::*;
mod f_ord_greater_than;
pub use f_ord_greater_than::*;
mod f_ord_greater_than_equal;
pub use f_ord_greater_than_equal::*;
mod f_ord_less_than;
pub use f_ord_less_than::*;
mod f_ord_less_than_equal;
pub use f_ord_less_than_equal::*;
mod f_ord_not_equal;
pub use f_ord_not_equal::*;
mod f_rem;
pub use f_rem::*;
mod f_sub;
pub use f_sub::*;
mod f_unord_equal;
pub use f_unord_equal::*;
mod f_unord_greater_than;
pub use f_unord_greater_than::*;
mod f_unord_greater_than_equal;
pub use f_unord_greater_than_equal::*;
mod f_unord_less_than;
pub use f_unord_less_than::*;
mod f_unord_less_than_equal;
pub use f_unord_less_than_equal::*;
mod f_unord_not_equal;
pub use f_unord_not_equal::*;
mod func;
pub use func::*;
mod function_call;
pub use function_call::*;
mod generic_cast_to_ptr;
pub use generic_cast_to_ptr::*;
mod generic_cast_to_ptr_explicit;
pub use generic_cast_to_ptr_explicit::*;
mod gl_acos;
pub use gl_acos::*;
mod gl_acosh;
pub use gl_acosh::*;
mod gl_asin;
pub use gl_asin::*;
mod gl_asinh;
pub use gl_asinh::*;
mod gl_atan;
pub use gl_atan::*;
mod gl_atan2;
pub use gl_atan2::*;
mod gl_atanh;
pub use gl_atanh::*;
mod gl_ceil;
pub use gl_ceil::*;
mod gl_cos;
pub use gl_cos::*;
mod gl_cosh;
pub use gl_cosh::*;
mod gl_cross;
pub use gl_cross::*;
mod gl_degrees;
pub use gl_degrees::*;
mod gl_distance;
pub use gl_distance::*;
mod gl_exp;
pub use gl_exp::*;
mod gl_exp2;
pub use gl_exp2::*;
mod gl_f_abs;
pub use gl_f_abs::*;
mod gl_f_clamp;
pub use gl_f_clamp::*;
mod gl_f_max;
pub use gl_f_max::*;
mod gl_f_min;
pub use gl_f_min::*;
mod gl_f_mix;
pub use gl_f_mix::*;
mod gl_f_sign;
pub use gl_f_sign::*;
mod gl_find_i_lsb;
pub use gl_find_i_lsb::*;
mod gl_find_s_msb;
pub use gl_find_s_msb::*;
mod gl_find_u_msb;
pub use gl_find_u_msb::*;
mod gl_floor;
pub use gl_floor::*;
mod gl_fma;
pub use gl_fma::*;
mod gl_fract;
pub use gl_fract::*;
mod gl_frexp_struct;
pub use gl_frexp_struct::*;
mod gl_inverse_sqrt;
pub use gl_inverse_sqrt::*;
mod gl_ldexp;
pub use gl_ldexp::*;
mod gl_length;
pub use gl_length::*;
mod gl_log;
pub use gl_log::*;
mod gl_log2;
pub use gl_log2::*;
mod gl_n_clamp;
pub use gl_n_clamp::*;
mod gl_n_max;
pub use gl_n_max::*;
mod gl_n_min;
pub use gl_n_min::*;
mod gl_normalize;
pub use gl_normalize::*;
mod gl_pack_half2x16;
pub use gl_pack_half2x16::*;
mod gl_pack_snorm4x8;
pub use gl_pack_snorm4x8::*;
mod gl_pow;
pub use gl_pow::*;
mod gl_radians;
pub use gl_radians::*;
mod gl_reflect;
pub use gl_reflect::*;
mod gl_round;
pub use gl_round::*;
mod gl_round_even;
pub use gl_round_even::*;
mod gl_s_abs;
pub use gl_s_abs::*;
mod gl_s_clamp;
pub use gl_s_clamp::*;
mod gl_s_max;
pub use gl_s_max::*;
mod gl_s_min;
pub use gl_s_min::*;
mod gl_s_sign;
pub use gl_s_sign::*;
mod gl_sin;
pub use gl_sin::*;
mod gl_sinh;
pub use gl_sinh::*;
mod gl_smooth_step;
pub use gl_smooth_step::*;
mod gl_sqrt;
pub use gl_sqrt::*;
mod gl_step;
pub use gl_step::*;
mod gl_tan;
pub use gl_tan::*;
mod gl_tanh;
pub use gl_tanh::*;
mod gl_trunc;
pub use gl_trunc::*;
mod gl_u_clamp;
pub use gl_u_clamp::*;
mod gl_u_max;
pub use gl_u_max::*;
mod gl_u_min;
pub use gl_u_min::*;
mod gl_unpack_half2x16;
pub use gl_unpack_half2x16::*;
mod gl_unpack_snorm4x8;
pub use gl_unpack_snorm4x8::*;
mod global_variable;
pub use global_variable::*;
mod group_broadcast;
pub use group_broadcast::*;
mod group_f_add;
pub use group_f_add::*;
mod group_f_max;
pub use group_f_max::*;
mod group_f_min;
pub use group_f_min::*;
mod group_i_add;
pub use group_i_add::*;
mod group_non_uniform_all;
pub use group_non_uniform_all::*;
mod group_non_uniform_all_equal;
pub use group_non_uniform_all_equal::*;
mod group_non_uniform_any;
pub use group_non_uniform_any::*;
mod group_non_uniform_ballot;
pub use group_non_uniform_ballot::*;
mod group_non_uniform_ballot_bit_count;
pub use group_non_uniform_ballot_bit_count::*;
mod group_non_uniform_ballot_find_lsb;
pub use group_non_uniform_ballot_find_lsb::*;
mod group_non_uniform_ballot_find_msb;
pub use group_non_uniform_ballot_find_msb::*;
mod group_non_uniform_bitwise_and;
pub use group_non_uniform_bitwise_and::*;
mod group_non_uniform_bitwise_or;
pub use group_non_uniform_bitwise_or::*;
mod group_non_uniform_bitwise_xor;
pub use group_non_uniform_bitwise_xor::*;
mod group_non_uniform_broadcast;
pub use group_non_uniform_broadcast::*;
mod group_non_uniform_broadcast_first;
pub use group_non_uniform_broadcast_first::*;
mod group_non_uniform_elect;
pub use group_non_uniform_elect::*;
mod group_non_uniform_f_add;
pub use group_non_uniform_f_add::*;
mod group_non_uniform_f_max;
pub use group_non_uniform_f_max::*;
mod group_non_uniform_f_min;
pub use group_non_uniform_f_min::*;
mod group_non_uniform_f_mul;
pub use group_non_uniform_f_mul::*;
mod group_non_uniform_i_add;
pub use group_non_uniform_i_add::*;
mod group_non_uniform_i_mul;
pub use group_non_uniform_i_mul::*;
mod group_non_uniform_logical_and;
pub use group_non_uniform_logical_and::*;
mod group_non_uniform_logical_or;
pub use group_non_uniform_logical_or::*;
mod group_non_uniform_logical_xor;
pub use group_non_uniform_logical_xor::*;
mod group_non_uniform_quad_swap;
pub use group_non_uniform_quad_swap::*;
mod group_non_uniform_rotate_khr;
pub use group_non_uniform_rotate_khr::*;
mod group_non_uniform_s_max;
pub use group_non_uniform_s_max::*;
mod group_non_uniform_s_min;
pub use group_non_uniform_s_min::*;
mod group_non_uniform_shuffle;
pub use group_non_uniform_shuffle::*;
mod group_non_uniform_shuffle_down;
pub use group_non_uniform_shuffle_down::*;
mod group_non_uniform_shuffle_up;
pub use group_non_uniform_shuffle_up::*;
mod group_non_uniform_shuffle_xor;
pub use group_non_uniform_shuffle_xor::*;
mod group_non_uniform_u_max;
pub use group_non_uniform_u_max::*;
mod group_non_uniform_u_min;
pub use group_non_uniform_u_min::*;
mod group_s_max;
pub use group_s_max::*;
mod group_s_min;
pub use group_s_min::*;
mod group_u_max;
pub use group_u_max::*;
mod group_u_min;
pub use group_u_min::*;
mod i_add;
pub use i_add::*;
mod i_add_carry;
pub use i_add_carry::*;
mod i_equal;
pub use i_equal::*;
mod i_mul;
pub use i_mul::*;
mod i_not_equal;
pub use i_not_equal::*;
mod i_sub;
pub use i_sub::*;
mod i_sub_borrow;
pub use i_sub_borrow::*;
mod image;
pub use image::*;
mod image_dref_gather;
pub use image_dref_gather::*;
mod image_fetch;
pub use image_fetch::*;
mod image_query_size;
pub use image_query_size::*;
mod image_read;
pub use image_read::*;
mod image_sample_explicit_lod;
pub use image_sample_explicit_lod::*;
mod image_sample_implicit_lod;
pub use image_sample_implicit_lod::*;
mod image_sample_proj_dref_implicit_lod;
pub use image_sample_proj_dref_implicit_lod::*;
mod image_write;
pub use image_write::*;
mod in_bounds_ptr_access_chain;
pub use in_bounds_ptr_access_chain::*;
mod intel_control_barrier_arrive;
pub use intel_control_barrier_arrive::*;
mod intel_control_barrier_wait;
pub use intel_control_barrier_wait::*;
mod intel_convert_bf16_to_f;
pub use intel_convert_bf16_to_f::*;
mod intel_convert_f_to_bf16;
pub use intel_convert_f_to_bf16::*;
mod intel_masked_gather;
pub use intel_masked_gather::*;
mod intel_masked_scatter;
pub use intel_masked_scatter::*;
mod intel_round_f_to_tf32;
pub use intel_round_f_to_tf32::*;
mod intel_subgroup_block_read;
pub use intel_subgroup_block_read::*;
mod intel_subgroup_block_write;
pub use intel_subgroup_block_write::*;
mod is_finite;
pub use is_finite::*;
mod is_inf;
pub use is_inf::*;
mod is_nan;
pub use is_nan::*;
mod is_normal;
pub use is_normal::*;
mod khr_assume_true;
pub use khr_assume_true::*;
mod khr_cooperative_matrix_length;
pub use khr_cooperative_matrix_length::*;
mod khr_cooperative_matrix_load;
pub use khr_cooperative_matrix_load::*;
mod khr_cooperative_matrix_mul_add;
pub use khr_cooperative_matrix_mul_add::*;
mod khr_cooperative_matrix_store;
pub use khr_cooperative_matrix_store::*;
mod khr_expect;
pub use khr_expect::*;
mod khr_group_f_mul;
pub use khr_group_f_mul::*;
mod khr_group_i_mul;
pub use khr_group_i_mul::*;
mod khr_subgroup_ballot;
pub use khr_subgroup_ballot::*;
mod kill;
pub use kill::*;
mod load;
pub use load::*;
mod logical_and;
pub use logical_and::*;
mod logical_equal;
pub use logical_equal::*;
mod logical_not;
pub use logical_not::*;
mod logical_not_equal;
pub use logical_not_equal::*;
mod logical_or;
pub use logical_or::*;
mod matrix_times_matrix;
pub use matrix_times_matrix::*;
mod matrix_times_scalar;
pub use matrix_times_scalar::*;
mod matrix_times_vector;
pub use matrix_times_vector::*;
mod memory_barrier;
pub use memory_barrier::*;
mod memory_named_barrier;
pub use memory_named_barrier::*;
mod mlir_addressof;
pub use mlir_addressof::*;
mod mlir_loop;
pub use mlir_loop::*;
mod mlir_merge;
pub use mlir_merge::*;
mod mlir_referenceof;
pub use mlir_referenceof::*;
mod mlir_selection;
pub use mlir_selection::*;
mod mlir_yield;
pub use mlir_yield::*;
mod module;
pub use module::*;
mod named_barrier_initialize;
pub use named_barrier_initialize::*;
mod not;
pub use not::*;
mod ordered;
pub use ordered::*;
mod outer_product;
pub use outer_product::*;
mod ptr_access_chain;
pub use ptr_access_chain::*;
mod ptr_cast_to_generic;
pub use ptr_cast_to_generic::*;
mod r#return;
pub use r#return::*;
mod return_value;
pub use return_value::*;
mod s_convert;
pub use s_convert::*;
mod s_div;
pub use s_div::*;
mod s_dot;
pub use s_dot::*;
mod s_dot_acc_sat;
pub use s_dot_acc_sat::*;
mod s_greater_than;
pub use s_greater_than::*;
mod s_greater_than_equal;
pub use s_greater_than_equal::*;
mod s_less_than;
pub use s_less_than::*;
mod s_less_than_equal;
pub use s_less_than_equal::*;
mod s_mod;
pub use s_mod::*;
mod s_mul_extended;
pub use s_mul_extended::*;
mod s_negate;
pub use s_negate::*;
mod s_rem;
pub use s_rem::*;
mod sampled_image;
pub use sampled_image::*;
mod select;
pub use select::*;
mod shift_left_logical;
pub use shift_left_logical::*;
mod shift_right_arithmetic;
pub use shift_right_arithmetic::*;
mod shift_right_logical;
pub use shift_right_logical::*;
mod spec_constant;
pub use spec_constant::*;
mod spec_constant_composite;
pub use spec_constant_composite::*;
mod spec_constant_operation;
pub use spec_constant_operation::*;
mod store;
pub use store::*;
mod su_dot;
pub use su_dot::*;
mod su_dot_acc_sat;
pub use su_dot_acc_sat::*;
mod switch;
pub use switch::*;
mod tosa_abs;
pub use tosa_abs::*;
mod tosa_add;
pub use tosa_add::*;
mod tosa_arg_max;
pub use tosa_arg_max::*;
mod tosa_arithmetic_right_shift;
pub use tosa_arithmetic_right_shift::*;
mod tosa_avg_pool2_d;
pub use tosa_avg_pool2_d::*;
mod tosa_bitwise_and;
pub use tosa_bitwise_and::*;
mod tosa_bitwise_not;
pub use tosa_bitwise_not::*;
mod tosa_bitwise_or;
pub use tosa_bitwise_or::*;
mod tosa_bitwise_xor;
pub use tosa_bitwise_xor::*;
mod tosa_cast;
pub use tosa_cast::*;
mod tosa_ceil;
pub use tosa_ceil::*;
mod tosa_clamp;
pub use tosa_clamp::*;
mod tosa_clz;
pub use tosa_clz::*;
mod tosa_concat;
pub use tosa_concat::*;
mod tosa_conv2_d;
pub use tosa_conv2_d::*;
mod tosa_conv3_d;
pub use tosa_conv3_d::*;
mod tosa_cos;
pub use tosa_cos::*;
mod tosa_depthwise_conv2_d;
pub use tosa_depthwise_conv2_d::*;
mod tosa_equal;
pub use tosa_equal::*;
mod tosa_erf;
pub use tosa_erf::*;
mod tosa_exp;
pub use tosa_exp::*;
mod tosa_fft2_d;
pub use tosa_fft2_d::*;
mod tosa_floor;
pub use tosa_floor::*;
mod tosa_gather;
pub use tosa_gather::*;
mod tosa_greater;
pub use tosa_greater::*;
mod tosa_greater_equal;
pub use tosa_greater_equal::*;
mod tosa_int_div;
pub use tosa_int_div::*;
mod tosa_log;
pub use tosa_log::*;
mod tosa_logical_and;
pub use tosa_logical_and::*;
mod tosa_logical_left_shift;
pub use tosa_logical_left_shift::*;
mod tosa_logical_not;
pub use tosa_logical_not::*;
mod tosa_logical_or;
pub use tosa_logical_or::*;
mod tosa_logical_right_shift;
pub use tosa_logical_right_shift::*;
mod tosa_logical_xor;
pub use tosa_logical_xor::*;
mod tosa_mat_mul;
pub use tosa_mat_mul::*;
mod tosa_max_pool2_d;
pub use tosa_max_pool2_d::*;
mod tosa_maximum;
pub use tosa_maximum::*;
mod tosa_minimum;
pub use tosa_minimum::*;
mod tosa_mul;
pub use tosa_mul::*;
mod tosa_negate;
pub use tosa_negate::*;
mod tosa_pad;
pub use tosa_pad::*;
mod tosa_pow;
pub use tosa_pow::*;
mod tosa_reciprocal;
pub use tosa_reciprocal::*;
mod tosa_reduce_all;
pub use tosa_reduce_all::*;
mod tosa_reduce_any;
pub use tosa_reduce_any::*;
mod tosa_reduce_max;
pub use tosa_reduce_max::*;
mod tosa_reduce_min;
pub use tosa_reduce_min::*;
mod tosa_reduce_product;
pub use tosa_reduce_product::*;
mod tosa_reduce_sum;
pub use tosa_reduce_sum::*;
mod tosa_rescale;
pub use tosa_rescale::*;
mod tosa_reshape;
pub use tosa_reshape::*;
mod tosa_resize;
pub use tosa_resize::*;
mod tosa_reverse;
pub use tosa_reverse::*;
mod tosa_rfft2_d;
pub use tosa_rfft2_d::*;
mod tosa_rsqrt;
pub use tosa_rsqrt::*;
mod tosa_scatter;
pub use tosa_scatter::*;
mod tosa_select;
pub use tosa_select::*;
mod tosa_sigmoid;
pub use tosa_sigmoid::*;
mod tosa_sin;
pub use tosa_sin::*;
mod tosa_slice;
pub use tosa_slice::*;
mod tosa_sub;
pub use tosa_sub::*;
mod tosa_table;
pub use tosa_table::*;
mod tosa_tanh;
pub use tosa_tanh::*;
mod tosa_tile;
pub use tosa_tile::*;
mod tosa_transpose;
pub use tosa_transpose::*;
mod tosa_transpose_conv2_d;
pub use tosa_transpose_conv2_d::*;
mod transpose;
pub use transpose::*;
mod u_convert;
pub use u_convert::*;
mod u_div;
pub use u_div::*;
mod u_dot;
pub use u_dot::*;
mod u_dot_acc_sat;
pub use u_dot_acc_sat::*;
mod u_greater_than;
pub use u_greater_than::*;
mod u_greater_than_equal;
pub use u_greater_than_equal::*;
mod u_less_than;
pub use u_less_than::*;
mod u_less_than_equal;
pub use u_less_than_equal::*;
mod u_mod;
pub use u_mod::*;
mod u_mul_extended;
pub use u_mul_extended::*;
mod undef;
pub use undef::*;
mod unordered;
pub use unordered::*;
mod unreachable;
pub use unreachable::*;
mod variable;
pub use variable::*;
mod vector_extract_dynamic;
pub use vector_extract_dynamic::*;
mod vector_insert_dynamic;
pub use vector_insert_dynamic::*;
mod vector_shuffle;
pub use vector_shuffle::*;
mod vector_times_matrix;
pub use vector_times_matrix::*;
mod vector_times_scalar;
pub use vector_times_scalar::*;

/// The `spirv` dialect.
#[mlir::dialect(
    "spirv",
    ops = [
        AccessChainOp<'a>,
        AddressOfOp<'a>,
        AllOp<'a>,
        AnyOp<'a>,
        AtomicAndOp<'a>,
        AtomicCompareExchangeOp<'a>,
        AtomicCompareExchangeWeakOp<'a>,
        AtomicExchangeOp<'a>,
        AtomicIAddOp<'a>,
        AtomicIDecrementOp<'a>,
        AtomicIIncrementOp<'a>,
        AtomicISubOp<'a>,
        AtomicLoadOp<'a>,
        AtomicOrOp<'a>,
        AtomicSMaxOp<'a>,
        AtomicSMinOp<'a>,
        AtomicStoreOp<'a>,
        AtomicUMaxOp<'a>,
        AtomicUMinOp<'a>,
        AtomicXorOp<'a>,
        BitCountOp<'a>,
        BitFieldInsertOp<'a>,
        BitFieldSExtractOp<'a>,
        BitFieldUExtractOp<'a>,
        BitReverseOp<'a>,
        BitcastOp<'a>,
        BitwiseAndOp<'a>,
        BitwiseOrOp<'a>,
        BitwiseXorOp<'a>,
        crate::dialects::spirv::BranchConditionalOp<'a>,
        BranchOp<'a>,
        CLAcosOp<'a>,
        CLAcoshOp<'a>,
        CLAsinOp<'a>,
        CLAsinhOp<'a>,
        CLAtan2Op<'a>,
        CLAtanOp<'a>,
        CLAtanhOp<'a>,
        CLCbrtOp<'a>,
        CLCeilOp<'a>,
        CLClzOp<'a>,
        CLCopysignOp<'a>,
        CLCosOp<'a>,
        CLCoshOp<'a>,
        CLErfOp<'a>,
        CLErfcOp<'a>,
        CLExp10Op<'a>,
        CLExp2Op<'a>,
        CLExpOp<'a>,
        CLExpm1Op<'a>,
        CLFAbsOp<'a>,
        CLFMaxOp<'a>,
        CLFMinOp<'a>,
        CLFdimOp<'a>,
        CLFloorOp<'a>,
        CLFmaOp<'a>,
        CLFmodOp<'a>,
        CLHypotOp<'a>,
        CLLdexpOp<'a>,
        CLLog10Op<'a>,
        CLLog1pOp<'a>,
        CLLog2Op<'a>,
        CLLogOp<'a>,
        CLMixOp<'a>,
        CLPowOp<'a>,
        CLPownOp<'a>,
        CLPrintfOp<'a>,
        CLRintOp<'a>,
        CLRootnOp<'a>,
        CLRoundOp<'a>,
        CLRsqrtOp<'a>,
        CLSAbsOp<'a>,
        CLSMaxOp<'a>,
        CLSMinOp<'a>,
        CLSinOp<'a>,
        CLSinhOp<'a>,
        CLSqrtOp<'a>,
        CLTanOp<'a>,
        CLTanhOp<'a>,
        CLTruncOp<'a>,
        CLUMaxOp<'a>,
        CLUMinOp<'a>,
        CompositeConstructOp<'a>,
        crate::dialects::spirv::CompositeExtractOp<'a>,
        crate::dialects::spirv::CompositeInsertOp<'a>,
        crate::dialects::spirv::ConstantOp<'a>,
        ControlBarrierOp<'a>,
        ConvertFToSOp<'a>,
        ConvertFToUOp<'a>,
        ConvertPtrToUOp<'a>,
        ConvertSToFOp<'a>,
        ConvertUToFOp<'a>,
        ConvertUToPtrOp<'a>,
        crate::dialects::spirv::CopyMemoryOp<'a>,
        DotOp<'a>,
        EXTAtomicFAddOp<'a>,
        EXTConstantCompositeReplicateOp<'a>,
        EXTEmitMeshTasksOp<'a>,
        EXTSetMeshOutputsOp<'a>,
        crate::dialects::spirv::EXTSpecConstantCompositeReplicateOp<'a>,
        EmitVertexOp<'a>,
        EndPrimitiveOp<'a>,
        crate::dialects::spirv::EntryPointOp<'a>,
        crate::dialects::spirv::ExecutionModeIdOp<'a>,
        crate::dialects::spirv::ExecutionModeOp<'a>,
        ExperimentalMLCallOp<'a>,
        FAddOp<'a>,
        FConvertOp<'a>,
        FDivOp<'a>,
        FModOp<'a>,
        FMulOp<'a>,
        FNegateOp<'a>,
        FOrdEqualOp<'a>,
        FOrdGreaterThanEqualOp<'a>,
        FOrdGreaterThanOp<'a>,
        FOrdLessThanEqualOp<'a>,
        FOrdLessThanOp<'a>,
        FOrdNotEqualOp<'a>,
        FRemOp<'a>,
        FSubOp<'a>,
        FUnordEqualOp<'a>,
        FUnordGreaterThanEqualOp<'a>,
        FUnordGreaterThanOp<'a>,
        FUnordLessThanEqualOp<'a>,
        FUnordLessThanOp<'a>,
        FUnordNotEqualOp<'a>,
        FuncOp<'a>,
        FunctionCallOp<'a>,
        GLAcosOp<'a>,
        GLAcoshOp<'a>,
        GLAsinOp<'a>,
        GLAsinhOp<'a>,
        GLAtan2Op<'a>,
        GLAtanOp<'a>,
        GLAtanhOp<'a>,
        GLCeilOp<'a>,
        GLCosOp<'a>,
        GLCoshOp<'a>,
        GLCrossOp<'a>,
        GLDegreesOp<'a>,
        GLDistanceOp<'a>,
        GLExp2Op<'a>,
        GLExpOp<'a>,
        GLFAbsOp<'a>,
        GLFClampOp<'a>,
        GLFMaxOp<'a>,
        GLFMinOp<'a>,
        GLFMixOp<'a>,
        GLFSignOp<'a>,
        GLFindILsbOp<'a>,
        GLFindSMsbOp<'a>,
        GLFindUMsbOp<'a>,
        GLFloorOp<'a>,
        GLFmaOp<'a>,
        GLFractOp<'a>,
        GLFrexpStructOp<'a>,
        GLInverseSqrtOp<'a>,
        GLLdexpOp<'a>,
        GLLengthOp<'a>,
        GLLog2Op<'a>,
        GLLogOp<'a>,
        GLNClampOp<'a>,
        GLNMaxOp<'a>,
        GLNMinOp<'a>,
        GLNormalizeOp<'a>,
        GLPackHalf2x16Op<'a>,
        GLPackSnorm4x8Op<'a>,
        GLPowOp<'a>,
        GLRadiansOp<'a>,
        GLReflectOp<'a>,
        GLRoundEvenOp<'a>,
        GLRoundOp<'a>,
        GLSAbsOp<'a>,
        GLSClampOp<'a>,
        GLSMaxOp<'a>,
        GLSMinOp<'a>,
        GLSSignOp<'a>,
        GLSinOp<'a>,
        GLSinhOp<'a>,
        GLSmoothStepOp<'a>,
        GLSqrtOp<'a>,
        GLStepOp<'a>,
        GLTanOp<'a>,
        GLTanhOp<'a>,
        GLTruncOp<'a>,
        GLUClampOp<'a>,
        GLUMaxOp<'a>,
        GLUMinOp<'a>,
        GLUnpackHalf2x16Op<'a>,
        GLUnpackSnorm4x8Op<'a>,
        GenericCastToPtrExplicitOp<'a>,
        GenericCastToPtrOp<'a>,
        crate::dialects::spirv::GlobalVariableOp<'a>,
        GraphARMOp<'a>,
        GraphConstantARMOp<'a>,
        crate::dialects::spirv::GraphEntryPointARMOp<'a>,
        GraphOutputsARMOp<'a>,
        GroupBroadcastOp<'a>,
        GroupFAddOp<'a>,
        GroupFMaxOp<'a>,
        GroupFMinOp<'a>,
        GroupFMulKHROp<'a>,
        GroupIAddOp<'a>,
        GroupIMulKHROp<'a>,
        GroupNonUniformAllEqualOp<'a>,
        GroupNonUniformAllOp<'a>,
        GroupNonUniformAnyOp<'a>,
        GroupNonUniformBallotBitCountOp<'a>,
        GroupNonUniformBallotFindLSBOp<'a>,
        GroupNonUniformBallotFindMSBOp<'a>,
        GroupNonUniformBallotOp<'a>,
        GroupNonUniformBitwiseAndOp<'a>,
        GroupNonUniformBitwiseOrOp<'a>,
        GroupNonUniformBitwiseXorOp<'a>,
        GroupNonUniformBroadcastFirstOp<'a>,
        GroupNonUniformBroadcastOp<'a>,
        GroupNonUniformElectOp<'a>,
        GroupNonUniformFAddOp<'a>,
        GroupNonUniformFMaxOp<'a>,
        GroupNonUniformFMinOp<'a>,
        GroupNonUniformFMulOp<'a>,
        GroupNonUniformIAddOp<'a>,
        GroupNonUniformIMulOp<'a>,
        GroupNonUniformLogicalAndOp<'a>,
        GroupNonUniformLogicalOrOp<'a>,
        GroupNonUniformLogicalXorOp<'a>,
        GroupNonUniformQuadSwapOp<'a>,
        GroupNonUniformRotateKHROp<'a>,
        GroupNonUniformSMaxOp<'a>,
        GroupNonUniformSMinOp<'a>,
        GroupNonUniformShuffleDownOp<'a>,
        GroupNonUniformShuffleOp<'a>,
        GroupNonUniformShuffleUpOp<'a>,
        GroupNonUniformShuffleXorOp<'a>,
        GroupNonUniformUMaxOp<'a>,
        GroupNonUniformUMinOp<'a>,
        GroupSMaxOp<'a>,
        GroupSMinOp<'a>,
        GroupUMaxOp<'a>,
        GroupUMinOp<'a>,
        IAddCarryOp<'a>,
        IAddOp<'a>,
        IEqualOp<'a>,
        IMulOp<'a>,
        INTELControlBarrierArriveOp<'a>,
        INTELControlBarrierWaitOp<'a>,
        INTELConvertBF16ToFOp<'a>,
        INTELConvertFToBF16Op<'a>,
        INTELMaskedGatherOp<'a>,
        INTELMaskedScatterOp<'a>,
        INTELRoundFToTF32Op<'a>,
        INTELSubgroupBlockReadOp<'a>,
        INTELSubgroupBlockWriteOp<'a>,
        INotEqualOp<'a>,
        ISubBorrowOp<'a>,
        ISubOp<'a>,
        ImageDrefGatherOp<'a>,
        ImageFetchOp<'a>,
        ImageOp<'a>,
        ImageQuerySizeOp<'a>,
        ImageReadOp<'a>,
        ImageSampleExplicitLodOp<'a>,
        ImageSampleImplicitLodOp<'a>,
        ImageSampleProjDrefImplicitLodOp<'a>,
        ImageWriteOp<'a>,
        InBoundsPtrAccessChainOp<'a>,
        IsFiniteOp<'a>,
        IsInfOp<'a>,
        IsNanOp<'a>,
        IsNormalOp<'a>,
        KHRAssumeTrueOp<'a>,
        KHRCooperativeMatrixLengthOp<'a>,
        KHRCooperativeMatrixLoadOp<'a>,
        KHRCooperativeMatrixMulAddOp<'a>,
        KHRCooperativeMatrixStoreOp<'a>,
        KHRExpectOp<'a>,
        KHRSubgroupBallotOp<'a>,
        KillOp<'a>,
        crate::dialects::spirv::LoadOp<'a>,
        LogicalAndOp<'a>,
        LogicalEqualOp<'a>,
        LogicalNotEqualOp<'a>,
        LogicalNotOp<'a>,
        LogicalOrOp<'a>,
        crate::dialects::spirv::LoopOp<'a>,
        MatrixTimesMatrixOp<'a>,
        MatrixTimesScalarOp<'a>,
        MatrixTimesVectorOp<'a>,
        MemoryBarrierOp<'a>,
        MemoryNamedBarrierOp<'a>,
        MergeOp<'a>,
        ModuleOp<'a>,
        NamedBarrierInitializeOp<'a>,
        NotOp<'a>,
        OrderedOp<'a>,
        OuterProductOp<'a>,
        PtrAccessChainOp<'a>,
        PtrCastToGenericOp<'a>,
        ReferenceOfOp<'a>,
        ReturnOp<'a>,
        ReturnValueOp<'a>,
        SConvertOp<'a>,
        SDivOp<'a>,
        SDotAccSatOp<'a>,
        SDotOp<'a>,
        SGreaterThanEqualOp<'a>,
        SGreaterThanOp<'a>,
        SLessThanEqualOp<'a>,
        SLessThanOp<'a>,
        SModOp<'a>,
        SMulExtendedOp<'a>,
        SNegateOp<'a>,
        SRemOp<'a>,
        SUDotAccSatOp<'a>,
        SUDotOp<'a>,
        SampledImageOp<'a>,
        SelectOp<'a>,
        crate::dialects::spirv::SelectionOp<'a>,
        ShiftLeftLogicalOp<'a>,
        ShiftRightArithmeticOp<'a>,
        ShiftRightLogicalOp<'a>,
        crate::dialects::spirv::SpecConstantCompositeOp<'a>,
        crate::dialects::spirv::SpecConstantOp<'a>,
        SpecConstantOperationOp<'a>,
        crate::dialects::spirv::StoreOp<'a>,
        SwitchOp<'a>,
        TosaAbsOp<'a>,
        TosaAddOp<'a>,
        TosaArgMaxOp<'a>,
        TosaArithmeticRightShiftOp<'a>,
        TosaAvgPool2DOp<'a>,
        TosaBitwiseAndOp<'a>,
        TosaBitwiseNotOp<'a>,
        TosaBitwiseOrOp<'a>,
        TosaBitwiseXorOp<'a>,
        TosaCastOp<'a>,
        TosaCeilOp<'a>,
        TosaClampOp<'a>,
        TosaClzOp<'a>,
        TosaConcatOp<'a>,
        TosaConv2DOp<'a>,
        TosaConv3DOp<'a>,
        TosaCosOp<'a>,
        TosaDepthwiseConv2DOp<'a>,
        TosaEqualOp<'a>,
        TosaErfOp<'a>,
        TosaExpOp<'a>,
        TosaFFT2DOp<'a>,
        TosaFloorOp<'a>,
        TosaGatherOp<'a>,
        TosaGreaterEqualOp<'a>,
        TosaGreaterOp<'a>,
        TosaIntDivOp<'a>,
        TosaLogOp<'a>,
        TosaLogicalAndOp<'a>,
        TosaLogicalLeftShiftOp<'a>,
        TosaLogicalNotOp<'a>,
        TosaLogicalOrOp<'a>,
        TosaLogicalRightShiftOp<'a>,
        TosaLogicalXorOp<'a>,
        TosaMatMulOp<'a>,
        TosaMaxPool2DOp<'a>,
        TosaMaximumOp<'a>,
        TosaMinimumOp<'a>,
        TosaMulOp<'a>,
        TosaNegateOp<'a>,
        TosaPadOp<'a>,
        TosaPowOp<'a>,
        TosaRFFT2DOp<'a>,
        TosaReciprocalOp<'a>,
        TosaReduceAllOp<'a>,
        TosaReduceAnyOp<'a>,
        TosaReduceMaxOp<'a>,
        TosaReduceMinOp<'a>,
        TosaReduceProductOp<'a>,
        TosaReduceSumOp<'a>,
        TosaRescaleOp<'a>,
        TosaReshapeOp<'a>,
        TosaResizeOp<'a>,
        TosaReverseOp<'a>,
        TosaRsqrtOp<'a>,
        TosaScatterOp<'a>,
        TosaSelectOp<'a>,
        TosaSigmoidOp<'a>,
        TosaSinOp<'a>,
        TosaSliceOp<'a>,
        TosaSubOp<'a>,
        TosaTableOp<'a>,
        TosaTanhOp<'a>,
        TosaTileOp<'a>,
        TosaTransposeConv2DOp<'a>,
        TosaTransposeOp<'a>,
        TransposeOp<'a>,
        UConvertOp<'a>,
        UDivOp<'a>,
        UDotAccSatOp<'a>,
        UDotOp<'a>,
        UGreaterThanEqualOp<'a>,
        UGreaterThanOp<'a>,
        ULessThanEqualOp<'a>,
        ULessThanOp<'a>,
        UModOp<'a>,
        UMulExtendedOp<'a>,
        UndefOp<'a>,
        UnorderedOp<'a>,
        UnreachableOp<'a>,
        crate::dialects::spirv::VariableOp<'a>,
        VectorExtractDynamicOp<'a>,
        VectorInsertDynamicOp<'a>,
        VectorShuffleOp<'a>,
        VectorTimesMatrixOp<'a>,
        VectorTimesScalarOp<'a>,
        YieldOp<'a>
    ],
    interfaces = [
        SymbolOpInterface(
            EXTSpecConstantCompositeReplicateOp,
            FuncOp,
            GlobalVariableOp,
            GraphARMOp,
            ModuleOp,
            SpecConstantCompositeOp,
            SpecConstantOp
        ),
        CallOpInterface(
            FunctionCallOp
        ),
        CallableOpInterface(
            FuncOp,
            GraphARMOp
        ),
        FunctionOpInterface(
            FuncOp,
            GraphARMOp
        )
    ],
    verifier
)]
pub enum SpirvDialect<'a> {}

// the dialect's verification rules (registered with the dialect by MlirOpt::upstream)
mod _enums;
mod _verify;
pub(crate) use _verify::Spirv as Rules;
pub(crate) use _verify::reprint_bits;

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept spirv_combined_0 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.GlobalVariable @arg_0 bind(0, 0) : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
  spirv.GlobalVariable @arg_1 bind(0, 1) : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>

  spirv.func @inline_into_selection_region() "None" {
    %1 = spirv.Constant 0 : i32
    %2 = spirv.mlir.addressof @arg_0 : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
    %3 = spirv.mlir.addressof @arg_1 : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
    %4 = spirv.AccessChain %2[%1] : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32 -> !spirv.ptr<i32, StorageBuffer>
    %5 = spirv.Load "StorageBuffer" %4 : i32
    %6 = spirv.SGreaterThan %5, %1 : i32
    spirv.mlir.selection {
      spirv.BranchConditional %6, ^bb1, ^bb2
    ^bb1: // pred: ^bb0
      %7 = spirv.AccessChain %3[%1] : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32 -> !spirv.ptr<i32, StorageBuffer>
      spirv.FunctionCall @atomic_add(%5, %7) : (i32, !spirv.ptr<i32, StorageBuffer>) -> ()
      spirv.Branch ^bb2
    ^bb2 : // 2 preds: ^bb0, ^bb1
      spirv.mlir.merge
    }
    spirv.Return
  }
  spirv.func @atomic_add(%arg0: i32, %arg1: !spirv.ptr<i32, StorageBuffer>) "None" {
    %0 = spirv.AtomicIAdd <Device> <AcquireRelease> %arg1, %arg0 : !spirv.ptr<i32, StorageBuffer>
    spirv.Return
  }
  spirv.EntryPoint "GLCompute" @inline_into_selection_region
  spirv.ExecutionMode @inline_into_selection_region "LocalSize", 32, 1, 1
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.GlobalVariable @arg_0 bind(0, 0) : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
    spirv.GlobalVariable @arg_1 bind(0, 1) : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
    spirv.func @inline_into_selection_region() "None" {
      %cst0_i32 = spirv.Constant 0 : i32
      %arg_0_addr = spirv.mlir.addressof @arg_0 : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %arg_1_addr = spirv.mlir.addressof @arg_1 : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %0 = spirv.AccessChain %arg_0_addr[%cst0_i32] : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32 -> !spirv.ptr<i32, StorageBuffer>
      %1 = spirv.Load "StorageBuffer" %0 : i32
      %2 = spirv.SGreaterThan %1, %cst0_i32 : i32
      spirv.mlir.selection {
        spirv.BranchConditional %2, ^bb1, ^bb2
      ^bb1:  // pred: ^bb0
        %3 = spirv.AccessChain %arg_1_addr[%cst0_i32] : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32 -> !spirv.ptr<i32, StorageBuffer>
        spirv.FunctionCall @atomic_add(%1, %3) : (i32, !spirv.ptr<i32, StorageBuffer>) -> ()
        spirv.Branch ^bb2
      ^bb2:  // 2 preds: ^bb0, ^bb1
        spirv.mlir.merge
      }
      spirv.Return
    }
    spirv.func @atomic_add(%arg0: i32, %arg1: !spirv.ptr<i32, StorageBuffer>) "None" {
      %0 = spirv.AtomicIAdd <Device> <AcquireRelease> %arg1, %arg0 : !spirv.ptr<i32, StorageBuffer>
      spirv.Return
    }
    spirv.EntryPoint "GLCompute" @inline_into_selection_region
    spirv.ExecutionMode @inline_into_selection_region "LocalSize", 32, 1, 1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "arg_0", type = !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "arg_1", type = !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "inline_into_selection_region"}> ({
      %1 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      %2 = "spirv.mlir.addressof"() <{variable = @arg_0}> : () -> !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %3 = "spirv.mlir.addressof"() <{variable = @arg_1}> : () -> !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %4 = "spirv.AccessChain"(%2, %1) : (!spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32) -> !spirv.ptr<i32, StorageBuffer>
      %5 = "spirv.Load"(%4) : (!spirv.ptr<i32, StorageBuffer>) -> i32
      %6 = "spirv.SGreaterThan"(%5, %1) : (i32, i32) -> i1
      "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
        "spirv.BranchConditional"(%6)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
      ^bb1:  // pred: ^bb0
        %7 = "spirv.AccessChain"(%3, %1) : (!spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32) -> !spirv.ptr<i32, StorageBuffer>
        "spirv.FunctionCall"(%5, %7) <{callee = @atomic_add}> : (i32, !spirv.ptr<i32, StorageBuffer>) -> ()
        "spirv.Branch"()[^bb2] : () -> ()
      ^bb2:  // 2 preds: ^bb0, ^bb1
        "spirv.mlir.merge"() : () -> ()
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, !spirv.ptr<i32, StorageBuffer>) -> (), sym_name = "atomic_add"}> ({
    ^bb0(%arg0: i32, %arg1: !spirv.ptr<i32, StorageBuffer>):
      %0 = "spirv.AtomicIAdd"(%arg1, %arg0) <{memory_scope = #spirv.scope<Device>, semantics = #spirv.memory_semantics<AcquireRelease>}> : (!spirv.ptr<i32, StorageBuffer>, i32) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @inline_into_selection_region, interface = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<LocalSize>, fn = @inline_into_selection_region, values = [32 : i32, 1 : i32, 1 : i32]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_combined_1 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader], []> {
  spirv.func @loop(%count : i32) -> () "None" {
    %zero = spirv.Constant 0: i32
    %one = spirv.Constant 1: i32
    %var = spirv.Variable init(%zero) : !spirv.ptr<i32, Function>

    spirv.mlir.loop {
      spirv.Branch ^header

    ^header:
      %val0 = spirv.Load "Function" %var : i32
      %cmp = spirv.SLessThan %val0, %count : i32
      spirv.BranchConditional %cmp [1, 1], ^body, ^merge

    ^body:
      spirv.Branch ^continue

    ^continue:
      %val1 = spirv.Load "Function" %var : i32
      %add = spirv.IAdd %val1, %one : i32
      spirv.Store "Function" %var, %add : i32
      spirv.Branch ^header

    ^merge:
      spirv.mlir.merge
    }
    spirv.Return
  }

  spirv.func @main() -> () "None" {
    spirv.Return
  }
  spirv.EntryPoint "GLCompute" @main
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader], []> {
    spirv.func @loop(%arg0: i32) "None" {
      %cst0_i32 = spirv.Constant 0 : i32
      %cst1_i32 = spirv.Constant 1 : i32
      %0 = spirv.Variable init(%cst0_i32) : !spirv.ptr<i32, Function>
      spirv.mlir.loop {
        spirv.Branch ^bb1
      ^bb1:  // 2 preds: ^bb0, ^bb3
        %1 = spirv.Load "Function" %0 : i32
        %2 = spirv.SLessThan %1, %arg0 : i32
        spirv.BranchConditional %2 [1, 1], ^bb2, ^bb4
      ^bb2:  // pred: ^bb1
        spirv.Branch ^bb3
      ^bb3:  // pred: ^bb2
        %3 = spirv.Load "Function" %0 : i32
        %4 = spirv.IAdd %3, %cst1_i32 : i32
        spirv.Store "Function" %0, %4 : i32
        spirv.Branch ^bb1
      ^bb4:  // pred: ^bb1
        spirv.mlir.merge
      }
      spirv.Return
    }
    spirv.func @main() "None" {
      spirv.Return
    }
    spirv.EntryPoint "GLCompute" @main
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "loop"}> ({
    ^bb0(%arg0: i32):
      %0 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      %1 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
      %2 = "spirv.Variable"(%0) <{storage_class = #spirv.storage_class<Function>}> : (i32) -> !spirv.ptr<i32, Function>
      "spirv.mlir.loop"() <{loop_control = #spirv.loop_control<None>}> ({
        "spirv.Branch"()[^bb1] : () -> ()
      ^bb1:  // 2 preds: ^bb0, ^bb3
        %3 = "spirv.Load"(%2) : (!spirv.ptr<i32, Function>) -> i32
        %4 = "spirv.SLessThan"(%3, %arg0) : (i32, i32) -> i1
        "spirv.BranchConditional"(%4)[^bb2, ^bb4] <{branch_weights = [1 : i32, 1 : i32], operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
      ^bb2:  // pred: ^bb1
        "spirv.Branch"()[^bb3] : () -> ()
      ^bb3:  // pred: ^bb2
        %5 = "spirv.Load"(%2) : (!spirv.ptr<i32, Function>) -> i32
        %6 = "spirv.IAdd"(%5, %1) : (i32, i32) -> i32
        "spirv.Store"(%2, %6) : (!spirv.ptr<i32, Function>, i32) -> ()
        "spirv.Branch"()[^bb1] : () -> ()
      ^bb4:  // pred: ^bb1
        "spirv.mlir.merge"() : () -> ()
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "main"}> ({
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @main, interface = []}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_combined_2 {
            input: r#"spirv.module Physical64 OpenCL requires #spirv.vce<v1.0, [Kernel, Linkage, Addresses, Int64], []> {
  spirv.func @kernel(%input: i64) "None" {
    %cst0_i64 = spirv.Constant 0 : i64
    %true = spirv.Constant true
    %false = spirv.Constant false
    spirv.mlir.loop {
      spirv.Branch ^loop_header(%input : i64)
    ^loop_header(%arg1: i64):
      %gt = spirv.SGreaterThan %arg1, %cst0_i64 : i64
      %var = spirv.Variable : !spirv.ptr<i1, Function>
      spirv.mlir.selection {
        spirv.BranchConditional %gt, ^then, ^else
      ^then:
        spirv.Store "Function" %var, %true : i1
        spirv.Branch ^selection_merge
      ^else:
        spirv.Store "Function" %var, %false : i1
        spirv.Branch ^selection_merge
      ^selection_merge:
        spirv.mlir.merge
      }
      %load = spirv.Load "Function" %var : i1
      spirv.BranchConditional %load, ^continue(%arg1 : i64), ^loop_merge
    ^continue(%arg2: i64):
      %lt = spirv.SLessThan %arg2, %cst0_i64 : i64
      spirv.Store "Function" %var, %lt : i1
      spirv.Branch ^loop_header(%arg2 : i64)
    ^loop_merge:
      spirv.mlir.merge
    }
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Physical64 OpenCL requires #spirv.vce<v1.0, [Kernel, Linkage, Addresses, Int64], []> {
    spirv.func @kernel(%arg0: i64) "None" {
      %cst0_i64 = spirv.Constant 0 : i64
      %true = spirv.Constant true
      %false = spirv.Constant false
      spirv.mlir.loop {
        spirv.Branch ^bb1(%arg0 : i64)
      ^bb1(%0: i64):  // 2 preds: ^bb0, ^bb2
        %1 = spirv.SGreaterThan %0, %cst0_i64 : i64
        %2 = spirv.Variable : !spirv.ptr<i1, Function>
        spirv.mlir.selection {
          spirv.BranchConditional %1, ^bb1, ^bb2
        ^bb1:  // pred: ^bb0
          spirv.Store "Function" %2, %true : i1
          spirv.Branch ^bb3
        ^bb2:  // pred: ^bb0
          spirv.Store "Function" %2, %false : i1
          spirv.Branch ^bb3
        ^bb3:  // 2 preds: ^bb1, ^bb2
          spirv.mlir.merge
        }
        %3 = spirv.Load "Function" %2 : i1
        spirv.BranchConditional %3, ^bb2(%0 : i64), ^bb3
      ^bb2(%4: i64):  // pred: ^bb1
        %5 = spirv.SLessThan %4, %cst0_i64 : i64
        spirv.Store "Function" %2, %5 : i1
        spirv.Branch ^bb1(%4 : i64)
      ^bb3:  // pred: ^bb1
        spirv.mlir.merge
      }
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Physical64>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.0, [Kernel, Linkage, Addresses, Int64], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i64) -> (), sym_name = "kernel"}> ({
    ^bb0(%arg0: i64):
      %0 = "spirv.Constant"() <{value = 0 : i64}> : () -> i64
      %1 = "spirv.Constant"() <{value = true}> : () -> i1
      %2 = "spirv.Constant"() <{value = false}> : () -> i1
      "spirv.mlir.loop"() <{loop_control = #spirv.loop_control<None>}> ({
        "spirv.Branch"(%arg0)[^bb1] : (i64) -> ()
      ^bb1(%3: i64):  // 2 preds: ^bb0, ^bb2
        %4 = "spirv.SGreaterThan"(%3, %0) : (i64, i64) -> i1
        %5 = "spirv.Variable"() <{storage_class = #spirv.storage_class<Function>}> : () -> !spirv.ptr<i1, Function>
        "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
          "spirv.BranchConditional"(%4)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
        ^bb1:  // pred: ^bb0
          "spirv.Store"(%5, %1) : (!spirv.ptr<i1, Function>, i1) -> ()
          "spirv.Branch"()[^bb3] : () -> ()
        ^bb2:  // pred: ^bb0
          "spirv.Store"(%5, %2) : (!spirv.ptr<i1, Function>, i1) -> ()
          "spirv.Branch"()[^bb3] : () -> ()
        ^bb3:  // 2 preds: ^bb1, ^bb2
          "spirv.mlir.merge"() : () -> ()
        }) : () -> ()
        %6 = "spirv.Load"(%5) : (!spirv.ptr<i1, Function>) -> i1
        "spirv.BranchConditional"(%6, %3)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (i1, i64) -> ()
      ^bb2(%7: i64):  // pred: ^bb1
        %8 = "spirv.SLessThan"(%7, %0) : (i64, i64) -> i1
        "spirv.Store"(%5, %8) : (!spirv.ptr<i1, Function>, i1) -> ()
        "spirv.Branch"(%7)[^bb1] : (i64) -> ()
      ^bb3:  // pred: ^bb1
        "spirv.mlir.merge"() : () -> ()
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_0 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  spirv.func @math(%arg0 : f32, %arg1 : f32, %arg2 : i32) "None" {
    %0 = spirv.GL.Exp %arg0 : f32
    %2 = spirv.GL.Sqrt %arg0 : f32
    %3 = spirv.GL.Cos %arg0 : f32
    %4 = spirv.GL.Sin %arg0 : f32
    %5 = spirv.GL.Tan %arg0 : f32
    %6 = spirv.GL.Acos %arg0 : f32
    %7 = spirv.GL.Asin %arg0 : f32
    %8 = spirv.GL.Atan %arg0 : f32
    %atan2 = spirv.GL.Atan2 %arg0, %arg1 : f32
    %9 = spirv.GL.Sinh %arg0 : f32
    %10 = spirv.GL.Cosh %arg0 : f32
    %11 = spirv.GL.Pow %arg0, %arg1 : f32
    %12 = spirv.GL.Round %arg0 : f32
    %trunc = spirv.GL.Trunc %arg0 : f32
    %13 = spirv.GL.FrexpStruct %arg0 : f32 -> !spirv.struct<(f32, i32)>
    %14 = spirv.GL.Ldexp %arg0 : f32, %arg2 : i32 -> f32
    %15 = spirv.GL.FMix %arg0 : f32, %arg1 : f32, %arg0 : f32 -> f32
    %16 = spirv.GL.Fract %arg0 : f32
    %17 = spirv.GL.Asinh %arg0 : f32
    %18 = spirv.GL.Acosh %arg0 : f32
    %19 = spirv.GL.Atanh %arg0 : f32
    %20 = spirv.GL.Log2 %arg0 : f32
    %21 = spirv.GL.Tanh %arg0 : f32
    %22 = spirv.GL.Exp2 %arg0 : f32
    %23 = spirv.GL.Radians %arg0 : f32
    %24 = spirv.GL.Degrees %arg0 : f32
    spirv.Return
  }

  spirv.func @maxmin(%arg0 : f32, %arg1 : f32, %arg2 : i32, %arg3 : i32) "None" {
    %1 = spirv.GL.FMax %arg0, %arg1 : f32
    %2 = spirv.GL.SMax %arg2, %arg3 : i32
    %3 = spirv.GL.UMax %arg2, %arg3 : i32

    %4 = spirv.GL.FMin %arg0, %arg1 : f32
    %5 = spirv.GL.SMin %arg2, %arg3 : i32
    %6 = spirv.GL.UMin %arg2, %arg3 : i32

    %7 = spirv.GL.NMax %arg0, %arg1 : f32
    %8 = spirv.GL.NMin %arg0, %arg1 : f32
    spirv.Return
  }

  spirv.func @fclamp(%arg0 : f32, %arg1 : f32, %arg2 : f32) "None" {
    %13 = spirv.GL.FClamp %arg0, %arg1, %arg2 : f32
    spirv.Return
  }

  spirv.func @nclamp(%arg0 : f32, %arg1 : f32, %arg2 : f32) "None" {
    %13 = spirv.GL.NClamp %arg0, %arg1, %arg2 : f32
    spirv.Return
  }

  spirv.func @uclamp(%arg0 : ui32, %arg1 : ui32, %arg2 : ui32) "None" {
    %13 = spirv.GL.UClamp %arg0, %arg1, %arg2 : ui32
    spirv.Return
  }

  spirv.func @sclamp(%arg0 : si32, %arg1 : si32, %arg2 : si32) "None" {
    %13 = spirv.GL.SClamp %arg0, %arg1, %arg2 : si32
    spirv.Return
  }

  spirv.func @fma(%arg0 : f32, %arg1 : f32, %arg2 : f32) "None" {
    %13 = spirv.GL.Fma %arg0, %arg1, %arg2 : f32
    spirv.Return
  }

  spirv.func @findilsb(%arg0 : i32) "None" {
    %2 = spirv.GL.FindILsb %arg0 : i32
    spirv.Return
  }
  spirv.func @findsmsb(%arg0 : i32) "None" {
    %2 = spirv.GL.FindSMsb %arg0 : i32
    spirv.Return
  }

  spirv.func @findumsb(%arg0 : i32) "None" {
    %2 = spirv.GL.FindUMsb %arg0 : i32
    spirv.Return
  }

  spirv.func @vector(%arg0 : f32, %arg1 : vector<3xf32>, %arg2 : vector<3xf32>, %arg3: vector<3xi32>) "None" {
    %0 = spirv.GL.Cross %arg1, %arg2 : vector<3xf32>
    %1 = spirv.GL.Normalize %arg0 : f32
    %2 = spirv.GL.Normalize %arg1 : vector<3xf32>
    %3 = spirv.GL.Reflect %arg0, %arg0 : f32
    %4 = spirv.GL.Reflect %arg1, %arg2 : vector<3xf32>
    %5 = spirv.GL.Distance %arg0, %arg0 : f32, f32 -> f32
    %6 = spirv.GL.Distance %arg1, %arg2 : vector<3xf32>, vector<3xf32> -> f32
    %7 = spirv.GL.FindILsb %arg3 : vector<3xi32>
    %8 = spirv.GL.FindSMsb %arg3 : vector<3xi32>
    %9 = spirv.GL.FindUMsb %arg3 : vector<3xi32>
    %10 = spirv.GL.Length %arg0 : f32 -> f32
    %11 = spirv.GL.Length %arg1 : vector<3xf32> -> f32
    spirv.Return
  }

  spirv.func @pack_half_2x16(%arg0 : i32) "None" {
    %0 = spirv.GL.UnpackHalf2x16 %arg0 : i32 -> vector<2xf32>
    %1 = spirv.GL.PackHalf2x16 %0 : vector<2xf32> -> i32
    spirv.Return
  }

  spirv.func @pack_snorm_4x8(%arg0 : i32) "None" {
    %0 = spirv.GL.UnpackSnorm4x8 %arg0 : i32 -> vector<4xf32>
    %1 = spirv.GL.PackSnorm4x8 %0 : vector<4xf32> -> i32
    spirv.Return
  }

  spirv.func @step(%arg0 : f32, %arg1 : f32) "None" {
    %0 = spirv.GL.Step %arg0, %arg1 : f32
    spirv.Return
  }

  spirv.func @smoothstep(%arg0 : f32, %arg1 : f32, %arg2 : f32) "None" {
    %0 = spirv.GL.SmoothStep %arg0, %arg1, %arg2 : f32
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.func @math(%arg0: f32, %arg1: f32, %arg2: i32) "None" {
      %0 = spirv.GL.Exp %arg0 : f32
      %1 = spirv.GL.Sqrt %arg0 : f32
      %2 = spirv.GL.Cos %arg0 : f32
      %3 = spirv.GL.Sin %arg0 : f32
      %4 = spirv.GL.Tan %arg0 : f32
      %5 = spirv.GL.Acos %arg0 : f32
      %6 = spirv.GL.Asin %arg0 : f32
      %7 = spirv.GL.Atan %arg0 : f32
      %8 = spirv.GL.Atan2 %arg0, %arg1 : f32
      %9 = spirv.GL.Sinh %arg0 : f32
      %10 = spirv.GL.Cosh %arg0 : f32
      %11 = spirv.GL.Pow %arg0, %arg1 : f32
      %12 = spirv.GL.Round %arg0 : f32
      %13 = spirv.GL.Trunc %arg0 : f32
      %14 = spirv.GL.FrexpStruct %arg0 : f32 -> !spirv.struct<(f32, i32)>
      %15 = spirv.GL.Ldexp %arg0 : f32, %arg2 : i32 -> f32
      %16 = spirv.GL.FMix %arg0 : f32, %arg1 : f32, %arg0 : f32 -> f32
      %17 = spirv.GL.Fract %arg0 : f32
      %18 = spirv.GL.Asinh %arg0 : f32
      %19 = spirv.GL.Acosh %arg0 : f32
      %20 = spirv.GL.Atanh %arg0 : f32
      %21 = spirv.GL.Log2 %arg0 : f32
      %22 = spirv.GL.Tanh %arg0 : f32
      %23 = spirv.GL.Exp2 %arg0 : f32
      %24 = spirv.GL.Radians %arg0 : f32
      %25 = spirv.GL.Degrees %arg0 : f32
      spirv.Return
    }
    spirv.func @maxmin(%arg0: f32, %arg1: f32, %arg2: i32, %arg3: i32) "None" {
      %0 = spirv.GL.FMax %arg0, %arg1 : f32
      %1 = spirv.GL.SMax %arg2, %arg3 : i32
      %2 = spirv.GL.UMax %arg2, %arg3 : i32
      %3 = spirv.GL.FMin %arg0, %arg1 : f32
      %4 = spirv.GL.SMin %arg2, %arg3 : i32
      %5 = spirv.GL.UMin %arg2, %arg3 : i32
      %6 = spirv.GL.NMax %arg0, %arg1 : f32
      %7 = spirv.GL.NMin %arg0, %arg1 : f32
      spirv.Return
    }
    spirv.func @fclamp(%arg0: f32, %arg1: f32, %arg2: f32) "None" {
      %0 = spirv.GL.FClamp %arg0, %arg1, %arg2 : f32
      spirv.Return
    }
    spirv.func @nclamp(%arg0: f32, %arg1: f32, %arg2: f32) "None" {
      %0 = spirv.GL.NClamp %arg0, %arg1, %arg2 : f32
      spirv.Return
    }
    spirv.func @uclamp(%arg0: ui32, %arg1: ui32, %arg2: ui32) "None" {
      %0 = spirv.GL.UClamp %arg0, %arg1, %arg2 : ui32
      spirv.Return
    }
    spirv.func @sclamp(%arg0: si32, %arg1: si32, %arg2: si32) "None" {
      %0 = spirv.GL.SClamp %arg0, %arg1, %arg2 : si32
      spirv.Return
    }
    spirv.func @fma(%arg0: f32, %arg1: f32, %arg2: f32) "None" {
      %0 = spirv.GL.Fma %arg0, %arg1, %arg2 : f32
      spirv.Return
    }
    spirv.func @findilsb(%arg0: i32) "None" {
      %0 = spirv.GL.FindILsb %arg0 : i32
      spirv.Return
    }
    spirv.func @findsmsb(%arg0: i32) "None" {
      %0 = spirv.GL.FindSMsb %arg0 : i32
      spirv.Return
    }
    spirv.func @findumsb(%arg0: i32) "None" {
      %0 = spirv.GL.FindUMsb %arg0 : i32
      spirv.Return
    }
    spirv.func @vector(%arg0: f32, %arg1: vector<3xf32>, %arg2: vector<3xf32>, %arg3: vector<3xi32>) "None" {
      %0 = spirv.GL.Cross %arg1, %arg2 : vector<3xf32>
      %1 = spirv.GL.Normalize %arg0 : f32
      %2 = spirv.GL.Normalize %arg1 : vector<3xf32>
      %3 = spirv.GL.Reflect %arg0, %arg0 : f32
      %4 = spirv.GL.Reflect %arg1, %arg2 : vector<3xf32>
      %5 = spirv.GL.Distance %arg0, %arg0 : f32, f32 -> f32
      %6 = spirv.GL.Distance %arg1, %arg2 : vector<3xf32>, vector<3xf32> -> f32
      %7 = spirv.GL.FindILsb %arg3 : vector<3xi32>
      %8 = spirv.GL.FindSMsb %arg3 : vector<3xi32>
      %9 = spirv.GL.FindUMsb %arg3 : vector<3xi32>
      %10 = spirv.GL.Length %arg0 : f32 -> f32
      %11 = spirv.GL.Length %arg1 : vector<3xf32> -> f32
      spirv.Return
    }
    spirv.func @pack_half_2x16(%arg0: i32) "None" {
      %0 = spirv.GL.UnpackHalf2x16 %arg0 : i32 -> vector<2xf32>
      %1 = spirv.GL.PackHalf2x16 %0 : vector<2xf32> -> i32
      spirv.Return
    }
    spirv.func @pack_snorm_4x8(%arg0: i32) "None" {
      %0 = spirv.GL.UnpackSnorm4x8 %arg0 : i32 -> vector<4xf32>
      %1 = spirv.GL.PackSnorm4x8 %0 : vector<4xf32> -> i32
      spirv.Return
    }
    spirv.func @step(%arg0: f32, %arg1: f32) "None" {
      %0 = spirv.GL.Step %arg0, %arg1 : f32
      spirv.Return
    }
    spirv.func @smoothstep(%arg0: f32, %arg1: f32, %arg2: f32) "None" {
      %0 = spirv.GL.SmoothStep %arg0, %arg1, %arg2 : f32
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32, i32) -> (), sym_name = "math"}> ({
    ^bb0(%arg33: f32, %arg34: f32, %arg35: i32):
      %34 = "spirv.GL.Exp"(%arg33) : (f32) -> f32
      %35 = "spirv.GL.Sqrt"(%arg33) : (f32) -> f32
      %36 = "spirv.GL.Cos"(%arg33) : (f32) -> f32
      %37 = "spirv.GL.Sin"(%arg33) : (f32) -> f32
      %38 = "spirv.GL.Tan"(%arg33) : (f32) -> f32
      %39 = "spirv.GL.Acos"(%arg33) : (f32) -> f32
      %40 = "spirv.GL.Asin"(%arg33) : (f32) -> f32
      %41 = "spirv.GL.Atan"(%arg33) : (f32) -> f32
      %42 = "spirv.GL.Atan2"(%arg33, %arg34) : (f32, f32) -> f32
      %43 = "spirv.GL.Sinh"(%arg33) : (f32) -> f32
      %44 = "spirv.GL.Cosh"(%arg33) : (f32) -> f32
      %45 = "spirv.GL.Pow"(%arg33, %arg34) : (f32, f32) -> f32
      %46 = "spirv.GL.Round"(%arg33) : (f32) -> f32
      %47 = "spirv.GL.Trunc"(%arg33) : (f32) -> f32
      %48 = "spirv.GL.FrexpStruct"(%arg33) : (f32) -> !spirv.struct<(f32, i32)>
      %49 = "spirv.GL.Ldexp"(%arg33, %arg35) : (f32, i32) -> f32
      %50 = "spirv.GL.FMix"(%arg33, %arg34, %arg33) : (f32, f32, f32) -> f32
      %51 = "spirv.GL.Fract"(%arg33) : (f32) -> f32
      %52 = "spirv.GL.Asinh"(%arg33) : (f32) -> f32
      %53 = "spirv.GL.Acosh"(%arg33) : (f32) -> f32
      %54 = "spirv.GL.Atanh"(%arg33) : (f32) -> f32
      %55 = "spirv.GL.Log2"(%arg33) : (f32) -> f32
      %56 = "spirv.GL.Tanh"(%arg33) : (f32) -> f32
      %57 = "spirv.GL.Exp2"(%arg33) : (f32) -> f32
      %58 = "spirv.GL.Radians"(%arg33) : (f32) -> f32
      %59 = "spirv.GL.Degrees"(%arg33) : (f32) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32, i32, i32) -> (), sym_name = "maxmin"}> ({
    ^bb0(%arg29: f32, %arg30: f32, %arg31: i32, %arg32: i32):
      %26 = "spirv.GL.FMax"(%arg29, %arg30) : (f32, f32) -> f32
      %27 = "spirv.GL.SMax"(%arg31, %arg32) : (i32, i32) -> i32
      %28 = "spirv.GL.UMax"(%arg31, %arg32) : (i32, i32) -> i32
      %29 = "spirv.GL.FMin"(%arg29, %arg30) : (f32, f32) -> f32
      %30 = "spirv.GL.SMin"(%arg31, %arg32) : (i32, i32) -> i32
      %31 = "spirv.GL.UMin"(%arg31, %arg32) : (i32, i32) -> i32
      %32 = "spirv.GL.NMax"(%arg29, %arg30) : (f32, f32) -> f32
      %33 = "spirv.GL.NMin"(%arg29, %arg30) : (f32, f32) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32, f32) -> (), sym_name = "fclamp"}> ({
    ^bb0(%arg26: f32, %arg27: f32, %arg28: f32):
      %25 = "spirv.GL.FClamp"(%arg26, %arg27, %arg28) : (f32, f32, f32) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32, f32) -> (), sym_name = "nclamp"}> ({
    ^bb0(%arg23: f32, %arg24: f32, %arg25: f32):
      %24 = "spirv.GL.NClamp"(%arg23, %arg24, %arg25) : (f32, f32, f32) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (ui32, ui32, ui32) -> (), sym_name = "uclamp"}> ({
    ^bb0(%arg20: ui32, %arg21: ui32, %arg22: ui32):
      %23 = "spirv.GL.UClamp"(%arg20, %arg21, %arg22) : (ui32, ui32, ui32) -> ui32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (si32, si32, si32) -> (), sym_name = "sclamp"}> ({
    ^bb0(%arg17: si32, %arg18: si32, %arg19: si32):
      %22 = "spirv.GL.SClamp"(%arg17, %arg18, %arg19) : (si32, si32, si32) -> si32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32, f32) -> (), sym_name = "fma"}> ({
    ^bb0(%arg14: f32, %arg15: f32, %arg16: f32):
      %21 = "spirv.GL.Fma"(%arg14, %arg15, %arg16) : (f32, f32, f32) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "findilsb"}> ({
    ^bb0(%arg13: i32):
      %20 = "spirv.GL.FindILsb"(%arg13) : (i32) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "findsmsb"}> ({
    ^bb0(%arg12: i32):
      %19 = "spirv.GL.FindSMsb"(%arg12) : (i32) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "findumsb"}> ({
    ^bb0(%arg11: i32):
      %18 = "spirv.GL.FindUMsb"(%arg11) : (i32) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf32>, vector<3xf32>, vector<3xi32>) -> (), sym_name = "vector"}> ({
    ^bb0(%arg7: f32, %arg8: vector<3xf32>, %arg9: vector<3xf32>, %arg10: vector<3xi32>):
      %6 = "spirv.GL.Cross"(%arg8, %arg9) : (vector<3xf32>, vector<3xf32>) -> vector<3xf32>
      %7 = "spirv.GL.Normalize"(%arg7) : (f32) -> f32
      %8 = "spirv.GL.Normalize"(%arg8) : (vector<3xf32>) -> vector<3xf32>
      %9 = "spirv.GL.Reflect"(%arg7, %arg7) : (f32, f32) -> f32
      %10 = "spirv.GL.Reflect"(%arg8, %arg9) : (vector<3xf32>, vector<3xf32>) -> vector<3xf32>
      %11 = "spirv.GL.Distance"(%arg7, %arg7) : (f32, f32) -> f32
      %12 = "spirv.GL.Distance"(%arg8, %arg9) : (vector<3xf32>, vector<3xf32>) -> f32
      %13 = "spirv.GL.FindILsb"(%arg10) : (vector<3xi32>) -> vector<3xi32>
      %14 = "spirv.GL.FindSMsb"(%arg10) : (vector<3xi32>) -> vector<3xi32>
      %15 = "spirv.GL.FindUMsb"(%arg10) : (vector<3xi32>) -> vector<3xi32>
      %16 = "spirv.GL.Length"(%arg7) : (f32) -> f32
      %17 = "spirv.GL.Length"(%arg8) : (vector<3xf32>) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "pack_half_2x16"}> ({
    ^bb0(%arg6: i32):
      %4 = "spirv.GL.UnpackHalf2x16"(%arg6) : (i32) -> vector<2xf32>
      %5 = "spirv.GL.PackHalf2x16"(%4) : (vector<2xf32>) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "pack_snorm_4x8"}> ({
    ^bb0(%arg5: i32):
      %2 = "spirv.GL.UnpackSnorm4x8"(%arg5) : (i32) -> vector<4xf32>
      %3 = "spirv.GL.PackSnorm4x8"(%2) : (vector<4xf32>) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32) -> (), sym_name = "step"}> ({
    ^bb0(%arg3: f32, %arg4: f32):
      %1 = "spirv.GL.Step"(%arg3, %arg4) : (f32, f32) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32, f32) -> (), sym_name = "smoothstep"}> ({
    ^bb0(%arg0: f32, %arg1: f32, %arg2: f32):
      %0 = "spirv.GL.SmoothStep"(%arg0, %arg1, %arg2) : (f32, f32, f32) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_1 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.GL.Ceil
//===----------------------------------------------------------------------===//

spirv.func @ceil(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.Ceil %arg0 : f32
  %1 = spirv.GL.Ceil %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Cos
//===----------------------------------------------------------------------===//

spirv.func @cos(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.Cos %arg0 : f32
  %1 = spirv.GL.Cos %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Exp
//===----------------------------------------------------------------------===//

spirv.func @exp(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.Exp %arg0 : f32
  %1 = spirv.GL.Exp %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.FAbs
//===----------------------------------------------------------------------===//

spirv.func @fabs(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.FAbs %arg0 : f32
  %1 = spirv.GL.FAbs %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Floor
//===----------------------------------------------------------------------===//

spirv.func @floor(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.Floor %arg0 : f32
  %1 = spirv.GL.Floor %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.FMax
//===----------------------------------------------------------------------===//

spirv.func @fmax(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.FMax %arg0, %arg0 : f32
  %1 = spirv.GL.FMax %arg1, %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.FMin
//===----------------------------------------------------------------------===//

spirv.func @fmin(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.FMin %arg0, %arg0 : f32
  %1 = spirv.GL.FMin %arg1, %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.FClamp
//===----------------------------------------------------------------------===//

spirv.func @fclamp(%arg0: f32, %arg1: f32, %arg2: f32) "None" {
  %0 = spirv.GL.FClamp %arg0, %arg1, %arg2 : f32
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.NMax
//===----------------------------------------------------------------------===//

spirv.func @nmax(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.NMax %arg0, %arg0 : f32
  %1 = spirv.GL.NMax %arg1, %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.NMin
//===----------------------------------------------------------------------===//

spirv.func @nmin(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.NMin %arg0, %arg0 : f32
  %1 = spirv.GL.NMin %arg1, %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Log
//===----------------------------------------------------------------------===//

spirv.func @log(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.Log %arg0 : f32
  %1 = spirv.GL.Log %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Sin
//===----------------------------------------------------------------------===//

spirv.func @sin(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.Sin %arg0 : f32
  %1 = spirv.GL.Sin %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Pow
//===----------------------------------------------------------------------===//

spirv.func @pow(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.Pow %arg0, %arg0 : f32
  %1 = spirv.GL.Pow %arg1, %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Fma
//===----------------------------------------------------------------------===//

spirv.func @fma(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.Fma %arg0, %arg0, %arg0 : f32
  %1 = spirv.GL.Fma %arg1, %arg1, %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.SAbs
//===----------------------------------------------------------------------===//

spirv.func @sabs(%arg0: i16, %arg1: vector<3xi32>) "None" {
  %0 = spirv.GL.SAbs %arg0 : i16
  %1 = spirv.GL.SAbs %arg1 : vector<3xi32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.SMax
//===----------------------------------------------------------------------===//

spirv.func @smax(%arg0: i16, %arg1: vector<3xi32>) "None" {
  %0 = spirv.GL.SMax %arg0, %arg0 : i16
  %1 = spirv.GL.SMax %arg1, %arg1 : vector<3xi32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.SMin
//===----------------------------------------------------------------------===//

spirv.func @smin(%arg0: i16, %arg1: vector<3xi32>) "None" {
  %0 = spirv.GL.SMin %arg0, %arg0 : i16
  %1 = spirv.GL.SMin %arg1, %arg1 : vector<3xi32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.UMax
//===----------------------------------------------------------------------===//

spirv.func @umax(%arg0: i16, %arg1: vector<3xi32>) "None" {
  %0 = spirv.GL.UMax %arg0, %arg0 : i16
  %1 = spirv.GL.UMax %arg1, %arg1 : vector<3xi32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.UMin
//===----------------------------------------------------------------------===//

spirv.func @umin(%arg0: i16, %arg1: vector<3xi32>) "None" {
  %0 = spirv.GL.UMin %arg0, %arg0 : i16
  %1 = spirv.GL.UMin %arg1, %arg1 : vector<3xi32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.SClamp
//===----------------------------------------------------------------------===//

spirv.func @sclamp(%arg0: i16, %arg1: i16, %arg2: i16) "None" {
  %0 = spirv.GL.SClamp %arg0, %arg1, %arg2 : i16
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.UClamp
//===----------------------------------------------------------------------===//

spirv.func @uclamp(%arg0: i32, %arg1: i32, %arg2: i32) "None" {
  %0 = spirv.GL.UClamp %arg0, %arg1, %arg2 : i32
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Sqrt
//===----------------------------------------------------------------------===//

spirv.func @sqrt(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.Sqrt %arg0 : f32
  %1 = spirv.GL.Sqrt %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Tan
//===----------------------------------------------------------------------===//

spirv.func @tan(%arg0: f32) "None" {
  %0 = spirv.GL.Tan %arg0 : f32
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Tanh
//===----------------------------------------------------------------------===//

spirv.func @tanh(%arg0: f32) "None" {
  %0 = spirv.GL.Tanh %arg0 : f32
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Exp2
//===----------------------------------------------------------------------===//

spirv.func @exp2(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.Exp2 %arg0 : f32
  %1 = spirv.GL.Exp2 %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Log2
//===----------------------------------------------------------------------===//

spirv.func @log2(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.Log2 %arg0 : f32
  %1 = spirv.GL.Log2 %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Round
//===----------------------------------------------------------------------===//

spirv.func @round(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.Round %arg0 : f32
  %1 = spirv.GL.Round %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.RoundEven
//===----------------------------------------------------------------------===//

spirv.func @round_even(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.RoundEven %arg0 : f32
  %1 = spirv.GL.RoundEven %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Sinh
//===----------------------------------------------------------------------===//

spirv.func @sinh(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.Sinh %arg0 : f32
  %1 = spirv.GL.Sinh %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Cosh
//===----------------------------------------------------------------------===//

spirv.func @cosh(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.Cosh %arg0 : f32
  %1 = spirv.GL.Cosh %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.InverseSqrt
//===----------------------------------------------------------------------===//

spirv.func @inverse_sqrt(%arg0: f32) "None" {
  %0 = spirv.GL.InverseSqrt %arg0 : f32
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Radians
//===----------------------------------------------------------------------===//

spirv.func @radians(%arg0: f32, %arg1: vector<3xf32>) "None" {
  %0 = spirv.GL.Radians %arg0 : f32
  %1 = spirv.GL.Radians %arg1 : vector<3xf32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Degrees
//===----------------------------------------------------------------------===//

spirv.func @degrees(%arg0: f32, %arg1: vector<3xf32>) "None" {
  %0 = spirv.GL.Degrees %arg0 : f32
  %1 = spirv.GL.Degrees %arg1 : vector<3xf32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Trunc
//===----------------------------------------------------------------------===//

spirv.func @trunc(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.Trunc %arg0 : f32
  %1 = spirv.GL.Trunc %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Asin, spirv.GL.Acos, spirv.GL.Atan
//===----------------------------------------------------------------------===//

spirv.func @asin_acos_atan(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.Asin %arg0 : f32
  %1 = spirv.GL.Acos %arg1 : vector<3xf16>
  %2 = spirv.GL.Atan %arg0 : f32
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.Fract
//===----------------------------------------------------------------------===//

spirv.func @fract(%arg0: f32, %arg1: vector<3xf16>) "None" {
  %0 = spirv.GL.Fract %arg0 : f32
  %1 = spirv.GL.Fract %arg1 : vector<3xf16>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GL.FMix
//===----------------------------------------------------------------------===//

spirv.func @fmix_scalar(%x: f32, %y: f32, %a: f32) "None" {
  %0 = spirv.GL.FMix %x : f32, %y : f32, %a : f32 -> f32
  spirv.Return
}

spirv.func @fmix_vector(%x: vector<4xf32>, %y: vector<4xf32>, %a: vector<4xf32>) "None" {
  %0 = spirv.GL.FMix %x : vector<4xf32>, %y : vector<4xf32>, %a : vector<4xf32> -> vector<4xf32>
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @ceil(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.Ceil %arg0 : f32
    %1 = spirv.GL.Ceil %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @cos(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.Cos %arg0 : f32
    %1 = spirv.GL.Cos %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @exp(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.Exp %arg0 : f32
    %1 = spirv.GL.Exp %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @fabs(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.FAbs %arg0 : f32
    %1 = spirv.GL.FAbs %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @floor(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.Floor %arg0 : f32
    %1 = spirv.GL.Floor %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @fmax(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.FMax %arg0, %arg0 : f32
    %1 = spirv.GL.FMax %arg1, %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @fmin(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.FMin %arg0, %arg0 : f32
    %1 = spirv.GL.FMin %arg1, %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @fclamp(%arg0: f32, %arg1: f32, %arg2: f32) "None" {
    %0 = spirv.GL.FClamp %arg0, %arg1, %arg2 : f32
    spirv.Return
  }
  spirv.func @nmax(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.NMax %arg0, %arg0 : f32
    %1 = spirv.GL.NMax %arg1, %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @nmin(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.NMin %arg0, %arg0 : f32
    %1 = spirv.GL.NMin %arg1, %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @log(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.Log %arg0 : f32
    %1 = spirv.GL.Log %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @sin(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.Sin %arg0 : f32
    %1 = spirv.GL.Sin %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @pow(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.Pow %arg0, %arg0 : f32
    %1 = spirv.GL.Pow %arg1, %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @fma(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.Fma %arg0, %arg0, %arg0 : f32
    %1 = spirv.GL.Fma %arg1, %arg1, %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @sabs(%arg0: i16, %arg1: vector<3xi32>) "None" {
    %0 = spirv.GL.SAbs %arg0 : i16
    %1 = spirv.GL.SAbs %arg1 : vector<3xi32>
    spirv.Return
  }
  spirv.func @smax(%arg0: i16, %arg1: vector<3xi32>) "None" {
    %0 = spirv.GL.SMax %arg0, %arg0 : i16
    %1 = spirv.GL.SMax %arg1, %arg1 : vector<3xi32>
    spirv.Return
  }
  spirv.func @smin(%arg0: i16, %arg1: vector<3xi32>) "None" {
    %0 = spirv.GL.SMin %arg0, %arg0 : i16
    %1 = spirv.GL.SMin %arg1, %arg1 : vector<3xi32>
    spirv.Return
  }
  spirv.func @umax(%arg0: i16, %arg1: vector<3xi32>) "None" {
    %0 = spirv.GL.UMax %arg0, %arg0 : i16
    %1 = spirv.GL.UMax %arg1, %arg1 : vector<3xi32>
    spirv.Return
  }
  spirv.func @umin(%arg0: i16, %arg1: vector<3xi32>) "None" {
    %0 = spirv.GL.UMin %arg0, %arg0 : i16
    %1 = spirv.GL.UMin %arg1, %arg1 : vector<3xi32>
    spirv.Return
  }
  spirv.func @sclamp(%arg0: i16, %arg1: i16, %arg2: i16) "None" {
    %0 = spirv.GL.SClamp %arg0, %arg1, %arg2 : i16
    spirv.Return
  }
  spirv.func @uclamp(%arg0: i32, %arg1: i32, %arg2: i32) "None" {
    %0 = spirv.GL.UClamp %arg0, %arg1, %arg2 : i32
    spirv.Return
  }
  spirv.func @sqrt(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.Sqrt %arg0 : f32
    %1 = spirv.GL.Sqrt %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @tan(%arg0: f32) "None" {
    %0 = spirv.GL.Tan %arg0 : f32
    spirv.Return
  }
  spirv.func @tanh(%arg0: f32) "None" {
    %0 = spirv.GL.Tanh %arg0 : f32
    spirv.Return
  }
  spirv.func @exp2(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.Exp2 %arg0 : f32
    %1 = spirv.GL.Exp2 %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @log2(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.Log2 %arg0 : f32
    %1 = spirv.GL.Log2 %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @round(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.Round %arg0 : f32
    %1 = spirv.GL.Round %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @round_even(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.RoundEven %arg0 : f32
    %1 = spirv.GL.RoundEven %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @sinh(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.Sinh %arg0 : f32
    %1 = spirv.GL.Sinh %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @cosh(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.Cosh %arg0 : f32
    %1 = spirv.GL.Cosh %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @inverse_sqrt(%arg0: f32) "None" {
    %0 = spirv.GL.InverseSqrt %arg0 : f32
    spirv.Return
  }
  spirv.func @radians(%arg0: f32, %arg1: vector<3xf32>) "None" {
    %0 = spirv.GL.Radians %arg0 : f32
    %1 = spirv.GL.Radians %arg1 : vector<3xf32>
    spirv.Return
  }
  spirv.func @degrees(%arg0: f32, %arg1: vector<3xf32>) "None" {
    %0 = spirv.GL.Degrees %arg0 : f32
    %1 = spirv.GL.Degrees %arg1 : vector<3xf32>
    spirv.Return
  }
  spirv.func @trunc(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.Trunc %arg0 : f32
    %1 = spirv.GL.Trunc %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @asin_acos_atan(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.Asin %arg0 : f32
    %1 = spirv.GL.Acos %arg1 : vector<3xf16>
    %2 = spirv.GL.Atan %arg0 : f32
    spirv.Return
  }
  spirv.func @fract(%arg0: f32, %arg1: vector<3xf16>) "None" {
    %0 = spirv.GL.Fract %arg0 : f32
    %1 = spirv.GL.Fract %arg1 : vector<3xf16>
    spirv.Return
  }
  spirv.func @fmix_scalar(%arg0: f32, %arg1: f32, %arg2: f32) "None" {
    %0 = spirv.GL.FMix %arg0 : f32, %arg1 : f32, %arg2 : f32 -> f32
    spirv.Return
  }
  spirv.func @fmix_vector(%arg0: vector<4xf32>, %arg1: vector<4xf32>, %arg2: vector<4xf32>) "None" {
    %0 = spirv.GL.FMix %arg0 : vector<4xf32>, %arg1 : vector<4xf32>, %arg2 : vector<4xf32> -> vector<4xf32>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "ceil"}> ({
  ^bb0(%arg76: f32, %arg77: vector<3xf16>):
    %67 = "spirv.GL.Ceil"(%arg76) : (f32) -> f32
    %68 = "spirv.GL.Ceil"(%arg77) : (vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "cos"}> ({
  ^bb0(%arg74: f32, %arg75: vector<3xf16>):
    %65 = "spirv.GL.Cos"(%arg74) : (f32) -> f32
    %66 = "spirv.GL.Cos"(%arg75) : (vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "exp"}> ({
  ^bb0(%arg72: f32, %arg73: vector<3xf16>):
    %63 = "spirv.GL.Exp"(%arg72) : (f32) -> f32
    %64 = "spirv.GL.Exp"(%arg73) : (vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "fabs"}> ({
  ^bb0(%arg70: f32, %arg71: vector<3xf16>):
    %61 = "spirv.GL.FAbs"(%arg70) : (f32) -> f32
    %62 = "spirv.GL.FAbs"(%arg71) : (vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "floor"}> ({
  ^bb0(%arg68: f32, %arg69: vector<3xf16>):
    %59 = "spirv.GL.Floor"(%arg68) : (f32) -> f32
    %60 = "spirv.GL.Floor"(%arg69) : (vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "fmax"}> ({
  ^bb0(%arg66: f32, %arg67: vector<3xf16>):
    %57 = "spirv.GL.FMax"(%arg66, %arg66) : (f32, f32) -> f32
    %58 = "spirv.GL.FMax"(%arg67, %arg67) : (vector<3xf16>, vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "fmin"}> ({
  ^bb0(%arg64: f32, %arg65: vector<3xf16>):
    %55 = "spirv.GL.FMin"(%arg64, %arg64) : (f32, f32) -> f32
    %56 = "spirv.GL.FMin"(%arg65, %arg65) : (vector<3xf16>, vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32, f32) -> (), sym_name = "fclamp"}> ({
  ^bb0(%arg61: f32, %arg62: f32, %arg63: f32):
    %54 = "spirv.GL.FClamp"(%arg61, %arg62, %arg63) : (f32, f32, f32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "nmax"}> ({
  ^bb0(%arg59: f32, %arg60: vector<3xf16>):
    %52 = "spirv.GL.NMax"(%arg59, %arg59) : (f32, f32) -> f32
    %53 = "spirv.GL.NMax"(%arg60, %arg60) : (vector<3xf16>, vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "nmin"}> ({
  ^bb0(%arg57: f32, %arg58: vector<3xf16>):
    %50 = "spirv.GL.NMin"(%arg57, %arg57) : (f32, f32) -> f32
    %51 = "spirv.GL.NMin"(%arg58, %arg58) : (vector<3xf16>, vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "log"}> ({
  ^bb0(%arg55: f32, %arg56: vector<3xf16>):
    %48 = "spirv.GL.Log"(%arg55) : (f32) -> f32
    %49 = "spirv.GL.Log"(%arg56) : (vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "sin"}> ({
  ^bb0(%arg53: f32, %arg54: vector<3xf16>):
    %46 = "spirv.GL.Sin"(%arg53) : (f32) -> f32
    %47 = "spirv.GL.Sin"(%arg54) : (vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "pow"}> ({
  ^bb0(%arg51: f32, %arg52: vector<3xf16>):
    %44 = "spirv.GL.Pow"(%arg51, %arg51) : (f32, f32) -> f32
    %45 = "spirv.GL.Pow"(%arg52, %arg52) : (vector<3xf16>, vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "fma"}> ({
  ^bb0(%arg49: f32, %arg50: vector<3xf16>):
    %42 = "spirv.GL.Fma"(%arg49, %arg49, %arg49) : (f32, f32, f32) -> f32
    %43 = "spirv.GL.Fma"(%arg50, %arg50, %arg50) : (vector<3xf16>, vector<3xf16>, vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i16, vector<3xi32>) -> (), sym_name = "sabs"}> ({
  ^bb0(%arg47: i16, %arg48: vector<3xi32>):
    %40 = "spirv.GL.SAbs"(%arg47) : (i16) -> i16
    %41 = "spirv.GL.SAbs"(%arg48) : (vector<3xi32>) -> vector<3xi32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i16, vector<3xi32>) -> (), sym_name = "smax"}> ({
  ^bb0(%arg45: i16, %arg46: vector<3xi32>):
    %38 = "spirv.GL.SMax"(%arg45, %arg45) : (i16, i16) -> i16
    %39 = "spirv.GL.SMax"(%arg46, %arg46) : (vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i16, vector<3xi32>) -> (), sym_name = "smin"}> ({
  ^bb0(%arg43: i16, %arg44: vector<3xi32>):
    %36 = "spirv.GL.SMin"(%arg43, %arg43) : (i16, i16) -> i16
    %37 = "spirv.GL.SMin"(%arg44, %arg44) : (vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i16, vector<3xi32>) -> (), sym_name = "umax"}> ({
  ^bb0(%arg41: i16, %arg42: vector<3xi32>):
    %34 = "spirv.GL.UMax"(%arg41, %arg41) : (i16, i16) -> i16
    %35 = "spirv.GL.UMax"(%arg42, %arg42) : (vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i16, vector<3xi32>) -> (), sym_name = "umin"}> ({
  ^bb0(%arg39: i16, %arg40: vector<3xi32>):
    %32 = "spirv.GL.UMin"(%arg39, %arg39) : (i16, i16) -> i16
    %33 = "spirv.GL.UMin"(%arg40, %arg40) : (vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i16, i16, i16) -> (), sym_name = "sclamp"}> ({
  ^bb0(%arg36: i16, %arg37: i16, %arg38: i16):
    %31 = "spirv.GL.SClamp"(%arg36, %arg37, %arg38) : (i16, i16, i16) -> i16
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, i32, i32) -> (), sym_name = "uclamp"}> ({
  ^bb0(%arg33: i32, %arg34: i32, %arg35: i32):
    %30 = "spirv.GL.UClamp"(%arg33, %arg34, %arg35) : (i32, i32, i32) -> i32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "sqrt"}> ({
  ^bb0(%arg31: f32, %arg32: vector<3xf16>):
    %28 = "spirv.GL.Sqrt"(%arg31) : (f32) -> f32
    %29 = "spirv.GL.Sqrt"(%arg32) : (vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "tan"}> ({
  ^bb0(%arg30: f32):
    %27 = "spirv.GL.Tan"(%arg30) : (f32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "tanh"}> ({
  ^bb0(%arg29: f32):
    %26 = "spirv.GL.Tanh"(%arg29) : (f32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "exp2"}> ({
  ^bb0(%arg27: f32, %arg28: vector<3xf16>):
    %24 = "spirv.GL.Exp2"(%arg27) : (f32) -> f32
    %25 = "spirv.GL.Exp2"(%arg28) : (vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "log2"}> ({
  ^bb0(%arg25: f32, %arg26: vector<3xf16>):
    %22 = "spirv.GL.Log2"(%arg25) : (f32) -> f32
    %23 = "spirv.GL.Log2"(%arg26) : (vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "round"}> ({
  ^bb0(%arg23: f32, %arg24: vector<3xf16>):
    %20 = "spirv.GL.Round"(%arg23) : (f32) -> f32
    %21 = "spirv.GL.Round"(%arg24) : (vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "round_even"}> ({
  ^bb0(%arg21: f32, %arg22: vector<3xf16>):
    %18 = "spirv.GL.RoundEven"(%arg21) : (f32) -> f32
    %19 = "spirv.GL.RoundEven"(%arg22) : (vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "sinh"}> ({
  ^bb0(%arg19: f32, %arg20: vector<3xf16>):
    %16 = "spirv.GL.Sinh"(%arg19) : (f32) -> f32
    %17 = "spirv.GL.Sinh"(%arg20) : (vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "cosh"}> ({
  ^bb0(%arg17: f32, %arg18: vector<3xf16>):
    %14 = "spirv.GL.Cosh"(%arg17) : (f32) -> f32
    %15 = "spirv.GL.Cosh"(%arg18) : (vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "inverse_sqrt"}> ({
  ^bb0(%arg16: f32):
    %13 = "spirv.GL.InverseSqrt"(%arg16) : (f32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf32>) -> (), sym_name = "radians"}> ({
  ^bb0(%arg14: f32, %arg15: vector<3xf32>):
    %11 = "spirv.GL.Radians"(%arg14) : (f32) -> f32
    %12 = "spirv.GL.Radians"(%arg15) : (vector<3xf32>) -> vector<3xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf32>) -> (), sym_name = "degrees"}> ({
  ^bb0(%arg12: f32, %arg13: vector<3xf32>):
    %9 = "spirv.GL.Degrees"(%arg12) : (f32) -> f32
    %10 = "spirv.GL.Degrees"(%arg13) : (vector<3xf32>) -> vector<3xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "trunc"}> ({
  ^bb0(%arg10: f32, %arg11: vector<3xf16>):
    %7 = "spirv.GL.Trunc"(%arg10) : (f32) -> f32
    %8 = "spirv.GL.Trunc"(%arg11) : (vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "asin_acos_atan"}> ({
  ^bb0(%arg8: f32, %arg9: vector<3xf16>):
    %4 = "spirv.GL.Asin"(%arg8) : (f32) -> f32
    %5 = "spirv.GL.Acos"(%arg9) : (vector<3xf16>) -> vector<3xf16>
    %6 = "spirv.GL.Atan"(%arg8) : (f32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf16>) -> (), sym_name = "fract"}> ({
  ^bb0(%arg6: f32, %arg7: vector<3xf16>):
    %2 = "spirv.GL.Fract"(%arg6) : (f32) -> f32
    %3 = "spirv.GL.Fract"(%arg7) : (vector<3xf16>) -> vector<3xf16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32, f32) -> (), sym_name = "fmix_scalar"}> ({
  ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
    %1 = "spirv.GL.FMix"(%arg3, %arg4, %arg5) : (f32, f32, f32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>, vector<4xf32>, vector<4xf32>) -> (), sym_name = "fmix_vector"}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: vector<4xf32>, %arg2: vector<4xf32>):
    %0 = "spirv.GL.FMix"(%arg0, %arg1, %arg2) : (vector<4xf32>, vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_2 {
            input: r#"spirv.module Physical64 OpenCL requires #spirv.vce<v1.0, [Kernel, Addresses, Vector16, Linkage], []> {
  spirv.func @float_insts(%arg0 : f32) "None" {
    %0 = spirv.CL.exp %arg0 : f32
    %1 = spirv.CL.fabs %arg0 : f32
    %2 = spirv.CL.sin %arg0 : f32
    %3 = spirv.CL.cos %arg0 : f32
    %4 = spirv.CL.log %arg0 : f32
    %exp2 = spirv.CL.exp2 %arg0 : f32
    %exp10 = spirv.CL.exp10 %arg0 : f32
    %log2 = spirv.CL.log2 %arg0 : f32
    %log10 = spirv.CL.log10 %arg0 : f32
    %5 = spirv.CL.sqrt %arg0 : f32
    %6 = spirv.CL.ceil %arg0 : f32
    %7 = spirv.CL.floor %arg0 : f32
    %8 = spirv.CL.pow %arg0, %arg0 : f32
    %9 = spirv.CL.rsqrt %arg0 : f32
    %10 = spirv.CL.erf %arg0 : f32
    %erfc = spirv.CL.erfc %arg0 : f32
    %11 = spirv.CL.trunc %arg0 : f32
    %12 = spirv.CL.cbrt %arg0 : f32
    %copysign = spirv.CL.copysign %arg0, %arg0 : f32
    %expm1 = spirv.CL.expm1 %arg0 : f32
    %fdim = spirv.CL.fdim %arg0, %arg0 : f32
    %fmod = spirv.CL.fmod %arg0, %arg0 : f32
    %hypot = spirv.CL.hypot %arg0, %arg0 : f32
    %log1p = spirv.CL.log1p %arg0 : f32
    spirv.Return
  }

  spirv.func @integer_insts(%arg0 : i32) "None" {
    %0 = spirv.CL.s_abs %arg0 : i32
    %1 = spirv.CL.clz %arg0 : i32
    spirv.Return
  }

  spirv.func @vector_size16(%arg0 : vector<16xf32>) "None" {
    %0 = spirv.CL.fabs %arg0 : vector<16xf32>
    spirv.Return
  }

  spirv.func @fma(%arg0 : f32, %arg1 : f32, %arg2 : f32) "None" {
    %13 = spirv.CL.fma %arg0, %arg1, %arg2 : f32
    spirv.Return
  }

  spirv.func @float_int_insts(%arg0 : f32, %arg1 : i32) "None" {
    %0 = spirv.CL.ldexp %arg0, %arg1 : f32, i32 -> f32
    %1 = spirv.CL.pown %arg0, %arg1 : f32, i32 -> f32
    %2 = spirv.CL.rootn %arg0, %arg1 : f32, i32 -> f32
    spirv.Return
  }

  spirv.func @float_int_vec_insts(%arg0 : vector<3xf32>, %arg1 : vector<3xi32>) "None" {
    %0 = spirv.CL.ldexp %arg0, %arg1 : vector<3xf32>, vector<3xi32> -> vector<3xf32>
    %1 = spirv.CL.pown %arg0, %arg1 : vector<3xf32>, vector<3xi32> -> vector<3xf32>
    %2 = spirv.CL.rootn %arg0, %arg1 : vector<3xf32>, vector<3xi32> -> vector<3xf32>
    spirv.Return
  }

  spirv.func @maxmin(%arg0 : f32, %arg1 : f32, %arg2 : i32, %arg3 : i32) "None" {
    %1 = spirv.CL.fmax %arg0, %arg1 : f32
    %2 = spirv.CL.s_max %arg2, %arg3 : i32
    %3 = spirv.CL.u_max %arg2, %arg3 : i32

    %4 = spirv.CL.fmin %arg0, %arg1 : f32
    %5 = spirv.CL.s_min %arg2, %arg3 : i32
    %6 = spirv.CL.u_min %arg2, %arg3 : i32
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Physical64 OpenCL requires #spirv.vce<v1.0, [Kernel, Addresses, Vector16, Linkage], []> {
    spirv.func @float_insts(%arg0: f32) "None" {
      %0 = spirv.CL.exp %arg0 : f32
      %1 = spirv.CL.fabs %arg0 : f32
      %2 = spirv.CL.sin %arg0 : f32
      %3 = spirv.CL.cos %arg0 : f32
      %4 = spirv.CL.log %arg0 : f32
      %5 = spirv.CL.exp2 %arg0 : f32
      %6 = spirv.CL.exp10 %arg0 : f32
      %7 = spirv.CL.log2 %arg0 : f32
      %8 = spirv.CL.log10 %arg0 : f32
      %9 = spirv.CL.sqrt %arg0 : f32
      %10 = spirv.CL.ceil %arg0 : f32
      %11 = spirv.CL.floor %arg0 : f32
      %12 = spirv.CL.pow %arg0, %arg0 : f32
      %13 = spirv.CL.rsqrt %arg0 : f32
      %14 = spirv.CL.erf %arg0 : f32
      %15 = spirv.CL.erfc %arg0 : f32
      %16 = spirv.CL.trunc %arg0 : f32
      %17 = spirv.CL.cbrt %arg0 : f32
      %18 = spirv.CL.copysign %arg0, %arg0 : f32
      %19 = spirv.CL.expm1 %arg0 : f32
      %20 = spirv.CL.fdim %arg0, %arg0 : f32
      %21 = spirv.CL.fmod %arg0, %arg0 : f32
      %22 = spirv.CL.hypot %arg0, %arg0 : f32
      %23 = spirv.CL.log1p %arg0 : f32
      spirv.Return
    }
    spirv.func @integer_insts(%arg0: i32) "None" {
      %0 = spirv.CL.s_abs %arg0 : i32
      %1 = spirv.CL.clz %arg0 : i32
      spirv.Return
    }
    spirv.func @vector_size16(%arg0: vector<16xf32>) "None" {
      %0 = spirv.CL.fabs %arg0 : vector<16xf32>
      spirv.Return
    }
    spirv.func @fma(%arg0: f32, %arg1: f32, %arg2: f32) "None" {
      %0 = spirv.CL.fma %arg0, %arg1, %arg2 : f32
      spirv.Return
    }
    spirv.func @float_int_insts(%arg0: f32, %arg1: i32) "None" {
      %0 = spirv.CL.ldexp %arg0, %arg1 : f32, i32 -> f32
      %1 = spirv.CL.pown %arg0, %arg1 : f32, i32 -> f32
      %2 = spirv.CL.rootn %arg0, %arg1 : f32, i32 -> f32
      spirv.Return
    }
    spirv.func @float_int_vec_insts(%arg0: vector<3xf32>, %arg1: vector<3xi32>) "None" {
      %0 = spirv.CL.ldexp %arg0, %arg1 : vector<3xf32>, vector<3xi32> -> vector<3xf32>
      %1 = spirv.CL.pown %arg0, %arg1 : vector<3xf32>, vector<3xi32> -> vector<3xf32>
      %2 = spirv.CL.rootn %arg0, %arg1 : vector<3xf32>, vector<3xi32> -> vector<3xf32>
      spirv.Return
    }
    spirv.func @maxmin(%arg0: f32, %arg1: f32, %arg2: i32, %arg3: i32) "None" {
      %0 = spirv.CL.fmax %arg0, %arg1 : f32
      %1 = spirv.CL.s_max %arg2, %arg3 : i32
      %2 = spirv.CL.u_max %arg2, %arg3 : i32
      %3 = spirv.CL.fmin %arg0, %arg1 : f32
      %4 = spirv.CL.s_min %arg2, %arg3 : i32
      %5 = spirv.CL.u_min %arg2, %arg3 : i32
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Physical64>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.0, [Kernel, Addresses, Vector16, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "float_insts"}> ({
    ^bb0(%arg13: f32):
      %16 = "spirv.CL.exp"(%arg13) : (f32) -> f32
      %17 = "spirv.CL.fabs"(%arg13) : (f32) -> f32
      %18 = "spirv.CL.sin"(%arg13) : (f32) -> f32
      %19 = "spirv.CL.cos"(%arg13) : (f32) -> f32
      %20 = "spirv.CL.log"(%arg13) : (f32) -> f32
      %21 = "spirv.CL.exp2"(%arg13) : (f32) -> f32
      %22 = "spirv.CL.exp10"(%arg13) : (f32) -> f32
      %23 = "spirv.CL.log2"(%arg13) : (f32) -> f32
      %24 = "spirv.CL.log10"(%arg13) : (f32) -> f32
      %25 = "spirv.CL.sqrt"(%arg13) : (f32) -> f32
      %26 = "spirv.CL.ceil"(%arg13) : (f32) -> f32
      %27 = "spirv.CL.floor"(%arg13) : (f32) -> f32
      %28 = "spirv.CL.pow"(%arg13, %arg13) : (f32, f32) -> f32
      %29 = "spirv.CL.rsqrt"(%arg13) : (f32) -> f32
      %30 = "spirv.CL.erf"(%arg13) : (f32) -> f32
      %31 = "spirv.CL.erfc"(%arg13) : (f32) -> f32
      %32 = "spirv.CL.trunc"(%arg13) : (f32) -> f32
      %33 = "spirv.CL.cbrt"(%arg13) : (f32) -> f32
      %34 = "spirv.CL.copysign"(%arg13, %arg13) : (f32, f32) -> f32
      %35 = "spirv.CL.expm1"(%arg13) : (f32) -> f32
      %36 = "spirv.CL.fdim"(%arg13, %arg13) : (f32, f32) -> f32
      %37 = "spirv.CL.fmod"(%arg13, %arg13) : (f32, f32) -> f32
      %38 = "spirv.CL.hypot"(%arg13, %arg13) : (f32, f32) -> f32
      %39 = "spirv.CL.log1p"(%arg13) : (f32) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "integer_insts"}> ({
    ^bb0(%arg12: i32):
      %14 = "spirv.CL.s_abs"(%arg12) : (i32) -> i32
      %15 = "spirv.CL.clz"(%arg12) : (i32) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<16xf32>) -> (), sym_name = "vector_size16"}> ({
    ^bb0(%arg11: vector<16xf32>):
      %13 = "spirv.CL.fabs"(%arg11) : (vector<16xf32>) -> vector<16xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32, f32) -> (), sym_name = "fma"}> ({
    ^bb0(%arg8: f32, %arg9: f32, %arg10: f32):
      %12 = "spirv.CL.fma"(%arg8, %arg9, %arg10) : (f32, f32, f32) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, i32) -> (), sym_name = "float_int_insts"}> ({
    ^bb0(%arg6: f32, %arg7: i32):
      %9 = "spirv.CL.ldexp"(%arg6, %arg7) : (f32, i32) -> f32
      %10 = "spirv.CL.pown"(%arg6, %arg7) : (f32, i32) -> f32
      %11 = "spirv.CL.rootn"(%arg6, %arg7) : (f32, i32) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xf32>, vector<3xi32>) -> (), sym_name = "float_int_vec_insts"}> ({
    ^bb0(%arg4: vector<3xf32>, %arg5: vector<3xi32>):
      %6 = "spirv.CL.ldexp"(%arg4, %arg5) : (vector<3xf32>, vector<3xi32>) -> vector<3xf32>
      %7 = "spirv.CL.pown"(%arg4, %arg5) : (vector<3xf32>, vector<3xi32>) -> vector<3xf32>
      %8 = "spirv.CL.rootn"(%arg4, %arg5) : (vector<3xf32>, vector<3xi32>) -> vector<3xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32, i32, i32) -> (), sym_name = "maxmin"}> ({
    ^bb0(%arg0: f32, %arg1: f32, %arg2: i32, %arg3: i32):
      %0 = "spirv.CL.fmax"(%arg0, %arg1) : (f32, f32) -> f32
      %1 = "spirv.CL.s_max"(%arg2, %arg3) : (i32, i32) -> i32
      %2 = "spirv.CL.u_max"(%arg2, %arg3) : (i32, i32) -> i32
      %3 = "spirv.CL.fmin"(%arg0, %arg1) : (f32, f32) -> f32
      %4 = "spirv.CL.s_min"(%arg2, %arg3) : (i32, i32) -> i32
      %5 = "spirv.CL.u_min"(%arg2, %arg3) : (i32, i32) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_3 {
            input: r#"//===----------------------------------------------------------------------===//
// Unary floating-point OpenCL ops mapped to LLVM intrinsics
//===----------------------------------------------------------------------===//

spirv.func @cl_unary_float(%arg0: f32, %arg1: vector<3xf32>) "None" {
  %0 = spirv.CL.ceil %arg0 : f32
  %1 = spirv.CL.cos %arg0 : f32
  %2 = spirv.CL.exp %arg0 : f32
  %3 = spirv.CL.exp2 %arg0 : f32
  %4 = spirv.CL.exp10 %arg0 : f32
  %5 = spirv.CL.fabs %arg0 : f32
  %6 = spirv.CL.floor %arg0 : f32
  %7 = spirv.CL.log %arg0 : f32
  %8 = spirv.CL.log2 %arg0 : f32
  %9 = spirv.CL.log10 %arg0 : f32
  %10 = spirv.CL.rint %arg0 : f32
  %11 = spirv.CL.round %arg0 : f32
  %12 = spirv.CL.sin %arg0 : f32
  %13 = spirv.CL.sinh %arg0 : f32
  %14 = spirv.CL.cosh %arg0 : f32
  %15 = spirv.CL.tan %arg0 : f32
  %16 = spirv.CL.tanh %arg0 : f32
  %17 = spirv.CL.asin %arg0 : f32
  %18 = spirv.CL.acos %arg0 : f32
  %19 = spirv.CL.atan %arg0 : f32
  %20 = spirv.CL.sqrt %arg0 : f32
  %21 = spirv.CL.trunc %arg0 : f32
  %22 = spirv.CL.sin %arg1 : vector<3xf32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// Binary floating-point OpenCL ops
//===----------------------------------------------------------------------===//

spirv.func @cl_binary_float(%arg0: f32, %arg1: f32) "None" {
  %0 = spirv.CL.pow %arg0, %arg1 : f32
  %1 = spirv.CL.atan2 %arg0, %arg1 : f32
  %2 = spirv.CL.fmax %arg0, %arg1 : f32
  %3 = spirv.CL.fmin %arg0, %arg1 : f32
  %4 = spirv.CL.copysign %arg0, %arg1 : f32
  %5 = spirv.CL.fmod %arg0, %arg1 : f32
  spirv.Return
}

//===----------------------------------------------------------------------===//
// Ternary FP OpenCL ops
//===----------------------------------------------------------------------===//

spirv.func @cl_fma(%arg0: f32, %arg1: f32, %arg2: f32) "None" {
  %0 = spirv.CL.fma %arg0, %arg1, %arg2 : f32
  spirv.Return
}

//===----------------------------------------------------------------------===//
// Integer OpenCL ops
//===----------------------------------------------------------------------===//

spirv.func @cl_integer(%arg0: i32, %arg1: i32) "None" {
  %0 = spirv.CL.s_max %arg0, %arg1 : i32
  %1 = spirv.CL.s_min %arg0, %arg1 : i32
  %2 = spirv.CL.u_max %arg0, %arg1 : i32
  %3 = spirv.CL.u_min %arg0, %arg1 : i32
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.CL.mix
//===----------------------------------------------------------------------===//

spirv.func @mix_scalar(%x: f32, %y: f32, %a: f32) "None" {
  %0 = spirv.CL.mix %x, %y, %a : f32
  spirv.Return
}

spirv.func @mix_vector(%x: vector<4xf32>, %y: vector<4xf32>, %a: vector<4xf32>) "None" {
  %0 = spirv.CL.mix %x, %y, %a : vector<4xf32>
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @cl_unary_float(%arg0: f32, %arg1: vector<3xf32>) "None" {
    %0 = spirv.CL.ceil %arg0 : f32
    %1 = spirv.CL.cos %arg0 : f32
    %2 = spirv.CL.exp %arg0 : f32
    %3 = spirv.CL.exp2 %arg0 : f32
    %4 = spirv.CL.exp10 %arg0 : f32
    %5 = spirv.CL.fabs %arg0 : f32
    %6 = spirv.CL.floor %arg0 : f32
    %7 = spirv.CL.log %arg0 : f32
    %8 = spirv.CL.log2 %arg0 : f32
    %9 = spirv.CL.log10 %arg0 : f32
    %10 = spirv.CL.rint %arg0 : f32
    %11 = spirv.CL.round %arg0 : f32
    %12 = spirv.CL.sin %arg0 : f32
    %13 = spirv.CL.sinh %arg0 : f32
    %14 = spirv.CL.cosh %arg0 : f32
    %15 = spirv.CL.tan %arg0 : f32
    %16 = spirv.CL.tanh %arg0 : f32
    %17 = spirv.CL.asin %arg0 : f32
    %18 = spirv.CL.acos %arg0 : f32
    %19 = spirv.CL.atan %arg0 : f32
    %20 = spirv.CL.sqrt %arg0 : f32
    %21 = spirv.CL.trunc %arg0 : f32
    %22 = spirv.CL.sin %arg1 : vector<3xf32>
    spirv.Return
  }
  spirv.func @cl_binary_float(%arg0: f32, %arg1: f32) "None" {
    %0 = spirv.CL.pow %arg0, %arg1 : f32
    %1 = spirv.CL.atan2 %arg0, %arg1 : f32
    %2 = spirv.CL.fmax %arg0, %arg1 : f32
    %3 = spirv.CL.fmin %arg0, %arg1 : f32
    %4 = spirv.CL.copysign %arg0, %arg1 : f32
    %5 = spirv.CL.fmod %arg0, %arg1 : f32
    spirv.Return
  }
  spirv.func @cl_fma(%arg0: f32, %arg1: f32, %arg2: f32) "None" {
    %0 = spirv.CL.fma %arg0, %arg1, %arg2 : f32
    spirv.Return
  }
  spirv.func @cl_integer(%arg0: i32, %arg1: i32) "None" {
    %0 = spirv.CL.s_max %arg0, %arg1 : i32
    %1 = spirv.CL.s_min %arg0, %arg1 : i32
    %2 = spirv.CL.u_max %arg0, %arg1 : i32
    %3 = spirv.CL.u_min %arg0, %arg1 : i32
    spirv.Return
  }
  spirv.func @mix_scalar(%arg0: f32, %arg1: f32, %arg2: f32) "None" {
    %0 = spirv.CL.mix %arg0, %arg1, %arg2 : f32
    spirv.Return
  }
  spirv.func @mix_vector(%arg0: vector<4xf32>, %arg1: vector<4xf32>, %arg2: vector<4xf32>) "None" {
    %0 = spirv.CL.mix %arg0, %arg1, %arg2 : vector<4xf32>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xf32>) -> (), sym_name = "cl_unary_float"}> ({
  ^bb0(%arg13: f32, %arg14: vector<3xf32>):
    %13 = "spirv.CL.ceil"(%arg13) : (f32) -> f32
    %14 = "spirv.CL.cos"(%arg13) : (f32) -> f32
    %15 = "spirv.CL.exp"(%arg13) : (f32) -> f32
    %16 = "spirv.CL.exp2"(%arg13) : (f32) -> f32
    %17 = "spirv.CL.exp10"(%arg13) : (f32) -> f32
    %18 = "spirv.CL.fabs"(%arg13) : (f32) -> f32
    %19 = "spirv.CL.floor"(%arg13) : (f32) -> f32
    %20 = "spirv.CL.log"(%arg13) : (f32) -> f32
    %21 = "spirv.CL.log2"(%arg13) : (f32) -> f32
    %22 = "spirv.CL.log10"(%arg13) : (f32) -> f32
    %23 = "spirv.CL.rint"(%arg13) : (f32) -> f32
    %24 = "spirv.CL.round"(%arg13) : (f32) -> f32
    %25 = "spirv.CL.sin"(%arg13) : (f32) -> f32
    %26 = "spirv.CL.sinh"(%arg13) : (f32) -> f32
    %27 = "spirv.CL.cosh"(%arg13) : (f32) -> f32
    %28 = "spirv.CL.tan"(%arg13) : (f32) -> f32
    %29 = "spirv.CL.tanh"(%arg13) : (f32) -> f32
    %30 = "spirv.CL.asin"(%arg13) : (f32) -> f32
    %31 = "spirv.CL.acos"(%arg13) : (f32) -> f32
    %32 = "spirv.CL.atan"(%arg13) : (f32) -> f32
    %33 = "spirv.CL.sqrt"(%arg13) : (f32) -> f32
    %34 = "spirv.CL.trunc"(%arg13) : (f32) -> f32
    %35 = "spirv.CL.sin"(%arg14) : (vector<3xf32>) -> vector<3xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32) -> (), sym_name = "cl_binary_float"}> ({
  ^bb0(%arg11: f32, %arg12: f32):
    %7 = "spirv.CL.pow"(%arg11, %arg12) : (f32, f32) -> f32
    %8 = "spirv.CL.atan2"(%arg11, %arg12) : (f32, f32) -> f32
    %9 = "spirv.CL.fmax"(%arg11, %arg12) : (f32, f32) -> f32
    %10 = "spirv.CL.fmin"(%arg11, %arg12) : (f32, f32) -> f32
    %11 = "spirv.CL.copysign"(%arg11, %arg12) : (f32, f32) -> f32
    %12 = "spirv.CL.fmod"(%arg11, %arg12) : (f32, f32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32, f32) -> (), sym_name = "cl_fma"}> ({
  ^bb0(%arg8: f32, %arg9: f32, %arg10: f32):
    %6 = "spirv.CL.fma"(%arg8, %arg9, %arg10) : (f32, f32, f32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, i32) -> (), sym_name = "cl_integer"}> ({
  ^bb0(%arg6: i32, %arg7: i32):
    %2 = "spirv.CL.s_max"(%arg6, %arg7) : (i32, i32) -> i32
    %3 = "spirv.CL.s_min"(%arg6, %arg7) : (i32, i32) -> i32
    %4 = "spirv.CL.u_max"(%arg6, %arg7) : (i32, i32) -> i32
    %5 = "spirv.CL.u_min"(%arg6, %arg7) : (i32, i32) -> i32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32, f32) -> (), sym_name = "mix_scalar"}> ({
  ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
    %1 = "spirv.CL.mix"(%arg3, %arg4, %arg5) : (f32, f32, f32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>, vector<4xf32>, vector<4xf32>) -> (), sym_name = "mix_vector"}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: vector<4xf32>, %arg2: vector<4xf32>):
    %0 = "spirv.CL.mix"(%arg0, %arg1, %arg2) : (vector<4xf32>, vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_4 {
            input: r#"spirv.module Logical OpenCL requires #spirv.vce<v1.0, [Kernel, Linkage], []> {
  spirv.func @any_vector(%arg0: vector<4xi1>) "None" {
    %0 = spirv.Any %arg0 : vector<4xi1>
    spirv.Return
  }
  spirv.func @all_vector(%arg0: vector<4xi1>) "None" {
    %0 = spirv.All %arg0 : vector<4xi1>
    spirv.Return
  }
  spirv.func @iequal_scalar(%arg0: i32, %arg1: i32)  "None" {
    %0 = spirv.IEqual %arg0, %arg1 : i32
    spirv.Return
  }
  spirv.func @inotequal_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
    %0 = spirv.INotEqual %arg0, %arg1 : vector<4xi32>
    spirv.Return
  }
  spirv.func @sgt_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
    %0 = spirv.SGreaterThan %arg0, %arg1 : vector<4xi32>
    spirv.Return
  }
  spirv.func @sge_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
    %0 = spirv.SGreaterThanEqual %arg0, %arg1 : vector<4xi32>
    spirv.Return
  }
  spirv.func @slt_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
    %0 = spirv.SLessThan %arg0, %arg1 : vector<4xi32>
    spirv.Return
  }
  spirv.func @slte_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
    %0 = spirv.SLessThanEqual %arg0, %arg1 : vector<4xi32>
    spirv.Return
  }
  spirv.func @ugt_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
    %0 = spirv.UGreaterThan %arg0, %arg1 : vector<4xi32>
    spirv.Return
  }
  spirv.func @ugte_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
    %0 = spirv.UGreaterThanEqual %arg0, %arg1 : vector<4xi32>
    spirv.Return
  }
  spirv.func @ult_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
    %0 = spirv.ULessThan %arg0, %arg1 : vector<4xi32>
    spirv.Return
  }
  spirv.func @ulte_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>)  "None" {
    %0 = spirv.ULessThanEqual %arg0, %arg1 : vector<4xi32>
    spirv.Return
  }
  spirv.func @cmpf(%arg0 : f32, %arg1 : f32) "None" {
    %1 = spirv.FOrdEqual %arg0, %arg1 : f32
    %2 = spirv.FOrdGreaterThan %arg0, %arg1 : f32
    %3 = spirv.FOrdGreaterThanEqual %arg0, %arg1 : f32
    %4 = spirv.FOrdLessThan %arg0, %arg1 : f32
    %5 = spirv.FOrdLessThanEqual %arg0, %arg1 : f32
    %6 = spirv.FOrdNotEqual %arg0, %arg1 : f32
    %7 = spirv.FUnordEqual %arg0, %arg1 : f32
    %8 = spirv.FUnordGreaterThan %arg0, %arg1 : f32
    %9 = spirv.FUnordGreaterThanEqual %arg0, %arg1 : f32
    %10 = spirv.FUnordLessThan %arg0, %arg1 : f32
    %11 = spirv.FUnordLessThanEqual %arg0, %arg1 : f32
    %12 = spirv.FUnordNotEqual %arg0, %arg1 : f32
    %13 = spirv.Ordered %arg0, %arg1 : f32
    %14 = spirv.Unordered %arg0, %arg1 : f32
    %15 = spirv.IsNan %arg0 : f32
    %16 = spirv.IsInf %arg1 : f32
    %17 = spirv.IsFinite %arg0 : f32
    %18 = spirv.IsNormal %arg0 : f32
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical OpenCL requires #spirv.vce<v1.0, [Kernel, Linkage], []> {
    spirv.func @any_vector(%arg0: vector<4xi1>) "None" {
      %0 = spirv.Any %arg0 : vector<4xi1>
      spirv.Return
    }
    spirv.func @all_vector(%arg0: vector<4xi1>) "None" {
      %0 = spirv.All %arg0 : vector<4xi1>
      spirv.Return
    }
    spirv.func @iequal_scalar(%arg0: i32, %arg1: i32) "None" {
      %0 = spirv.IEqual %arg0, %arg1 : i32
      spirv.Return
    }
    spirv.func @inotequal_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.INotEqual %arg0, %arg1 : vector<4xi32>
      spirv.Return
    }
    spirv.func @sgt_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.SGreaterThan %arg0, %arg1 : vector<4xi32>
      spirv.Return
    }
    spirv.func @sge_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.SGreaterThanEqual %arg0, %arg1 : vector<4xi32>
      spirv.Return
    }
    spirv.func @slt_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.SLessThan %arg0, %arg1 : vector<4xi32>
      spirv.Return
    }
    spirv.func @slte_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.SLessThanEqual %arg0, %arg1 : vector<4xi32>
      spirv.Return
    }
    spirv.func @ugt_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.UGreaterThan %arg0, %arg1 : vector<4xi32>
      spirv.Return
    }
    spirv.func @ugte_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.UGreaterThanEqual %arg0, %arg1 : vector<4xi32>
      spirv.Return
    }
    spirv.func @ult_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.ULessThan %arg0, %arg1 : vector<4xi32>
      spirv.Return
    }
    spirv.func @ulte_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.ULessThanEqual %arg0, %arg1 : vector<4xi32>
      spirv.Return
    }
    spirv.func @cmpf(%arg0: f32, %arg1: f32) "None" {
      %0 = spirv.FOrdEqual %arg0, %arg1 : f32
      %1 = spirv.FOrdGreaterThan %arg0, %arg1 : f32
      %2 = spirv.FOrdGreaterThanEqual %arg0, %arg1 : f32
      %3 = spirv.FOrdLessThan %arg0, %arg1 : f32
      %4 = spirv.FOrdLessThanEqual %arg0, %arg1 : f32
      %5 = spirv.FOrdNotEqual %arg0, %arg1 : f32
      %6 = spirv.FUnordEqual %arg0, %arg1 : f32
      %7 = spirv.FUnordGreaterThan %arg0, %arg1 : f32
      %8 = spirv.FUnordGreaterThanEqual %arg0, %arg1 : f32
      %9 = spirv.FUnordLessThan %arg0, %arg1 : f32
      %10 = spirv.FUnordLessThanEqual %arg0, %arg1 : f32
      %11 = spirv.FUnordNotEqual %arg0, %arg1 : f32
      %12 = spirv.Ordered %arg0, %arg1 : f32
      %13 = spirv.Unordered %arg0, %arg1 : f32
      %14 = spirv.IsNan %arg0 : f32
      %15 = spirv.IsInf %arg1 : f32
      %16 = spirv.IsFinite %arg0 : f32
      %17 = spirv.IsNormal %arg0 : f32
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.0, [Kernel, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi1>) -> (), sym_name = "any_vector"}> ({
    ^bb0(%arg23: vector<4xi1>):
      %29 = "spirv.Any"(%arg23) : (vector<4xi1>) -> i1
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi1>) -> (), sym_name = "all_vector"}> ({
    ^bb0(%arg22: vector<4xi1>):
      %28 = "spirv.All"(%arg22) : (vector<4xi1>) -> i1
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, i32) -> (), sym_name = "iequal_scalar"}> ({
    ^bb0(%arg20: i32, %arg21: i32):
      %27 = "spirv.IEqual"(%arg20, %arg21) : (i32, i32) -> i1
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "inotequal_vector"}> ({
    ^bb0(%arg18: vector<4xi32>, %arg19: vector<4xi32>):
      %26 = "spirv.INotEqual"(%arg18, %arg19) : (vector<4xi32>, vector<4xi32>) -> vector<4xi1>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "sgt_vector"}> ({
    ^bb0(%arg16: vector<4xi32>, %arg17: vector<4xi32>):
      %25 = "spirv.SGreaterThan"(%arg16, %arg17) : (vector<4xi32>, vector<4xi32>) -> vector<4xi1>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "sge_vector"}> ({
    ^bb0(%arg14: vector<4xi32>, %arg15: vector<4xi32>):
      %24 = "spirv.SGreaterThanEqual"(%arg14, %arg15) : (vector<4xi32>, vector<4xi32>) -> vector<4xi1>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "slt_vector"}> ({
    ^bb0(%arg12: vector<4xi32>, %arg13: vector<4xi32>):
      %23 = "spirv.SLessThan"(%arg12, %arg13) : (vector<4xi32>, vector<4xi32>) -> vector<4xi1>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "slte_vector"}> ({
    ^bb0(%arg10: vector<4xi32>, %arg11: vector<4xi32>):
      %22 = "spirv.SLessThanEqual"(%arg10, %arg11) : (vector<4xi32>, vector<4xi32>) -> vector<4xi1>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "ugt_vector"}> ({
    ^bb0(%arg8: vector<4xi32>, %arg9: vector<4xi32>):
      %21 = "spirv.UGreaterThan"(%arg8, %arg9) : (vector<4xi32>, vector<4xi32>) -> vector<4xi1>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "ugte_vector"}> ({
    ^bb0(%arg6: vector<4xi32>, %arg7: vector<4xi32>):
      %20 = "spirv.UGreaterThanEqual"(%arg6, %arg7) : (vector<4xi32>, vector<4xi32>) -> vector<4xi1>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "ult_vector"}> ({
    ^bb0(%arg4: vector<4xi32>, %arg5: vector<4xi32>):
      %19 = "spirv.ULessThan"(%arg4, %arg5) : (vector<4xi32>, vector<4xi32>) -> vector<4xi1>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "ulte_vector"}> ({
    ^bb0(%arg2: vector<4xi32>, %arg3: vector<4xi32>):
      %18 = "spirv.ULessThanEqual"(%arg2, %arg3) : (vector<4xi32>, vector<4xi32>) -> vector<4xi1>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32) -> (), sym_name = "cmpf"}> ({
    ^bb0(%arg0: f32, %arg1: f32):
      %0 = "spirv.FOrdEqual"(%arg0, %arg1) : (f32, f32) -> i1
      %1 = "spirv.FOrdGreaterThan"(%arg0, %arg1) : (f32, f32) -> i1
      %2 = "spirv.FOrdGreaterThanEqual"(%arg0, %arg1) : (f32, f32) -> i1
      %3 = "spirv.FOrdLessThan"(%arg0, %arg1) : (f32, f32) -> i1
      %4 = "spirv.FOrdLessThanEqual"(%arg0, %arg1) : (f32, f32) -> i1
      %5 = "spirv.FOrdNotEqual"(%arg0, %arg1) : (f32, f32) -> i1
      %6 = "spirv.FUnordEqual"(%arg0, %arg1) : (f32, f32) -> i1
      %7 = "spirv.FUnordGreaterThan"(%arg0, %arg1) : (f32, f32) -> i1
      %8 = "spirv.FUnordGreaterThanEqual"(%arg0, %arg1) : (f32, f32) -> i1
      %9 = "spirv.FUnordLessThan"(%arg0, %arg1) : (f32, f32) -> i1
      %10 = "spirv.FUnordLessThanEqual"(%arg0, %arg1) : (f32, f32) -> i1
      %11 = "spirv.FUnordNotEqual"(%arg0, %arg1) : (f32, f32) -> i1
      %12 = "spirv.Ordered"(%arg0, %arg1) : (f32, f32) -> i1
      %13 = "spirv.Unordered"(%arg0, %arg1) : (f32, f32) -> i1
      %14 = "spirv.IsNan"(%arg0) : (f32) -> i1
      %15 = "spirv.IsInf"(%arg1) : (f32) -> i1
      %16 = "spirv.IsFinite"(%arg0) : (f32) -> i1
      %17 = "spirv.IsNormal"(%arg0) : (f32) -> i1
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_5 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.3, [Shader, Linkage, GroupNonUniformBallot, GroupNonUniformArithmetic, GroupNonUniformClustered, GroupNonUniformShuffle, GroupNonUniformShuffleRelative, GroupNonUniformVote, GroupNonUniformQuad], []> {
  spirv.func @group_non_uniform_ballot(%predicate: i1) -> vector<4xi32> "None" {
  %0 = spirv.GroupNonUniformBallot <Workgroup> %predicate : vector<4xi32>
    spirv.ReturnValue %0: vector<4xi32>
  }

  spirv.func @group_non_uniform_broadcast(%value: f32) -> f32 "None" {
    %one = spirv.Constant 1 : i32
    %0 = spirv.GroupNonUniformBroadcast <Subgroup> %value, %one : f32, i32
    spirv.ReturnValue %0: f32
  }

  spirv.func @group_non_uniform_broadcast_first(%value: f32) -> f32 "None" {
    %0 = spirv.GroupNonUniformBroadcastFirst <Subgroup> %value : f32
    spirv.ReturnValue %0: f32
  }

  spirv.func @group_non_uniform_elect() -> i1 "None" {
    %0 = spirv.GroupNonUniformElect <Workgroup> : i1
    spirv.ReturnValue %0: i1
  }

  spirv.func @group_non_uniform_fadd_reduce(%val: f32) -> f32 "None" {
    %0 = spirv.GroupNonUniformFAdd <Workgroup> <Reduce> %val : f32 -> f32
    spirv.ReturnValue %0: f32
  }

  spirv.func @group_non_uniform_fmax_reduce(%val: f32) -> f32 "None" {
    %0 = spirv.GroupNonUniformFMax <Workgroup> <Reduce> %val : f32 -> f32
    spirv.ReturnValue %0: f32
  }

  spirv.func @group_non_uniform_fmin_reduce(%val: f32) -> f32 "None" {
    %0 = spirv.GroupNonUniformFMin <Workgroup> <Reduce> %val : f32 -> f32
    spirv.ReturnValue %0: f32
  }

  spirv.func @group_non_uniform_fmul_reduce(%val: f32) -> f32 "None" {
    %0 = spirv.GroupNonUniformFMul <Workgroup> <Reduce> %val : f32 -> f32
    spirv.ReturnValue %0: f32
  }

  spirv.func @group_non_uniform_iadd_reduce(%val: i32) -> i32 "None" {
    %0 = spirv.GroupNonUniformIAdd <Workgroup> <Reduce> %val : i32 -> i32
    spirv.ReturnValue %0: i32
  }

  spirv.func @group_non_uniform_iadd_clustered_reduce(%val: vector<2xi32>) -> vector<2xi32> "None" {
    %four = spirv.Constant 4 : i32
    %0 = spirv.GroupNonUniformIAdd <Workgroup> <ClusteredReduce> %val cluster_size(%four) : vector<2xi32>, i32 -> vector<2xi32>
    spirv.ReturnValue %0: vector<2xi32>
  }

  spirv.func @group_non_uniform_imul_reduce(%val: i32) -> i32 "None" {
    %0 = spirv.GroupNonUniformIMul <Workgroup> <Reduce> %val : i32 -> i32
    spirv.ReturnValue %0: i32
  }

  spirv.func @group_non_uniform_smax_reduce(%val: i32) -> i32 "None" {
    %0 = spirv.GroupNonUniformSMax <Workgroup> <Reduce> %val : i32 -> i32
    spirv.ReturnValue %0: i32
  }

  spirv.func @group_non_uniform_smin_reduce(%val: i32) -> i32 "None" {
    %0 = spirv.GroupNonUniformSMin <Workgroup> <Reduce> %val : i32 -> i32
    spirv.ReturnValue %0: i32
  }

  spirv.func @group_non_uniform_umax_reduce(%val: i32) -> i32 "None" {
    %0 = spirv.GroupNonUniformUMax <Workgroup> <Reduce> %val : i32 -> i32
    spirv.ReturnValue %0: i32
  }

  spirv.func @group_non_uniform_umin_reduce(%val: i32) -> i32 "None" {
    %0 = spirv.GroupNonUniformUMin <Workgroup> <Reduce> %val : i32 -> i32
    spirv.ReturnValue %0: i32
  }

  spirv.func @group_non_uniform_shuffle(%val: f32, %id: i32) -> f32 "None" {
    %0 = spirv.GroupNonUniformShuffle <Subgroup> %val, %id : f32, i32
    spirv.ReturnValue %0: f32
  }

  spirv.func @group_non_uniform_shuffle_up(%val: f32, %id: i32) -> f32 "None" {
    %0 = spirv.GroupNonUniformShuffleUp <Subgroup> %val, %id : f32, i32
    spirv.ReturnValue %0: f32
  }

  spirv.func @group_non_uniform_shuffle_down(%val: f32, %id: i32) -> f32 "None" {
    %0 = spirv.GroupNonUniformShuffleDown <Subgroup> %val, %id : f32, i32
    spirv.ReturnValue %0: f32
  }

  spirv.func @group_non_uniform_shuffle_xor(%val: f32, %id: i32) -> f32 "None" {
    %0 = spirv.GroupNonUniformShuffleXor <Subgroup> %val, %id : f32, i32
    spirv.ReturnValue %0: f32
  }

  spirv.func @group_non_uniform_all(%pred: i1) -> i1 "None" {
    %0 = spirv.GroupNonUniformAll <Subgroup> %pred : i1
    spirv.ReturnValue %0: i1
  }

  spirv.func @group_non_uniform_any(%pred: i1) -> i1 "None" {
    %0 = spirv.GroupNonUniformAny <Subgroup> %pred : i1
    spirv.ReturnValue %0: i1
  }

  spirv.func @group_non_uniform_all_equal(%val: vector<4xi32>) -> i1 "None" {
    %0 = spirv.GroupNonUniformAllEqual <Subgroup> %val : vector<4xi32>, i1
    spirv.ReturnValue %0: i1
  }

  spirv.func @group_non_uniform_quad_swap_vec(%val: vector<4xf32>) -> vector<4xf32> "None" {
    %0 = spirv.GroupNonUniformQuadSwap <Subgroup> <Vertical> %val : vector<4xf32>
    spirv.ReturnValue %0: vector<4xf32>
  }

  spirv.func @group_non_uniform_quad_swap_scalar(%val: f32) -> f32 "None" {
    %0 = spirv.GroupNonUniformQuadSwap <Subgroup> <Horizontal> %val : f32
    spirv.ReturnValue %0: f32
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.3, [Shader, Linkage, GroupNonUniformBallot, GroupNonUniformArithmetic, GroupNonUniformClustered, GroupNonUniformShuffle, GroupNonUniformShuffleRelative, GroupNonUniformVote, GroupNonUniformQuad], []> {
    spirv.func @group_non_uniform_ballot(%arg0: i1) -> vector<4xi32> "None" {
      %0 = spirv.GroupNonUniformBallot <Workgroup> %arg0 : vector<4xi32>
      spirv.ReturnValue %0 : vector<4xi32>
    }
    spirv.func @group_non_uniform_broadcast(%arg0: f32) -> f32 "None" {
      %cst1_i32 = spirv.Constant 1 : i32
      %0 = spirv.GroupNonUniformBroadcast <Subgroup> %arg0, %cst1_i32 : f32, i32
      spirv.ReturnValue %0 : f32
    }
    spirv.func @group_non_uniform_broadcast_first(%arg0: f32) -> f32 "None" {
      %0 = spirv.GroupNonUniformBroadcastFirst <Subgroup> %arg0 : f32
      spirv.ReturnValue %0 : f32
    }
    spirv.func @group_non_uniform_elect() -> i1 "None" {
      %0 = spirv.GroupNonUniformElect <Workgroup> : i1
      spirv.ReturnValue %0 : i1
    }
    spirv.func @group_non_uniform_fadd_reduce(%arg0: f32) -> f32 "None" {
      %0 = spirv.GroupNonUniformFAdd <Workgroup> <Reduce> %arg0 : f32 -> f32
      spirv.ReturnValue %0 : f32
    }
    spirv.func @group_non_uniform_fmax_reduce(%arg0: f32) -> f32 "None" {
      %0 = spirv.GroupNonUniformFMax <Workgroup> <Reduce> %arg0 : f32 -> f32
      spirv.ReturnValue %0 : f32
    }
    spirv.func @group_non_uniform_fmin_reduce(%arg0: f32) -> f32 "None" {
      %0 = spirv.GroupNonUniformFMin <Workgroup> <Reduce> %arg0 : f32 -> f32
      spirv.ReturnValue %0 : f32
    }
    spirv.func @group_non_uniform_fmul_reduce(%arg0: f32) -> f32 "None" {
      %0 = spirv.GroupNonUniformFMul <Workgroup> <Reduce> %arg0 : f32 -> f32
      spirv.ReturnValue %0 : f32
    }
    spirv.func @group_non_uniform_iadd_reduce(%arg0: i32) -> i32 "None" {
      %0 = spirv.GroupNonUniformIAdd <Workgroup> <Reduce> %arg0 : i32 -> i32
      spirv.ReturnValue %0 : i32
    }
    spirv.func @group_non_uniform_iadd_clustered_reduce(%arg0: vector<2xi32>) -> vector<2xi32> "None" {
      %cst4_i32 = spirv.Constant 4 : i32
      %0 = spirv.GroupNonUniformIAdd <Workgroup> <ClusteredReduce> %arg0 cluster_size(%cst4_i32) : vector<2xi32>, i32 -> vector<2xi32>
      spirv.ReturnValue %0 : vector<2xi32>
    }
    spirv.func @group_non_uniform_imul_reduce(%arg0: i32) -> i32 "None" {
      %0 = spirv.GroupNonUniformIMul <Workgroup> <Reduce> %arg0 : i32 -> i32
      spirv.ReturnValue %0 : i32
    }
    spirv.func @group_non_uniform_smax_reduce(%arg0: i32) -> i32 "None" {
      %0 = spirv.GroupNonUniformSMax <Workgroup> <Reduce> %arg0 : i32 -> i32
      spirv.ReturnValue %0 : i32
    }
    spirv.func @group_non_uniform_smin_reduce(%arg0: i32) -> i32 "None" {
      %0 = spirv.GroupNonUniformSMin <Workgroup> <Reduce> %arg0 : i32 -> i32
      spirv.ReturnValue %0 : i32
    }
    spirv.func @group_non_uniform_umax_reduce(%arg0: i32) -> i32 "None" {
      %0 = spirv.GroupNonUniformUMax <Workgroup> <Reduce> %arg0 : i32 -> i32
      spirv.ReturnValue %0 : i32
    }
    spirv.func @group_non_uniform_umin_reduce(%arg0: i32) -> i32 "None" {
      %0 = spirv.GroupNonUniformUMin <Workgroup> <Reduce> %arg0 : i32 -> i32
      spirv.ReturnValue %0 : i32
    }
    spirv.func @group_non_uniform_shuffle(%arg0: f32, %arg1: i32) -> f32 "None" {
      %0 = spirv.GroupNonUniformShuffle <Subgroup> %arg0, %arg1 : f32, i32
      spirv.ReturnValue %0 : f32
    }
    spirv.func @group_non_uniform_shuffle_up(%arg0: f32, %arg1: i32) -> f32 "None" {
      %0 = spirv.GroupNonUniformShuffleUp <Subgroup> %arg0, %arg1 : f32, i32
      spirv.ReturnValue %0 : f32
    }
    spirv.func @group_non_uniform_shuffle_down(%arg0: f32, %arg1: i32) -> f32 "None" {
      %0 = spirv.GroupNonUniformShuffleDown <Subgroup> %arg0, %arg1 : f32, i32
      spirv.ReturnValue %0 : f32
    }
    spirv.func @group_non_uniform_shuffle_xor(%arg0: f32, %arg1: i32) -> f32 "None" {
      %0 = spirv.GroupNonUniformShuffleXor <Subgroup> %arg0, %arg1 : f32, i32
      spirv.ReturnValue %0 : f32
    }
    spirv.func @group_non_uniform_all(%arg0: i1) -> i1 "None" {
      %0 = spirv.GroupNonUniformAll <Subgroup> %arg0 : i1
      spirv.ReturnValue %0 : i1
    }
    spirv.func @group_non_uniform_any(%arg0: i1) -> i1 "None" {
      %0 = spirv.GroupNonUniformAny <Subgroup> %arg0 : i1
      spirv.ReturnValue %0 : i1
    }
    spirv.func @group_non_uniform_all_equal(%arg0: vector<4xi32>) -> i1 "None" {
      %0 = spirv.GroupNonUniformAllEqual <Subgroup> %arg0 : vector<4xi32>, i1
      spirv.ReturnValue %0 : i1
    }
    spirv.func @group_non_uniform_quad_swap_vec(%arg0: vector<4xf32>) -> vector<4xf32> "None" {
      %0 = spirv.GroupNonUniformQuadSwap <Subgroup> <Vertical> %arg0 : vector<4xf32>
      spirv.ReturnValue %0 : vector<4xf32>
    }
    spirv.func @group_non_uniform_quad_swap_scalar(%arg0: f32) -> f32 "None" {
      %0 = spirv.GroupNonUniformQuadSwap <Subgroup> <Horizontal> %arg0 : f32
      spirv.ReturnValue %0 : f32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.3, [Shader, Linkage, GroupNonUniformBallot, GroupNonUniformArithmetic, GroupNonUniformClustered, GroupNonUniformShuffle, GroupNonUniformShuffleRelative, GroupNonUniformVote, GroupNonUniformQuad], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> vector<4xi32>, sym_name = "group_non_uniform_ballot"}> ({
    ^bb0(%arg26: i1):
      %25 = "spirv.GroupNonUniformBallot"(%arg26) <{execution_scope = #spirv.scope<Workgroup>}> : (i1) -> vector<4xi32>
      "spirv.ReturnValue"(%25) : (vector<4xi32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_non_uniform_broadcast"}> ({
    ^bb0(%arg25: f32):
      %23 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
      %24 = "spirv.GroupNonUniformBroadcast"(%arg25, %23) <{execution_scope = #spirv.scope<Subgroup>}> : (f32, i32) -> f32
      "spirv.ReturnValue"(%24) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_non_uniform_broadcast_first"}> ({
    ^bb0(%arg24: f32):
      %22 = "spirv.GroupNonUniformBroadcastFirst"(%arg24) <{execution_scope = #spirv.scope<Subgroup>}> : (f32) -> f32
      "spirv.ReturnValue"(%22) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> i1, sym_name = "group_non_uniform_elect"}> ({
      %21 = "spirv.GroupNonUniformElect"() <{execution_scope = #spirv.scope<Workgroup>}> : () -> i1
      "spirv.ReturnValue"(%21) : (i1) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_non_uniform_fadd_reduce"}> ({
    ^bb0(%arg23: f32):
      %20 = "spirv.GroupNonUniformFAdd"(%arg23) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (f32) -> f32
      "spirv.ReturnValue"(%20) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_non_uniform_fmax_reduce"}> ({
    ^bb0(%arg22: f32):
      %19 = "spirv.GroupNonUniformFMax"(%arg22) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (f32) -> f32
      "spirv.ReturnValue"(%19) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_non_uniform_fmin_reduce"}> ({
    ^bb0(%arg21: f32):
      %18 = "spirv.GroupNonUniformFMin"(%arg21) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (f32) -> f32
      "spirv.ReturnValue"(%18) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_non_uniform_fmul_reduce"}> ({
    ^bb0(%arg20: f32):
      %17 = "spirv.GroupNonUniformFMul"(%arg20) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (f32) -> f32
      "spirv.ReturnValue"(%17) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_non_uniform_iadd_reduce"}> ({
    ^bb0(%arg19: i32):
      %16 = "spirv.GroupNonUniformIAdd"(%arg19) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%16) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xi32>) -> vector<2xi32>, sym_name = "group_non_uniform_iadd_clustered_reduce"}> ({
    ^bb0(%arg18: vector<2xi32>):
      %14 = "spirv.Constant"() <{value = 4 : i32}> : () -> i32
      %15 = "spirv.GroupNonUniformIAdd"(%arg18, %14) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<ClusteredReduce>}> : (vector<2xi32>, i32) -> vector<2xi32>
      "spirv.ReturnValue"(%15) : (vector<2xi32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_non_uniform_imul_reduce"}> ({
    ^bb0(%arg17: i32):
      %13 = "spirv.GroupNonUniformIMul"(%arg17) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%13) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_non_uniform_smax_reduce"}> ({
    ^bb0(%arg16: i32):
      %12 = "spirv.GroupNonUniformSMax"(%arg16) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%12) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_non_uniform_smin_reduce"}> ({
    ^bb0(%arg15: i32):
      %11 = "spirv.GroupNonUniformSMin"(%arg15) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%11) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_non_uniform_umax_reduce"}> ({
    ^bb0(%arg14: i32):
      %10 = "spirv.GroupNonUniformUMax"(%arg14) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%10) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_non_uniform_umin_reduce"}> ({
    ^bb0(%arg13: i32):
      %9 = "spirv.GroupNonUniformUMin"(%arg13) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%9) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, i32) -> f32, sym_name = "group_non_uniform_shuffle"}> ({
    ^bb0(%arg11: f32, %arg12: i32):
      %8 = "spirv.GroupNonUniformShuffle"(%arg11, %arg12) <{execution_scope = #spirv.scope<Subgroup>}> : (f32, i32) -> f32
      "spirv.ReturnValue"(%8) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, i32) -> f32, sym_name = "group_non_uniform_shuffle_up"}> ({
    ^bb0(%arg9: f32, %arg10: i32):
      %7 = "spirv.GroupNonUniformShuffleUp"(%arg9, %arg10) <{execution_scope = #spirv.scope<Subgroup>}> : (f32, i32) -> f32
      "spirv.ReturnValue"(%7) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, i32) -> f32, sym_name = "group_non_uniform_shuffle_down"}> ({
    ^bb0(%arg7: f32, %arg8: i32):
      %6 = "spirv.GroupNonUniformShuffleDown"(%arg7, %arg8) <{execution_scope = #spirv.scope<Subgroup>}> : (f32, i32) -> f32
      "spirv.ReturnValue"(%6) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, i32) -> f32, sym_name = "group_non_uniform_shuffle_xor"}> ({
    ^bb0(%arg5: f32, %arg6: i32):
      %5 = "spirv.GroupNonUniformShuffleXor"(%arg5, %arg6) <{execution_scope = #spirv.scope<Subgroup>}> : (f32, i32) -> f32
      "spirv.ReturnValue"(%5) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> i1, sym_name = "group_non_uniform_all"}> ({
    ^bb0(%arg4: i1):
      %4 = "spirv.GroupNonUniformAll"(%arg4) <{execution_scope = #spirv.scope<Subgroup>}> : (i1) -> i1
      "spirv.ReturnValue"(%4) : (i1) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> i1, sym_name = "group_non_uniform_any"}> ({
    ^bb0(%arg3: i1):
      %3 = "spirv.GroupNonUniformAny"(%arg3) <{execution_scope = #spirv.scope<Subgroup>}> : (i1) -> i1
      "spirv.ReturnValue"(%3) : (i1) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>) -> i1, sym_name = "group_non_uniform_all_equal"}> ({
    ^bb0(%arg2: vector<4xi32>):
      %2 = "spirv.GroupNonUniformAllEqual"(%arg2) <{execution_scope = #spirv.scope<Subgroup>}> : (vector<4xi32>) -> i1
      "spirv.ReturnValue"(%2) : (i1) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>) -> vector<4xf32>, sym_name = "group_non_uniform_quad_swap_vec"}> ({
    ^bb0(%arg1: vector<4xf32>):
      %1 = "spirv.GroupNonUniformQuadSwap"(%arg1) <{direction = #spirv.quad_swap_direction<Vertical>, execution_scope = #spirv.scope<Subgroup>}> : (vector<4xf32>) -> vector<4xf32>
      "spirv.ReturnValue"(%1) : (vector<4xf32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_non_uniform_quad_swap_scalar"}> ({
    ^bb0(%arg0: f32):
      %0 = "spirv.GroupNonUniformQuadSwap"(%arg0) <{direction = #spirv.quad_swap_direction<Horizontal>, execution_scope = #spirv.scope<Subgroup>}> : (f32) -> f32
      "spirv.ReturnValue"(%0) : (f32) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_6 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.3, [Shader, GroupNonUniformArithmetic], [SPV_KHR_non_semantic_info, SPV_KHR_storage_buffer_storage_class]> attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformArithmetic], [SPV_KHR_non_semantic_info, SPV_KHR_storage_buffer_storage_class]>, #spirv.resource_limits<>>} {
  spirv.GlobalVariable @var0 bind(0, 1) : !spirv.ptr<f32, Input>
  spirv.func @arithmetic(%arg0 : vector<4xf32>, %arg1 : vector<4xf32>) "None" {
    %0 = spirv.FAdd %arg0, %arg1 : vector<4xf32>
    %1 = spirv.FNegate %arg0 : vector<4xf32>
    spirv.Return
  }

  spirv.func @atomic(%ptr: !spirv.ptr<i32, Workgroup>, %value: i32, %comparator: i32) "None" {
    %1 = spirv.AtomicAnd <Device> <None> %ptr, %value : !spirv.ptr<i32, Workgroup>
    spirv.Return
  }

  spirv.func @bitwiser(%arg0 : i32, %arg1 : i32) "None" {
    %0 = spirv.BitwiseAnd %arg0, %arg1 : i32
    spirv.Return
  }

  spirv.func @convert(%arg0 : f32) "None" {
    %0 = spirv.ConvertFToU %arg0 : f32 to i32
    spirv.Return
  }

  spirv.func @composite(%arg0 : !spirv.struct<(f32, !spirv.struct<(!spirv.array<4xf32>, f32)>)>, %arg1: !spirv.array<4xf32>, %arg2 : f32, %arg3 : f32) "None" {
    %0 = spirv.CompositeInsert %arg1, %arg0[1 : i32, 0 : i32] : !spirv.array<4xf32> into !spirv.struct<(f32, !spirv.struct<(!spirv.array<4xf32>, f32)>)>
    %1 = spirv.CompositeConstruct %arg2, %arg3 : (f32, f32) -> vector<2xf32>
    spirv.Return
  }

  spirv.func @group_non_uniform(%val: f32) "None" {
    %0 = spirv.GroupNonUniformFAdd <Workgroup> <Reduce> %val : f32 -> f32
    spirv.Return
  }

  spirv.func @local_var() "None" {
    %zero = spirv.Constant 0: i32
    %var = spirv.Variable init(%zero) : !spirv.ptr<i32, Function>
    spirv.Return
  }

  spirv.func @logical(%arg0: i32, %arg1: i32) "None" {
    %0 = spirv.IEqual %arg0, %arg1 : i32
    spirv.Return
  }

  spirv.func @memory_accesses(%arg0 : !spirv.ptr<!spirv.array<4x!spirv.array<4xf32>>, StorageBuffer>, %arg1 : i32, %arg2 : i32) "None" {
    %2 = spirv.AccessChain %arg0[%arg1, %arg2] : !spirv.ptr<!spirv.array<4x!spirv.array<4xf32>>, StorageBuffer>, i32, i32 -> !spirv.ptr<f32, StorageBuffer>
    %3 = spirv.Load "StorageBuffer" %2 : f32
    spirv.Store "StorageBuffer" %2, %3 : f32
    spirv.Return
  }

  spirv.func @loop(%count : i32) -> () "None" {
    %zero = spirv.Constant 0: i32
    %one = spirv.Constant 1: i32
    %ivar = spirv.Variable init(%zero) : !spirv.ptr<i32, Function>
    %jvar = spirv.Variable init(%zero) : !spirv.ptr<i32, Function>
    spirv.mlir.loop {
      spirv.Branch ^header
    ^header:
      %ival0 = spirv.Load "Function" %ivar : i32
      %icmp = spirv.SLessThan %ival0, %count : i32
      spirv.BranchConditional %icmp, ^body, ^merge
    ^body:
      spirv.Store "Function" %jvar, %zero : i32
      spirv.mlir.loop {
        spirv.Branch ^header
      ^header:
        %jval0 = spirv.Load "Function" %jvar : i32
        %jcmp = spirv.SLessThan %jval0, %count : i32
        spirv.BranchConditional %jcmp, ^body, ^merge
      ^body:
        spirv.Branch ^continue
      ^continue:
        %jval1 = spirv.Load "Function" %jvar : i32
        %add = spirv.IAdd %jval1, %one : i32
        spirv.Store "Function" %jvar, %add : i32
        spirv.Branch ^header
      ^merge:
        spirv.mlir.merge
      }
      spirv.Branch ^continue
    ^continue:
      %ival1 = spirv.Load "Function" %ivar : i32
      %add = spirv.IAdd %ival1, %one : i32
      spirv.Store "Function" %ivar, %add : i32
      spirv.Branch ^header
    ^merge:
      spirv.mlir.merge
    }
    spirv.Return
  }

  spirv.func @selection(%cond: i1) -> () "None" {
    %zero = spirv.Constant 0: i32
    %one = spirv.Constant 1: i32
    %two = spirv.Constant 2: i32
    %var = spirv.Variable init(%zero) : !spirv.ptr<i32, Function>
    spirv.mlir.selection {
      spirv.BranchConditional %cond [5, 10], ^then, ^else
    ^then:
      spirv.Store "Function" %var, %one : i32
      spirv.Branch ^merge
    ^else:
      spirv.Store "Function" %var, %two : i32
      spirv.Branch ^merge
    ^merge:
      spirv.mlir.merge
    }
    spirv.Return
  }

  spirv.EntryPoint "GLCompute" @local_var
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.3, [Shader, GroupNonUniformArithmetic], [SPV_KHR_non_semantic_info, SPV_KHR_storage_buffer_storage_class]> attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformArithmetic], [SPV_KHR_non_semantic_info, SPV_KHR_storage_buffer_storage_class]>, #spirv.resource_limits<>>} {
    spirv.GlobalVariable @var0 bind(0, 1) : !spirv.ptr<f32, Input>
    spirv.func @arithmetic(%arg0: vector<4xf32>, %arg1: vector<4xf32>) "None" {
      %0 = spirv.FAdd %arg0, %arg1 : vector<4xf32>
      %1 = spirv.FNegate %arg0 : vector<4xf32>
      spirv.Return
    }
    spirv.func @atomic(%arg0: !spirv.ptr<i32, Workgroup>, %arg1: i32, %arg2: i32) "None" {
      %0 = spirv.AtomicAnd <Device> <None> %arg0, %arg1 : !spirv.ptr<i32, Workgroup>
      spirv.Return
    }
    spirv.func @bitwiser(%arg0: i32, %arg1: i32) "None" {
      %0 = spirv.BitwiseAnd %arg0, %arg1 : i32
      spirv.Return
    }
    spirv.func @convert(%arg0: f32) "None" {
      %0 = spirv.ConvertFToU %arg0 : f32 to i32
      spirv.Return
    }
    spirv.func @composite(%arg0: !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>, %arg1: !spirv.array<4 x f32>, %arg2: f32, %arg3: f32) "None" {
      %0 = spirv.CompositeInsert %arg1, %arg0[1 : i32, 0 : i32] : !spirv.array<4 x f32> into !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>
      %1 = spirv.CompositeConstruct %arg2, %arg3 : (f32, f32) -> vector<2xf32>
      spirv.Return
    }
    spirv.func @group_non_uniform(%arg0: f32) "None" {
      %0 = spirv.GroupNonUniformFAdd <Workgroup> <Reduce> %arg0 : f32 -> f32
      spirv.Return
    }
    spirv.func @local_var() "None" {
      %cst0_i32 = spirv.Constant 0 : i32
      %0 = spirv.Variable init(%cst0_i32) : !spirv.ptr<i32, Function>
      spirv.Return
    }
    spirv.func @logical(%arg0: i32, %arg1: i32) "None" {
      %0 = spirv.IEqual %arg0, %arg1 : i32
      spirv.Return
    }
    spirv.func @memory_accesses(%arg0: !spirv.ptr<!spirv.array<4 x !spirv.array<4 x f32>>, StorageBuffer>, %arg1: i32, %arg2: i32) "None" {
      %0 = spirv.AccessChain %arg0[%arg1, %arg2] : !spirv.ptr<!spirv.array<4 x !spirv.array<4 x f32>>, StorageBuffer>, i32, i32 -> !spirv.ptr<f32, StorageBuffer>
      %1 = spirv.Load "StorageBuffer" %0 : f32
      spirv.Store "StorageBuffer" %0, %1 : f32
      spirv.Return
    }
    spirv.func @loop(%arg0: i32) "None" {
      %cst0_i32 = spirv.Constant 0 : i32
      %cst1_i32 = spirv.Constant 1 : i32
      %0 = spirv.Variable init(%cst0_i32) : !spirv.ptr<i32, Function>
      %1 = spirv.Variable init(%cst0_i32) : !spirv.ptr<i32, Function>
      spirv.mlir.loop {
        spirv.Branch ^bb1
      ^bb1:  // 2 preds: ^bb0, ^bb3
        %2 = spirv.Load "Function" %0 : i32
        %3 = spirv.SLessThan %2, %arg0 : i32
        spirv.BranchConditional %3, ^bb2, ^bb4
      ^bb2:  // pred: ^bb1
        spirv.Store "Function" %1, %cst0_i32 : i32
        spirv.mlir.loop {
          spirv.Branch ^bb1
        ^bb1:  // 2 preds: ^bb0, ^bb3
          %6 = spirv.Load "Function" %1 : i32
          %7 = spirv.SLessThan %6, %arg0 : i32
          spirv.BranchConditional %7, ^bb2, ^bb4
        ^bb2:  // pred: ^bb1
          spirv.Branch ^bb3
        ^bb3:  // pred: ^bb2
          %8 = spirv.Load "Function" %1 : i32
          %9 = spirv.IAdd %8, %cst1_i32 : i32
          spirv.Store "Function" %1, %9 : i32
          spirv.Branch ^bb1
        ^bb4:  // pred: ^bb1
          spirv.mlir.merge
        }
        spirv.Branch ^bb3
      ^bb3:  // pred: ^bb2
        %4 = spirv.Load "Function" %0 : i32
        %5 = spirv.IAdd %4, %cst1_i32 : i32
        spirv.Store "Function" %0, %5 : i32
        spirv.Branch ^bb1
      ^bb4:  // pred: ^bb1
        spirv.mlir.merge
      }
      spirv.Return
    }
    spirv.func @selection(%arg0: i1) "None" {
      %cst0_i32 = spirv.Constant 0 : i32
      %cst1_i32 = spirv.Constant 1 : i32
      %cst2_i32 = spirv.Constant 2 : i32
      %0 = spirv.Variable init(%cst0_i32) : !spirv.ptr<i32, Function>
      spirv.mlir.selection {
        spirv.BranchConditional %arg0 [5, 10], ^bb1, ^bb2
      ^bb1:  // pred: ^bb0
        spirv.Store "Function" %0, %cst1_i32 : i32
        spirv.Branch ^bb3
      ^bb2:  // pred: ^bb0
        spirv.Store "Function" %0, %cst2_i32 : i32
        spirv.Branch ^bb3
      ^bb3:  // 2 preds: ^bb1, ^bb2
        spirv.mlir.merge
      }
      spirv.Return
    }
    spirv.EntryPoint "GLCompute" @local_var
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.3, [Shader, GroupNonUniformArithmetic], [SPV_KHR_non_semantic_info, SPV_KHR_storage_buffer_storage_class]>}> ({
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "var0", type = !spirv.ptr<f32, Input>}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>, vector<4xf32>) -> (), sym_name = "arithmetic"}> ({
    ^bb0(%arg18: vector<4xf32>, %arg19: vector<4xf32>):
      %27 = "spirv.FAdd"(%arg18, %arg19) : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
      %28 = "spirv.FNegate"(%arg18) : (vector<4xf32>) -> vector<4xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<i32, Workgroup>, i32, i32) -> (), sym_name = "atomic"}> ({
    ^bb0(%arg15: !spirv.ptr<i32, Workgroup>, %arg16: i32, %arg17: i32):
      %26 = "spirv.AtomicAnd"(%arg15, %arg16) <{memory_scope = #spirv.scope<Device>, semantics = #spirv.memory_semantics<None>}> : (!spirv.ptr<i32, Workgroup>, i32) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, i32) -> (), sym_name = "bitwiser"}> ({
    ^bb0(%arg13: i32, %arg14: i32):
      %25 = "spirv.BitwiseAnd"(%arg13, %arg14) : (i32, i32) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "convert"}> ({
    ^bb0(%arg12: f32):
      %24 = "spirv.ConvertFToU"(%arg12) : (f32) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>, !spirv.array<4 x f32>, f32, f32) -> (), sym_name = "composite"}> ({
    ^bb0(%arg8: !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>, %arg9: !spirv.array<4 x f32>, %arg10: f32, %arg11: f32):
      %22 = "spirv.CompositeInsert"(%arg9, %arg8) <{indices = [1 : i32, 0 : i32]}> : (!spirv.array<4 x f32>, !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>) -> !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>
      %23 = "spirv.CompositeConstruct"(%arg10, %arg11) : (f32, f32) -> vector<2xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "group_non_uniform"}> ({
    ^bb0(%arg7: f32):
      %21 = "spirv.GroupNonUniformFAdd"(%arg7) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (f32) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "local_var"}> ({
      %19 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      %20 = "spirv.Variable"(%19) <{storage_class = #spirv.storage_class<Function>}> : (i32) -> !spirv.ptr<i32, Function>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, i32) -> (), sym_name = "logical"}> ({
    ^bb0(%arg5: i32, %arg6: i32):
      %18 = "spirv.IEqual"(%arg5, %arg6) : (i32, i32) -> i1
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<!spirv.array<4 x !spirv.array<4 x f32>>, StorageBuffer>, i32, i32) -> (), sym_name = "memory_accesses"}> ({
    ^bb0(%arg2: !spirv.ptr<!spirv.array<4 x !spirv.array<4 x f32>>, StorageBuffer>, %arg3: i32, %arg4: i32):
      %16 = "spirv.AccessChain"(%arg2, %arg3, %arg4) : (!spirv.ptr<!spirv.array<4 x !spirv.array<4 x f32>>, StorageBuffer>, i32, i32) -> !spirv.ptr<f32, StorageBuffer>
      %17 = "spirv.Load"(%16) : (!spirv.ptr<f32, StorageBuffer>) -> f32
      "spirv.Store"(%16, %17) : (!spirv.ptr<f32, StorageBuffer>, f32) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "loop"}> ({
    ^bb0(%arg1: i32):
      %4 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      %5 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
      %6 = "spirv.Variable"(%4) <{storage_class = #spirv.storage_class<Function>}> : (i32) -> !spirv.ptr<i32, Function>
      %7 = "spirv.Variable"(%4) <{storage_class = #spirv.storage_class<Function>}> : (i32) -> !spirv.ptr<i32, Function>
      "spirv.mlir.loop"() <{loop_control = #spirv.loop_control<None>}> ({
        "spirv.Branch"()[^bb1] : () -> ()
      ^bb1:  // 2 preds: ^bb0, ^bb3
        %8 = "spirv.Load"(%6) : (!spirv.ptr<i32, Function>) -> i32
        %9 = "spirv.SLessThan"(%8, %arg1) : (i32, i32) -> i1
        "spirv.BranchConditional"(%9)[^bb2, ^bb4] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
      ^bb2:  // pred: ^bb1
        "spirv.Store"(%7, %4) : (!spirv.ptr<i32, Function>, i32) -> ()
        "spirv.mlir.loop"() <{loop_control = #spirv.loop_control<None>}> ({
          "spirv.Branch"()[^bb1] : () -> ()
        ^bb1:  // 2 preds: ^bb0, ^bb3
          %12 = "spirv.Load"(%7) : (!spirv.ptr<i32, Function>) -> i32
          %13 = "spirv.SLessThan"(%12, %arg1) : (i32, i32) -> i1
          "spirv.BranchConditional"(%13)[^bb2, ^bb4] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
        ^bb2:  // pred: ^bb1
          "spirv.Branch"()[^bb3] : () -> ()
        ^bb3:  // pred: ^bb2
          %14 = "spirv.Load"(%7) : (!spirv.ptr<i32, Function>) -> i32
          %15 = "spirv.IAdd"(%14, %5) : (i32, i32) -> i32
          "spirv.Store"(%7, %15) : (!spirv.ptr<i32, Function>, i32) -> ()
          "spirv.Branch"()[^bb1] : () -> ()
        ^bb4:  // pred: ^bb1
          "spirv.mlir.merge"() : () -> ()
        }) : () -> ()
        "spirv.Branch"()[^bb3] : () -> ()
      ^bb3:  // pred: ^bb2
        %10 = "spirv.Load"(%6) : (!spirv.ptr<i32, Function>) -> i32
        %11 = "spirv.IAdd"(%10, %5) : (i32, i32) -> i32
        "spirv.Store"(%6, %11) : (!spirv.ptr<i32, Function>, i32) -> ()
        "spirv.Branch"()[^bb1] : () -> ()
      ^bb4:  // pred: ^bb1
        "spirv.mlir.merge"() : () -> ()
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> (), sym_name = "selection"}> ({
    ^bb0(%arg0: i1):
      %0 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      %1 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
      %2 = "spirv.Constant"() <{value = 2 : i32}> : () -> i32
      %3 = "spirv.Variable"(%0) <{storage_class = #spirv.storage_class<Function>}> : (i32) -> !spirv.ptr<i32, Function>
      "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
        "spirv.BranchConditional"(%arg0)[^bb1, ^bb2] <{branch_weights = [5 : i32, 10 : i32], operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
      ^bb1:  // pred: ^bb0
        "spirv.Store"(%3, %1) : (!spirv.ptr<i32, Function>, i32) -> ()
        "spirv.Branch"()[^bb3] : () -> ()
      ^bb2:  // pred: ^bb0
        "spirv.Store"(%3, %2) : (!spirv.ptr<i32, Function>, i32) -> ()
        "spirv.Branch"()[^bb3] : () -> ()
      ^bb3:  // 2 preds: ^bb1, ^bb2
        "spirv.mlir.merge"() : () -> ()
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @local_var, interface = []}> : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformArithmetic], [SPV_KHR_non_semantic_info, SPV_KHR_storage_buffer_storage_class]>, #spirv.resource_limits<>>} : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_7 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, BFloat16TypeKHR, BFloat16DotProductKHR], [SPV_KHR_bfloat16]> {
  spirv.func @fmul(%arg0 : f32, %arg1 : f32) "None" {
    %0 = spirv.FMul %arg0, %arg1 : f32
    spirv.Return
  }
  spirv.func @fadd(%arg0 : vector<4xf32>, %arg1 : vector<4xf32>) "None" {
    %0 = spirv.FAdd %arg0, %arg1 : vector<4xf32>
    spirv.Return
  }
  spirv.func @fdiv(%arg0 : vector<4xf32>, %arg1 : vector<4xf32>) "None" {
    %0 = spirv.FDiv %arg0, %arg1 : vector<4xf32>
    spirv.Return
  }
  spirv.func @fmod(%arg0 : vector<4xf32>, %arg1 : vector<4xf32>) "None" {
    %0 = spirv.FMod %arg0, %arg1 : vector<4xf32>
    spirv.Return
  }
  spirv.func @fnegate(%arg0 : vector<4xf32>) "None" {
    %0 = spirv.FNegate %arg0 : vector<4xf32>
    spirv.Return
  }
  spirv.func @fsub(%arg0 : vector<4xf32>, %arg1 : vector<4xf32>) "None" {
    %0 = spirv.FSub %arg0, %arg1 : vector<4xf32>
    spirv.Return
  }
  spirv.func @frem(%arg0 : vector<4xf32>, %arg1 : vector<4xf32>) "None" {
    %0 = spirv.FRem %arg0, %arg1 : vector<4xf32>
    spirv.Return
  }
  spirv.func @iadd(%arg0 : vector<4xi32>, %arg1 : vector<4xi32>) "None" {
    %0 = spirv.IAdd %arg0, %arg1 : vector<4xi32>
    spirv.Return
  }
  spirv.func @isub(%arg0 : vector<4xi32>, %arg1 : vector<4xi32>) "None" {
    %0 = spirv.ISub %arg0, %arg1 : vector<4xi32>
    spirv.Return
  }
  spirv.func @imul(%arg0 : vector<4xi32>, %arg1 : vector<4xi32>) "None" {
    %0 = spirv.IMul %arg0, %arg1 : vector<4xi32>
    spirv.Return
  }
  spirv.func @isub_borrow(%arg0 : i32, %arg1 : i32) "None" {
    %0 = spirv.ISubBorrow %arg0, %arg1 : !spirv.struct<(i32, i32)>
    spirv.Return
  }
  spirv.func @isub_borrow_vector(%arg0 : vector<4xi32>, %arg1 : vector<4xi32>) "None" {
    %0 = spirv.ISubBorrow %arg0, %arg1 : !spirv.struct<(vector<4xi32>, vector<4xi32>)>
    spirv.Return
  }
  spirv.func @udiv(%arg0 : vector<4xi32>, %arg1 : vector<4xi32>) "None" {
    %0 = spirv.UDiv %arg0, %arg1 : vector<4xi32>
    spirv.Return
  }
  spirv.func @umod(%arg0 : vector<4xi32>, %arg1 : vector<4xi32>) "None" {
    %0 = spirv.UMod %arg0, %arg1 : vector<4xi32>
    spirv.Return
  }
  spirv.func @sdiv(%arg0 : vector<4xi32>, %arg1 : vector<4xi32>) "None" {
    %0 = spirv.SDiv %arg0, %arg1 : vector<4xi32>
    spirv.Return
  }
  spirv.func @smod(%arg0 : vector<4xi32>, %arg1 : vector<4xi32>) "None" {
    %0 = spirv.SMod %arg0, %arg1 : vector<4xi32>
    spirv.Return
  }
  spirv.func @snegate(%arg0 : vector<4xi32>) "None" {
    %0 = spirv.SNegate %arg0 : vector<4xi32>
    spirv.Return
  }
  spirv.func @srem(%arg0 : vector<4xi32>, %arg1 : vector<4xi32>) "None" {
    %0 = spirv.SRem %arg0, %arg1 : vector<4xi32>
    spirv.Return
  }
  spirv.func @vector_times_scalar(%arg0 : vector<4xf32>, %arg1 : f32) "None" {
    %0 = spirv.VectorTimesScalar %arg0, %arg1 : (vector<4xf32>, f32) -> vector<4xf32>
    spirv.Return
  }
  spirv.func @dot_bf16(%arg0: vector<4xbf16>, %arg1: vector<4xbf16>) "None" {
    %0 = spirv.Dot %arg0, %arg1 : vector<4xbf16> -> bf16
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, BFloat16TypeKHR, BFloat16DotProductKHR], [SPV_KHR_bfloat16]> {
    spirv.func @fmul(%arg0: f32, %arg1: f32) "None" {
      %0 = spirv.FMul %arg0, %arg1 : f32
      spirv.Return
    }
    spirv.func @fadd(%arg0: vector<4xf32>, %arg1: vector<4xf32>) "None" {
      %0 = spirv.FAdd %arg0, %arg1 : vector<4xf32>
      spirv.Return
    }
    spirv.func @fdiv(%arg0: vector<4xf32>, %arg1: vector<4xf32>) "None" {
      %0 = spirv.FDiv %arg0, %arg1 : vector<4xf32>
      spirv.Return
    }
    spirv.func @fmod(%arg0: vector<4xf32>, %arg1: vector<4xf32>) "None" {
      %0 = spirv.FMod %arg0, %arg1 : vector<4xf32>
      spirv.Return
    }
    spirv.func @fnegate(%arg0: vector<4xf32>) "None" {
      %0 = spirv.FNegate %arg0 : vector<4xf32>
      spirv.Return
    }
    spirv.func @fsub(%arg0: vector<4xf32>, %arg1: vector<4xf32>) "None" {
      %0 = spirv.FSub %arg0, %arg1 : vector<4xf32>
      spirv.Return
    }
    spirv.func @frem(%arg0: vector<4xf32>, %arg1: vector<4xf32>) "None" {
      %0 = spirv.FRem %arg0, %arg1 : vector<4xf32>
      spirv.Return
    }
    spirv.func @iadd(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.IAdd %arg0, %arg1 : vector<4xi32>
      spirv.Return
    }
    spirv.func @isub(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.ISub %arg0, %arg1 : vector<4xi32>
      spirv.Return
    }
    spirv.func @imul(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.IMul %arg0, %arg1 : vector<4xi32>
      spirv.Return
    }
    spirv.func @isub_borrow(%arg0: i32, %arg1: i32) "None" {
      %0 = spirv.ISubBorrow %arg0, %arg1 : !spirv.struct<(i32, i32)>
      spirv.Return
    }
    spirv.func @isub_borrow_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.ISubBorrow %arg0, %arg1 : !spirv.struct<(vector<4xi32>, vector<4xi32>)>
      spirv.Return
    }
    spirv.func @udiv(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.UDiv %arg0, %arg1 : vector<4xi32>
      spirv.Return
    }
    spirv.func @umod(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.UMod %arg0, %arg1 : vector<4xi32>
      spirv.Return
    }
    spirv.func @sdiv(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.SDiv %arg0, %arg1 : vector<4xi32>
      spirv.Return
    }
    spirv.func @smod(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.SMod %arg0, %arg1 : vector<4xi32>
      spirv.Return
    }
    spirv.func @snegate(%arg0: vector<4xi32>) "None" {
      %0 = spirv.SNegate %arg0 : vector<4xi32>
      spirv.Return
    }
    spirv.func @srem(%arg0: vector<4xi32>, %arg1: vector<4xi32>) "None" {
      %0 = spirv.SRem %arg0, %arg1 : vector<4xi32>
      spirv.Return
    }
    spirv.func @vector_times_scalar(%arg0: vector<4xf32>, %arg1: f32) "None" {
      %0 = spirv.VectorTimesScalar %arg0, %arg1 : (vector<4xf32>, f32) -> vector<4xf32>
      spirv.Return
    }
    spirv.func @dot_bf16(%arg0: vector<4xbf16>, %arg1: vector<4xbf16>) "None" {
      %0 = spirv.Dot %arg0, %arg1 : vector<4xbf16> -> bf16
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage, BFloat16TypeKHR, BFloat16DotProductKHR], [SPV_KHR_bfloat16]>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32) -> (), sym_name = "fmul"}> ({
    ^bb0(%arg36: f32, %arg37: f32):
      %19 = "spirv.FMul"(%arg36, %arg37) : (f32, f32) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>, vector<4xf32>) -> (), sym_name = "fadd"}> ({
    ^bb0(%arg34: vector<4xf32>, %arg35: vector<4xf32>):
      %18 = "spirv.FAdd"(%arg34, %arg35) : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>, vector<4xf32>) -> (), sym_name = "fdiv"}> ({
    ^bb0(%arg32: vector<4xf32>, %arg33: vector<4xf32>):
      %17 = "spirv.FDiv"(%arg32, %arg33) : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>, vector<4xf32>) -> (), sym_name = "fmod"}> ({
    ^bb0(%arg30: vector<4xf32>, %arg31: vector<4xf32>):
      %16 = "spirv.FMod"(%arg30, %arg31) : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>) -> (), sym_name = "fnegate"}> ({
    ^bb0(%arg29: vector<4xf32>):
      %15 = "spirv.FNegate"(%arg29) : (vector<4xf32>) -> vector<4xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>, vector<4xf32>) -> (), sym_name = "fsub"}> ({
    ^bb0(%arg27: vector<4xf32>, %arg28: vector<4xf32>):
      %14 = "spirv.FSub"(%arg27, %arg28) : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>, vector<4xf32>) -> (), sym_name = "frem"}> ({
    ^bb0(%arg25: vector<4xf32>, %arg26: vector<4xf32>):
      %13 = "spirv.FRem"(%arg25, %arg26) : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "iadd"}> ({
    ^bb0(%arg23: vector<4xi32>, %arg24: vector<4xi32>):
      %12 = "spirv.IAdd"(%arg23, %arg24) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "isub"}> ({
    ^bb0(%arg21: vector<4xi32>, %arg22: vector<4xi32>):
      %11 = "spirv.ISub"(%arg21, %arg22) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "imul"}> ({
    ^bb0(%arg19: vector<4xi32>, %arg20: vector<4xi32>):
      %10 = "spirv.IMul"(%arg19, %arg20) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, i32) -> (), sym_name = "isub_borrow"}> ({
    ^bb0(%arg17: i32, %arg18: i32):
      %9 = "spirv.ISubBorrow"(%arg17, %arg18) : (i32, i32) -> !spirv.struct<(i32, i32)>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "isub_borrow_vector"}> ({
    ^bb0(%arg15: vector<4xi32>, %arg16: vector<4xi32>):
      %8 = "spirv.ISubBorrow"(%arg15, %arg16) : (vector<4xi32>, vector<4xi32>) -> !spirv.struct<(vector<4xi32>, vector<4xi32>)>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "udiv"}> ({
    ^bb0(%arg13: vector<4xi32>, %arg14: vector<4xi32>):
      %7 = "spirv.UDiv"(%arg13, %arg14) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "umod"}> ({
    ^bb0(%arg11: vector<4xi32>, %arg12: vector<4xi32>):
      %6 = "spirv.UMod"(%arg11, %arg12) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "sdiv"}> ({
    ^bb0(%arg9: vector<4xi32>, %arg10: vector<4xi32>):
      %5 = "spirv.SDiv"(%arg9, %arg10) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "smod"}> ({
    ^bb0(%arg7: vector<4xi32>, %arg8: vector<4xi32>):
      %4 = "spirv.SMod"(%arg7, %arg8) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>) -> (), sym_name = "snegate"}> ({
    ^bb0(%arg6: vector<4xi32>):
      %3 = "spirv.SNegate"(%arg6) : (vector<4xi32>) -> vector<4xi32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> (), sym_name = "srem"}> ({
    ^bb0(%arg4: vector<4xi32>, %arg5: vector<4xi32>):
      %2 = "spirv.SRem"(%arg4, %arg5) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>, f32) -> (), sym_name = "vector_times_scalar"}> ({
    ^bb0(%arg2: vector<4xf32>, %arg3: f32):
      %1 = "spirv.VectorTimesScalar"(%arg2, %arg3) : (vector<4xf32>, f32) -> vector<4xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xbf16>, vector<4xbf16>) -> (), sym_name = "dot_bf16"}> ({
    ^bb0(%arg0: vector<4xbf16>, %arg1: vector<4xbf16>):
      %0 = "spirv.Dot"(%arg0, %arg1) : (vector<4xbf16>, vector<4xbf16>) -> bf16
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_8 {
            input: r#"spirv.module Physical64 OpenCL requires #spirv.vce<v1.0, [Kernel, Linkage, Addresses, AtomicFloat32AddEXT], [SPV_EXT_shader_atomic_float_add]> {
  spirv.func @test_int_atomics(%ptr: !spirv.ptr<i32, Workgroup>, %value: i32, %comparator: i32) -> i32 "None" {
    %0 = spirv.AtomicCompareExchangeWeak <Workgroup> <Release> <Acquire> %ptr, %value, %comparator: !spirv.ptr<i32, Workgroup>
    %1 = spirv.AtomicAnd <Device> <None> %ptr, %value : !spirv.ptr<i32, Workgroup>
    %2 = spirv.AtomicIAdd <Workgroup> <Acquire> %ptr, %value : !spirv.ptr<i32, Workgroup>
    %3 = spirv.AtomicIDecrement <Workgroup> <Acquire> %ptr : !spirv.ptr<i32, Workgroup>
    %4 = spirv.AtomicIIncrement <Device> <Release> %ptr : !spirv.ptr<i32, Workgroup>
    %5 = spirv.AtomicISub <Workgroup> <Acquire> %ptr, %value : !spirv.ptr<i32, Workgroup>
    %6 = spirv.AtomicOr <Workgroup> <AcquireRelease> %ptr, %value : !spirv.ptr<i32, Workgroup>
    %7 = spirv.AtomicSMax <Subgroup> <None> %ptr, %value : !spirv.ptr<i32, Workgroup>
    %8 = spirv.AtomicSMin <Device> <Release> %ptr, %value : !spirv.ptr<i32, Workgroup>
    %9 = spirv.AtomicUMax <Subgroup> <None> %ptr, %value : !spirv.ptr<i32, Workgroup>
    %10 = spirv.AtomicUMin <Device> <Release> %ptr, %value : !spirv.ptr<i32, Workgroup>
    %11 = spirv.AtomicXor <Workgroup> <AcquireRelease> %ptr, %value : !spirv.ptr<i32, Workgroup>
    %12 = spirv.AtomicCompareExchange <Workgroup> <Release> <Acquire> %ptr, %value, %comparator: !spirv.ptr<i32, Workgroup>
    %13 = spirv.AtomicExchange <Workgroup> <Release> %ptr, %value: !spirv.ptr<i32, Workgroup>
    %14 = spirv.AtomicLoad <Workgroup> <Acquire> %ptr : !spirv.ptr<i32, Workgroup>
    spirv.AtomicStore <Workgroup> <Release> %ptr, %value : !spirv.ptr<i32, Workgroup>
    spirv.ReturnValue %0: i32
  }

  spirv.func @test_float_atomics(%ptr: !spirv.ptr<f32, Workgroup>, %value: f32) -> f32 "None" {
    %0 = spirv.EXT.AtomicFAdd <Workgroup> <Acquire> %ptr, %value : !spirv.ptr<f32, Workgroup>
    %1 = spirv.AtomicLoad <Workgroup> <Acquire> %ptr : !spirv.ptr<f32, Workgroup>
    spirv.AtomicStore <Workgroup> <Release> %ptr, %value : !spirv.ptr<f32, Workgroup>
    spirv.ReturnValue %0: f32
  }
}
"#,
            custom: r#"module {
  spirv.module Physical64 OpenCL requires #spirv.vce<v1.0, [Kernel, Linkage, Addresses, AtomicFloat32AddEXT], [SPV_EXT_shader_atomic_float_add]> {
    spirv.func @test_int_atomics(%arg0: !spirv.ptr<i32, Workgroup>, %arg1: i32, %arg2: i32) -> i32 "None" {
      %0 = spirv.AtomicCompareExchangeWeak <Workgroup> <Release> <Acquire> %arg0, %arg1, %arg2 : !spirv.ptr<i32, Workgroup>
      %1 = spirv.AtomicAnd <Device> <None> %arg0, %arg1 : !spirv.ptr<i32, Workgroup>
      %2 = spirv.AtomicIAdd <Workgroup> <Acquire> %arg0, %arg1 : !spirv.ptr<i32, Workgroup>
      %3 = spirv.AtomicIDecrement <Workgroup> <Acquire> %arg0 : !spirv.ptr<i32, Workgroup>
      %4 = spirv.AtomicIIncrement <Device> <Release> %arg0 : !spirv.ptr<i32, Workgroup>
      %5 = spirv.AtomicISub <Workgroup> <Acquire> %arg0, %arg1 : !spirv.ptr<i32, Workgroup>
      %6 = spirv.AtomicOr <Workgroup> <AcquireRelease> %arg0, %arg1 : !spirv.ptr<i32, Workgroup>
      %7 = spirv.AtomicSMax <Subgroup> <None> %arg0, %arg1 : !spirv.ptr<i32, Workgroup>
      %8 = spirv.AtomicSMin <Device> <Release> %arg0, %arg1 : !spirv.ptr<i32, Workgroup>
      %9 = spirv.AtomicUMax <Subgroup> <None> %arg0, %arg1 : !spirv.ptr<i32, Workgroup>
      %10 = spirv.AtomicUMin <Device> <Release> %arg0, %arg1 : !spirv.ptr<i32, Workgroup>
      %11 = spirv.AtomicXor <Workgroup> <AcquireRelease> %arg0, %arg1 : !spirv.ptr<i32, Workgroup>
      %12 = spirv.AtomicCompareExchange <Workgroup> <Release> <Acquire> %arg0, %arg1, %arg2 : !spirv.ptr<i32, Workgroup>
      %13 = spirv.AtomicExchange <Workgroup> <Release> %arg0, %arg1 : !spirv.ptr<i32, Workgroup>
      %14 = spirv.AtomicLoad <Workgroup> <Acquire> %arg0 : !spirv.ptr<i32, Workgroup>
      spirv.AtomicStore <Workgroup> <Release> %arg0, %arg1 : !spirv.ptr<i32, Workgroup>
      spirv.ReturnValue %0 : i32
    }
    spirv.func @test_float_atomics(%arg0: !spirv.ptr<f32, Workgroup>, %arg1: f32) -> f32 "None" {
      %0 = spirv.EXT.AtomicFAdd <Workgroup> <Acquire> %arg0, %arg1 : !spirv.ptr<f32, Workgroup>
      %1 = spirv.AtomicLoad <Workgroup> <Acquire> %arg0 : !spirv.ptr<f32, Workgroup>
      spirv.AtomicStore <Workgroup> <Release> %arg0, %arg1 : !spirv.ptr<f32, Workgroup>
      spirv.ReturnValue %0 : f32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Physical64>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.0, [Kernel, Linkage, Addresses, AtomicFloat32AddEXT], [SPV_EXT_shader_atomic_float_add]>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<i32, Workgroup>, i32, i32) -> i32, sym_name = "test_int_atomics"}> ({
    ^bb0(%arg2: !spirv.ptr<i32, Workgroup>, %arg3: i32, %arg4: i32):
      %2 = "spirv.AtomicCompareExchangeWeak"(%arg2, %arg3, %arg4) <{equal_semantics = #spirv.memory_semantics<Release>, memory_scope = #spirv.scope<Workgroup>, unequal_semantics = #spirv.memory_semantics<Acquire>}> : (!spirv.ptr<i32, Workgroup>, i32, i32) -> i32
      %3 = "spirv.AtomicAnd"(%arg2, %arg3) <{memory_scope = #spirv.scope<Device>, semantics = #spirv.memory_semantics<None>}> : (!spirv.ptr<i32, Workgroup>, i32) -> i32
      %4 = "spirv.AtomicIAdd"(%arg2, %arg3) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<Acquire>}> : (!spirv.ptr<i32, Workgroup>, i32) -> i32
      %5 = "spirv.AtomicIDecrement"(%arg2) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<Acquire>}> : (!spirv.ptr<i32, Workgroup>) -> i32
      %6 = "spirv.AtomicIIncrement"(%arg2) <{memory_scope = #spirv.scope<Device>, semantics = #spirv.memory_semantics<Release>}> : (!spirv.ptr<i32, Workgroup>) -> i32
      %7 = "spirv.AtomicISub"(%arg2, %arg3) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<Acquire>}> : (!spirv.ptr<i32, Workgroup>, i32) -> i32
      %8 = "spirv.AtomicOr"(%arg2, %arg3) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<AcquireRelease>}> : (!spirv.ptr<i32, Workgroup>, i32) -> i32
      %9 = "spirv.AtomicSMax"(%arg2, %arg3) <{memory_scope = #spirv.scope<Subgroup>, semantics = #spirv.memory_semantics<None>}> : (!spirv.ptr<i32, Workgroup>, i32) -> i32
      %10 = "spirv.AtomicSMin"(%arg2, %arg3) <{memory_scope = #spirv.scope<Device>, semantics = #spirv.memory_semantics<Release>}> : (!spirv.ptr<i32, Workgroup>, i32) -> i32
      %11 = "spirv.AtomicUMax"(%arg2, %arg3) <{memory_scope = #spirv.scope<Subgroup>, semantics = #spirv.memory_semantics<None>}> : (!spirv.ptr<i32, Workgroup>, i32) -> i32
      %12 = "spirv.AtomicUMin"(%arg2, %arg3) <{memory_scope = #spirv.scope<Device>, semantics = #spirv.memory_semantics<Release>}> : (!spirv.ptr<i32, Workgroup>, i32) -> i32
      %13 = "spirv.AtomicXor"(%arg2, %arg3) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<AcquireRelease>}> : (!spirv.ptr<i32, Workgroup>, i32) -> i32
      %14 = "spirv.AtomicCompareExchange"(%arg2, %arg3, %arg4) <{equal_semantics = #spirv.memory_semantics<Release>, memory_scope = #spirv.scope<Workgroup>, unequal_semantics = #spirv.memory_semantics<Acquire>}> : (!spirv.ptr<i32, Workgroup>, i32, i32) -> i32
      %15 = "spirv.AtomicExchange"(%arg2, %arg3) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<Release>}> : (!spirv.ptr<i32, Workgroup>, i32) -> i32
      %16 = "spirv.AtomicLoad"(%arg2) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<Acquire>}> : (!spirv.ptr<i32, Workgroup>) -> i32
      "spirv.AtomicStore"(%arg2, %arg3) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<Release>}> : (!spirv.ptr<i32, Workgroup>, i32) -> ()
      "spirv.ReturnValue"(%2) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<f32, Workgroup>, f32) -> f32, sym_name = "test_float_atomics"}> ({
    ^bb0(%arg0: !spirv.ptr<f32, Workgroup>, %arg1: f32):
      %0 = "spirv.EXT.AtomicFAdd"(%arg0, %arg1) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<Acquire>}> : (!spirv.ptr<f32, Workgroup>, f32) -> f32
      %1 = "spirv.AtomicLoad"(%arg0) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<Acquire>}> : (!spirv.ptr<f32, Workgroup>) -> f32
      "spirv.AtomicStore"(%arg0, %arg1) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<Release>}> : (!spirv.ptr<f32, Workgroup>, f32) -> ()
      "spirv.ReturnValue"(%0) : (f32) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_9 {
            input: r#"// NOTE: Assertions have been autogenerated by utils/generate-test-checks.py


spirv.func @non_uniform_iadd(%arg0: i32) -> i32 "None" {
  %0 = spirv.GroupNonUniformIAdd <Subgroup> <Reduce> %arg0 : i32 -> i32
  spirv.ReturnValue %0 : i32
}

spirv.func @non_uniform_fadd(%arg0: f32) -> f32 "None" {
  %0 = spirv.Constant 16 : i32
  %1 = spirv.GroupNonUniformFAdd <Subgroup> <ClusteredReduce> %arg0 cluster_size(%0) : f32, i32 -> f32
  spirv.ReturnValue %1 : f32
}

spirv.func @non_uniform_imul(%arg0: i32) -> i32 "None" {
  %0 = spirv.Constant 16 : i32
  %1 = spirv.GroupNonUniformIMul <Subgroup> <ClusteredReduce> %arg0 cluster_size(%0) : i32, i32 -> i32
  spirv.ReturnValue %1 : i32
}

spirv.func @non_uniform_fmul(%arg0: f32) -> f32 "None" {
  %0 = spirv.GroupNonUniformFMul <Subgroup> <Reduce> %arg0 : f32 -> f32
  spirv.ReturnValue %0 : f32
}

spirv.func @non_uniform_smin(%arg0: i32) -> i32 "None" {
  %0 = spirv.GroupNonUniformSMin <Subgroup> <Reduce> %arg0 : i32 -> i32
  spirv.ReturnValue %0 : i32
}

spirv.func @non_uniform_umin(%arg0: i32) -> i32 "None" {
  %0 = spirv.GroupNonUniformUMin <Subgroup> <Reduce> %arg0 : i32 -> i32
  spirv.ReturnValue %0 : i32
}

spirv.func @non_uniform_fmin(%arg0: f32) -> f32 "None" {
  %0 = spirv.GroupNonUniformFMin <Subgroup> <Reduce> %arg0 : f32 -> f32
  spirv.ReturnValue %0 : f32
}

spirv.func @non_uniform_fmin_cluster(%arg0: f32) -> f32 "None" {
  %0 = spirv.Constant 16 : i32
  %1 = spirv.GroupNonUniformFMin <Subgroup> <ClusteredReduce> %arg0 cluster_size(%0) : f32, i32 -> f32
  spirv.ReturnValue %1 : f32
}

spirv.func @non_uniform_smax(%arg0: i32) -> i32 "None" {
  %0 = spirv.GroupNonUniformSMax <Subgroup> <Reduce> %arg0 : i32 -> i32
  spirv.ReturnValue %0 : i32
}

spirv.func @non_uniform_umax(%arg0: i32) -> i32 "None" {
  %0 = spirv.GroupNonUniformUMax <Subgroup> <Reduce> %arg0 : i32 -> i32
  spirv.ReturnValue %0 : i32
}

spirv.func @non_uniform_fmax(%arg0: f32) -> f32 "None" {
  %0 = spirv.GroupNonUniformFMax <Subgroup> <Reduce> %arg0 : f32 -> f32
  spirv.ReturnValue %0 : f32
}

spirv.func @non_uniform_smax_cluster(%arg0: i32) -> i32 "None" {
  %0 = spirv.Constant 16 : i32
  %1 = spirv.GroupNonUniformSMax <Subgroup> <ClusteredReduce> %arg0 cluster_size(%0) : i32, i32 -> i32
  spirv.ReturnValue %1 : i32
}

spirv.func @non_uniform_bitwise_and(%arg0: i32) -> i32 "None" {
  %0 = spirv.GroupNonUniformBitwiseAnd <Subgroup> <Reduce> %arg0 : i32 -> i32
  spirv.ReturnValue %0 : i32
}

spirv.func @non_uniform_bitwise_or(%arg0: i32) -> i32 "None" {
  %0 = spirv.GroupNonUniformBitwiseOr <Subgroup> <Reduce> %arg0 : i32 -> i32
  spirv.ReturnValue %0 : i32
}

spirv.func @non_uniform_bitwise_xor(%arg0: i32) -> i32 "None" {
  %0 = spirv.GroupNonUniformBitwiseXor <Subgroup> <Reduce> %arg0 : i32 -> i32
  spirv.ReturnValue %0 : i32
}

spirv.func @non_uniform_logical_and(%arg0: i1) -> i1 "None" {
  %0 = spirv.GroupNonUniformLogicalAnd <Subgroup> <Reduce> %arg0 : i1 -> i1
  spirv.ReturnValue %0 : i1
}

spirv.func @non_uniform_logical_or(%arg0: i1) -> i1 "None" {
  %0 = spirv.GroupNonUniformLogicalOr <Subgroup> <Reduce> %arg0 : i1 -> i1
  spirv.ReturnValue %0 : i1
}

spirv.func @non_uniform_logical_xor(%arg0: i1) -> i1 "None" {
  %0 = spirv.GroupNonUniformLogicalXor <Subgroup> <Reduce> %arg0 : i1 -> i1
  spirv.ReturnValue %0 : i1
}
"#,
            custom: r#"module {
  spirv.func @non_uniform_iadd(%arg0: i32) -> i32 "None" {
    %0 = spirv.GroupNonUniformIAdd <Subgroup> <Reduce> %arg0 : i32 -> i32
    spirv.ReturnValue %0 : i32
  }
  spirv.func @non_uniform_fadd(%arg0: f32) -> f32 "None" {
    %cst16_i32 = spirv.Constant 16 : i32
    %0 = spirv.GroupNonUniformFAdd <Subgroup> <ClusteredReduce> %arg0 cluster_size(%cst16_i32) : f32, i32 -> f32
    spirv.ReturnValue %0 : f32
  }
  spirv.func @non_uniform_imul(%arg0: i32) -> i32 "None" {
    %cst16_i32 = spirv.Constant 16 : i32
    %0 = spirv.GroupNonUniformIMul <Subgroup> <ClusteredReduce> %arg0 cluster_size(%cst16_i32) : i32, i32 -> i32
    spirv.ReturnValue %0 : i32
  }
  spirv.func @non_uniform_fmul(%arg0: f32) -> f32 "None" {
    %0 = spirv.GroupNonUniformFMul <Subgroup> <Reduce> %arg0 : f32 -> f32
    spirv.ReturnValue %0 : f32
  }
  spirv.func @non_uniform_smin(%arg0: i32) -> i32 "None" {
    %0 = spirv.GroupNonUniformSMin <Subgroup> <Reduce> %arg0 : i32 -> i32
    spirv.ReturnValue %0 : i32
  }
  spirv.func @non_uniform_umin(%arg0: i32) -> i32 "None" {
    %0 = spirv.GroupNonUniformUMin <Subgroup> <Reduce> %arg0 : i32 -> i32
    spirv.ReturnValue %0 : i32
  }
  spirv.func @non_uniform_fmin(%arg0: f32) -> f32 "None" {
    %0 = spirv.GroupNonUniformFMin <Subgroup> <Reduce> %arg0 : f32 -> f32
    spirv.ReturnValue %0 : f32
  }
  spirv.func @non_uniform_fmin_cluster(%arg0: f32) -> f32 "None" {
    %cst16_i32 = spirv.Constant 16 : i32
    %0 = spirv.GroupNonUniformFMin <Subgroup> <ClusteredReduce> %arg0 cluster_size(%cst16_i32) : f32, i32 -> f32
    spirv.ReturnValue %0 : f32
  }
  spirv.func @non_uniform_smax(%arg0: i32) -> i32 "None" {
    %0 = spirv.GroupNonUniformSMax <Subgroup> <Reduce> %arg0 : i32 -> i32
    spirv.ReturnValue %0 : i32
  }
  spirv.func @non_uniform_umax(%arg0: i32) -> i32 "None" {
    %0 = spirv.GroupNonUniformUMax <Subgroup> <Reduce> %arg0 : i32 -> i32
    spirv.ReturnValue %0 : i32
  }
  spirv.func @non_uniform_fmax(%arg0: f32) -> f32 "None" {
    %0 = spirv.GroupNonUniformFMax <Subgroup> <Reduce> %arg0 : f32 -> f32
    spirv.ReturnValue %0 : f32
  }
  spirv.func @non_uniform_smax_cluster(%arg0: i32) -> i32 "None" {
    %cst16_i32 = spirv.Constant 16 : i32
    %0 = spirv.GroupNonUniformSMax <Subgroup> <ClusteredReduce> %arg0 cluster_size(%cst16_i32) : i32, i32 -> i32
    spirv.ReturnValue %0 : i32
  }
  spirv.func @non_uniform_bitwise_and(%arg0: i32) -> i32 "None" {
    %0 = spirv.GroupNonUniformBitwiseAnd <Subgroup> <Reduce> %arg0 : i32 -> i32
    spirv.ReturnValue %0 : i32
  }
  spirv.func @non_uniform_bitwise_or(%arg0: i32) -> i32 "None" {
    %0 = spirv.GroupNonUniformBitwiseOr <Subgroup> <Reduce> %arg0 : i32 -> i32
    spirv.ReturnValue %0 : i32
  }
  spirv.func @non_uniform_bitwise_xor(%arg0: i32) -> i32 "None" {
    %0 = spirv.GroupNonUniformBitwiseXor <Subgroup> <Reduce> %arg0 : i32 -> i32
    spirv.ReturnValue %0 : i32
  }
  spirv.func @non_uniform_logical_and(%arg0: i1) -> i1 "None" {
    %0 = spirv.GroupNonUniformLogicalAnd <Subgroup> <Reduce> %arg0 : i1 -> i1
    spirv.ReturnValue %0 : i1
  }
  spirv.func @non_uniform_logical_or(%arg0: i1) -> i1 "None" {
    %0 = spirv.GroupNonUniformLogicalOr <Subgroup> <Reduce> %arg0 : i1 -> i1
    spirv.ReturnValue %0 : i1
  }
  spirv.func @non_uniform_logical_xor(%arg0: i1) -> i1 "None" {
    %0 = spirv.GroupNonUniformLogicalXor <Subgroup> <Reduce> %arg0 : i1 -> i1
    spirv.ReturnValue %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "non_uniform_iadd"}> ({
  ^bb0(%arg17: i32):
    %21 = "spirv.GroupNonUniformIAdd"(%arg17) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
    "spirv.ReturnValue"(%21) : (i32) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "non_uniform_fadd"}> ({
  ^bb0(%arg16: f32):
    %19 = "spirv.Constant"() <{value = 16 : i32}> : () -> i32
    %20 = "spirv.GroupNonUniformFAdd"(%arg16, %19) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<ClusteredReduce>}> : (f32, i32) -> f32
    "spirv.ReturnValue"(%20) : (f32) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "non_uniform_imul"}> ({
  ^bb0(%arg15: i32):
    %17 = "spirv.Constant"() <{value = 16 : i32}> : () -> i32
    %18 = "spirv.GroupNonUniformIMul"(%arg15, %17) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<ClusteredReduce>}> : (i32, i32) -> i32
    "spirv.ReturnValue"(%18) : (i32) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "non_uniform_fmul"}> ({
  ^bb0(%arg14: f32):
    %16 = "spirv.GroupNonUniformFMul"(%arg14) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (f32) -> f32
    "spirv.ReturnValue"(%16) : (f32) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "non_uniform_smin"}> ({
  ^bb0(%arg13: i32):
    %15 = "spirv.GroupNonUniformSMin"(%arg13) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
    "spirv.ReturnValue"(%15) : (i32) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "non_uniform_umin"}> ({
  ^bb0(%arg12: i32):
    %14 = "spirv.GroupNonUniformUMin"(%arg12) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
    "spirv.ReturnValue"(%14) : (i32) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "non_uniform_fmin"}> ({
  ^bb0(%arg11: f32):
    %13 = "spirv.GroupNonUniformFMin"(%arg11) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (f32) -> f32
    "spirv.ReturnValue"(%13) : (f32) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "non_uniform_fmin_cluster"}> ({
  ^bb0(%arg10: f32):
    %11 = "spirv.Constant"() <{value = 16 : i32}> : () -> i32
    %12 = "spirv.GroupNonUniformFMin"(%arg10, %11) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<ClusteredReduce>}> : (f32, i32) -> f32
    "spirv.ReturnValue"(%12) : (f32) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "non_uniform_smax"}> ({
  ^bb0(%arg9: i32):
    %10 = "spirv.GroupNonUniformSMax"(%arg9) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
    "spirv.ReturnValue"(%10) : (i32) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "non_uniform_umax"}> ({
  ^bb0(%arg8: i32):
    %9 = "spirv.GroupNonUniformUMax"(%arg8) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
    "spirv.ReturnValue"(%9) : (i32) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "non_uniform_fmax"}> ({
  ^bb0(%arg7: f32):
    %8 = "spirv.GroupNonUniformFMax"(%arg7) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (f32) -> f32
    "spirv.ReturnValue"(%8) : (f32) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "non_uniform_smax_cluster"}> ({
  ^bb0(%arg6: i32):
    %6 = "spirv.Constant"() <{value = 16 : i32}> : () -> i32
    %7 = "spirv.GroupNonUniformSMax"(%arg6, %6) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<ClusteredReduce>}> : (i32, i32) -> i32
    "spirv.ReturnValue"(%7) : (i32) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "non_uniform_bitwise_and"}> ({
  ^bb0(%arg5: i32):
    %5 = "spirv.GroupNonUniformBitwiseAnd"(%arg5) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
    "spirv.ReturnValue"(%5) : (i32) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "non_uniform_bitwise_or"}> ({
  ^bb0(%arg4: i32):
    %4 = "spirv.GroupNonUniformBitwiseOr"(%arg4) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
    "spirv.ReturnValue"(%4) : (i32) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "non_uniform_bitwise_xor"}> ({
  ^bb0(%arg3: i32):
    %3 = "spirv.GroupNonUniformBitwiseXor"(%arg3) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
    "spirv.ReturnValue"(%3) : (i32) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> i1, sym_name = "non_uniform_logical_and"}> ({
  ^bb0(%arg2: i1):
    %2 = "spirv.GroupNonUniformLogicalAnd"(%arg2) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i1) -> i1
    "spirv.ReturnValue"(%2) : (i1) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> i1, sym_name = "non_uniform_logical_or"}> ({
  ^bb0(%arg1: i1):
    %1 = "spirv.GroupNonUniformLogicalOr"(%arg1) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i1) -> i1
    "spirv.ReturnValue"(%1) : (i1) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> i1, sym_name = "non_uniform_logical_xor"}> ({
  ^bb0(%arg0: i1):
    %0 = "spirv.GroupNonUniformLogicalXor"(%arg0) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i1) -> i1
    "spirv.ReturnValue"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_10 {
            input: r#"func.func @iadd(%arg: i32) -> i32 {
  %0 = spirv.IAdd %arg, %arg: i32
  return %0: i32
}

func.func @atomic_compare_exchange_weak(%ptr: !spirv.ptr<i32, Workgroup>, %value: i32, %comparator: i32) -> i32 {
  %0 = spirv.AtomicCompareExchangeWeak <Workgroup> <Release> <Acquire> %ptr, %value, %comparator: !spirv.ptr<i32, Workgroup>
  return %0: i32
}

func.func @subgroup_ballot(%predicate: i1) -> vector<4xi32> {
  %0 = spirv.GroupNonUniformBallot <Workgroup> %predicate : vector<4xi32>
  return %0: vector<4xi32>
}

func.func @module_logical_glsl450() {
  spirv.module Logical GLSL450 { }
  return
}

func.func @module_physical_storage_buffer64_vulkan() {
  spirv.module PhysicalStorageBuffer64 Vulkan { }
  return
}

//===----------------------------------------------------------------------===//
// Integer Dot Product ops
//===----------------------------------------------------------------------===//

func.func @sdot_scalar_i32_i32(%a: i32) -> i32 {
  %r = spirv.SDot %a, %a, <PackedVectorFormat4x8Bit>: i32 -> i32
  return %r: i32
}

func.func @sdot_vector_4xi8_i64(%a: vector<4xi8>) -> i64 {
  %r = spirv.SDot %a, %a: vector<4xi8> -> i64
  return %r: i64
}

func.func @sdot_vector_4xi16_i64(%a: vector<4xi16>) -> i64 {
  %r = spirv.SDot %a, %a: vector<4xi16> -> i64
  return %r: i64
}

func.func @sudot_scalar_i32_i32(%a: i32) -> i32 {
  %r = spirv.SUDot %a, %a, <PackedVectorFormat4x8Bit>: i32 -> i32
  return %r: i32
}

func.func @sudot_vector_4xi8_i64(%a: vector<4xi8>) -> i64 {
  %r = spirv.SUDot %a, %a: vector<4xi8> -> i64
  return %r: i64
}

func.func @sudot_vector_4xi16_i64(%a: vector<4xi16>) -> i64 {
  %r = spirv.SUDot %a, %a: vector<4xi16> -> i64
  return %r: i64
}

func.func @udot_scalar_i32_i32(%a: i32) -> i32 {
  %r = spirv.UDot %a, %a, <PackedVectorFormat4x8Bit>: i32 -> i32
  return %r: i32
}

func.func @udot_vector_4xi8_i64(%a: vector<4xi8>) -> i64 {
  %r = spirv.UDot %a, %a: vector<4xi8> -> i64
  return %r: i64
}

func.func @udot_vector_4xi16_i64(%a: vector<4xi16>) -> i64 {
  %r = spirv.UDot %a, %a: vector<4xi16> -> i64
  return %r: i64
}

func.func @sdot_acc_sat_scalar_i32_i32(%a: i32) -> i32 {
  %r = spirv.SDotAccSat %a, %a, %a, <PackedVectorFormat4x8Bit>: i32 -> i32
  return %r: i32
}

func.func @sdot_acc_sat_vector_4xi8_i64(%a: vector<4xi8>, %acc: i64) -> i64 {
  %r = spirv.SDotAccSat %a, %a, %acc: vector<4xi8> -> i64
  return %r: i64
}

func.func @sdot_acc_sat_vector_4xi16_i64(%a: vector<4xi16>, %acc: i64) -> i64 {
  %r = spirv.SDotAccSat %a, %a, %acc: vector<4xi16> -> i64
  return %r: i64
}

func.func @sudot_acc_sat_scalar_i32_i32(%a: i32) -> i32 {
  %r = spirv.SUDotAccSat %a, %a, %a, <PackedVectorFormat4x8Bit>: i32 -> i32
  return %r: i32
}

func.func @sudot_acc_sat_vector_4xi8_i64(%a: vector<4xi8>, %acc: i64) -> i64 {
  %r = spirv.SUDotAccSat %a, %a, %acc: vector<4xi8> -> i64
  return %r: i64
}

func.func @sudot_acc_sat_vector_4xi16_i64(%a: vector<4xi16>, %acc: i64) -> i64 {
  %r = spirv.SUDotAccSat %a, %a, %acc: vector<4xi16> -> i64
  return %r: i64
}

func.func @udot_acc_sat_scalar_i32_i32(%a: i32) -> i32 {
  %r = spirv.UDotAccSat %a, %a, %a, <PackedVectorFormat4x8Bit>: i32 -> i32
  return %r: i32
}

func.func @udot_acc_sat_vector_4xi8_i64(%a: vector<4xi8>, %acc: i64) -> i64 {
  %r = spirv.UDotAccSat %a, %a, %acc: vector<4xi8> -> i64
  return %r: i64
}

func.func @udot_acc_sat_vector_4xi16_i64(%a: vector<4xi16>, %acc: i64) -> i64 {
  %r = spirv.UDotAccSat %a, %a, %acc: vector<4xi16> -> i64
  return %r: i64
}

//===----------------------------------------------------------------------===//
// Dot Product op with bfloat16
//===----------------------------------------------------------------------===//

func.func @dot_vector_4xbf16_bf16(%a: vector<4xbf16>, %b: vector<4xbf16>) -> bf16 {
  %r = spirv.Dot %a, %a: vector<4xbf16> -> bf16
  return %r: bf16
}

//===----------------------------------------------------------------------===//
// Primitive ops
//===----------------------------------------------------------------------===//

func.func @emit_vertex() -> () {
  spirv.EmitVertex
  return
}

func.func @end_primitive() -> () {
  spirv.EndPrimitive
  return
}

//===----------------------------------------------------------------------===//
// Mesh ops
//===----------------------------------------------------------------------===//

func.func @emit_mesh_tasks(%0 : i32) -> () {
  spirv.EXT.EmitMeshTasks %0, %0, %0 : i32, i32, i32
}

func.func @set_mesh_outputs(%0 : i32, %1 : i32) -> () {
  spirv.EXT.SetMeshOutputs %0, %1 : i32, i32
  spirv.Return
}

//===----------------------------------------------------------------------===//
// Replicated Composite Constant op
//===----------------------------------------------------------------------===//

func.func @constant_composite_replicate() -> () {
  %0 = spirv.EXT.ConstantCompositeReplicate [1 : i32] : vector<2xi32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// GraphARM ops
//===----------------------------------------------------------------------===//

spirv.ARM.Graph @graph_arm(%arg0: !spirv.arm.tensor<1x16x16x16xi8>) -> !spirv.arm.tensor<1x16x16x16xi8> {
  spirv.ARM.GraphOutputs %arg0 : !spirv.arm.tensor<1x16x16x16xi8>
}
"#,
            custom: r#"module {
  func.func @iadd(%arg0: i32) -> i32 {
    %0 = spirv.IAdd %arg0, %arg0 : i32
    return %0 : i32
  }
  func.func @atomic_compare_exchange_weak(%arg0: !spirv.ptr<i32, Workgroup>, %arg1: i32, %arg2: i32) -> i32 {
    %0 = spirv.AtomicCompareExchangeWeak <Workgroup> <Release> <Acquire> %arg0, %arg1, %arg2 : !spirv.ptr<i32, Workgroup>
    return %0 : i32
  }
  func.func @subgroup_ballot(%arg0: i1) -> vector<4xi32> {
    %0 = spirv.GroupNonUniformBallot <Workgroup> %arg0 : vector<4xi32>
    return %0 : vector<4xi32>
  }
  func.func @module_logical_glsl450() {
    spirv.module Logical GLSL450 {
    }
    return
  }
  func.func @module_physical_storage_buffer64_vulkan() {
    spirv.module PhysicalStorageBuffer64 Vulkan {
    }
    return
  }
  func.func @sdot_scalar_i32_i32(%arg0: i32) -> i32 {
    %0 = spirv.SDot %arg0, %arg0, <PackedVectorFormat4x8Bit> : i32 -> i32
    return %0 : i32
  }
  func.func @sdot_vector_4xi8_i64(%arg0: vector<4xi8>) -> i64 {
    %0 = spirv.SDot %arg0, %arg0 : vector<4xi8> -> i64
    return %0 : i64
  }
  func.func @sdot_vector_4xi16_i64(%arg0: vector<4xi16>) -> i64 {
    %0 = spirv.SDot %arg0, %arg0 : vector<4xi16> -> i64
    return %0 : i64
  }
  func.func @sudot_scalar_i32_i32(%arg0: i32) -> i32 {
    %0 = spirv.SUDot %arg0, %arg0, <PackedVectorFormat4x8Bit> : i32 -> i32
    return %0 : i32
  }
  func.func @sudot_vector_4xi8_i64(%arg0: vector<4xi8>) -> i64 {
    %0 = spirv.SUDot %arg0, %arg0 : vector<4xi8> -> i64
    return %0 : i64
  }
  func.func @sudot_vector_4xi16_i64(%arg0: vector<4xi16>) -> i64 {
    %0 = spirv.SUDot %arg0, %arg0 : vector<4xi16> -> i64
    return %0 : i64
  }
  func.func @udot_scalar_i32_i32(%arg0: i32) -> i32 {
    %0 = spirv.UDot %arg0, %arg0, <PackedVectorFormat4x8Bit> : i32 -> i32
    return %0 : i32
  }
  func.func @udot_vector_4xi8_i64(%arg0: vector<4xi8>) -> i64 {
    %0 = spirv.UDot %arg0, %arg0 : vector<4xi8> -> i64
    return %0 : i64
  }
  func.func @udot_vector_4xi16_i64(%arg0: vector<4xi16>) -> i64 {
    %0 = spirv.UDot %arg0, %arg0 : vector<4xi16> -> i64
    return %0 : i64
  }
  func.func @sdot_acc_sat_scalar_i32_i32(%arg0: i32) -> i32 {
    %0 = spirv.SDotAccSat %arg0, %arg0, %arg0, <PackedVectorFormat4x8Bit> : i32 -> i32
    return %0 : i32
  }
  func.func @sdot_acc_sat_vector_4xi8_i64(%arg0: vector<4xi8>, %arg1: i64) -> i64 {
    %0 = spirv.SDotAccSat %arg0, %arg0, %arg1 : vector<4xi8> -> i64
    return %0 : i64
  }
  func.func @sdot_acc_sat_vector_4xi16_i64(%arg0: vector<4xi16>, %arg1: i64) -> i64 {
    %0 = spirv.SDotAccSat %arg0, %arg0, %arg1 : vector<4xi16> -> i64
    return %0 : i64
  }
  func.func @sudot_acc_sat_scalar_i32_i32(%arg0: i32) -> i32 {
    %0 = spirv.SUDotAccSat %arg0, %arg0, %arg0, <PackedVectorFormat4x8Bit> : i32 -> i32
    return %0 : i32
  }
  func.func @sudot_acc_sat_vector_4xi8_i64(%arg0: vector<4xi8>, %arg1: i64) -> i64 {
    %0 = spirv.SUDotAccSat %arg0, %arg0, %arg1 : vector<4xi8> -> i64
    return %0 : i64
  }
  func.func @sudot_acc_sat_vector_4xi16_i64(%arg0: vector<4xi16>, %arg1: i64) -> i64 {
    %0 = spirv.SUDotAccSat %arg0, %arg0, %arg1 : vector<4xi16> -> i64
    return %0 : i64
  }
  func.func @udot_acc_sat_scalar_i32_i32(%arg0: i32) -> i32 {
    %0 = spirv.UDotAccSat %arg0, %arg0, %arg0, <PackedVectorFormat4x8Bit> : i32 -> i32
    return %0 : i32
  }
  func.func @udot_acc_sat_vector_4xi8_i64(%arg0: vector<4xi8>, %arg1: i64) -> i64 {
    %0 = spirv.UDotAccSat %arg0, %arg0, %arg1 : vector<4xi8> -> i64
    return %0 : i64
  }
  func.func @udot_acc_sat_vector_4xi16_i64(%arg0: vector<4xi16>, %arg1: i64) -> i64 {
    %0 = spirv.UDotAccSat %arg0, %arg0, %arg1 : vector<4xi16> -> i64
    return %0 : i64
  }
  func.func @dot_vector_4xbf16_bf16(%arg0: vector<4xbf16>, %arg1: vector<4xbf16>) -> bf16 {
    %0 = spirv.Dot %arg0, %arg0 : vector<4xbf16> -> bf16
    return %0 : bf16
  }
  func.func @emit_vertex() {
    spirv.EmitVertex
    return
  }
  func.func @end_primitive() {
    spirv.EndPrimitive
    return
  }
  func.func @emit_mesh_tasks(%arg0: i32) {
    spirv.EXT.EmitMeshTasks %arg0, %arg0, %arg0 : i32, i32, i32
  }
  func.func @set_mesh_outputs(%arg0: i32, %arg1: i32) {
    spirv.EXT.SetMeshOutputs %arg0, %arg1 : i32, i32
    spirv.Return
  }
  func.func @constant_composite_replicate() {
    %0 = spirv.EXT.ConstantCompositeReplicate [1 : i32] : vector<2xi32>
    spirv.Return
  }
  spirv.ARM.Graph @graph_arm(%arg0: !spirv.arm.tensor<1x16x16x16xi8>) -> !spirv.arm.tensor<1x16x16x16xi8> {
    spirv.ARM.GraphOutputs %arg0 : !spirv.arm.tensor<1x16x16x16xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "iadd"}> ({
  ^bb0(%arg34: i32):
    %22 = "spirv.IAdd"(%arg34, %arg34) : (i32, i32) -> i32
    "func.return"(%22) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!spirv.ptr<i32, Workgroup>, i32, i32) -> i32, sym_name = "atomic_compare_exchange_weak"}> ({
  ^bb0(%arg31: !spirv.ptr<i32, Workgroup>, %arg32: i32, %arg33: i32):
    %21 = "spirv.AtomicCompareExchangeWeak"(%arg31, %arg32, %arg33) <{equal_semantics = #spirv.memory_semantics<Release>, memory_scope = #spirv.scope<Workgroup>, unequal_semantics = #spirv.memory_semantics<Acquire>}> : (!spirv.ptr<i32, Workgroup>, i32, i32) -> i32
    "func.return"(%21) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1) -> vector<4xi32>, sym_name = "subgroup_ballot"}> ({
  ^bb0(%arg30: i1):
    %20 = "spirv.GroupNonUniformBallot"(%arg30) <{execution_scope = #spirv.scope<Workgroup>}> : (i1) -> vector<4xi32>
    "func.return"(%20) : (vector<4xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "module_logical_glsl450"}> ({
    "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    ^bb0:
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "module_physical_storage_buffer64_vulkan"}> ({
    "spirv.module"() <{addressing_model = #spirv.addressing_model<PhysicalStorageBuffer64>, memory_model = #spirv.memory_model<Vulkan>}> ({
    ^bb0:
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "sdot_scalar_i32_i32"}> ({
  ^bb0(%arg29: i32):
    %19 = "spirv.SDot"(%arg29, %arg29) <{format = #spirv.packed_vector_format<PackedVectorFormat4x8Bit>}> : (i32, i32) -> i32
    "func.return"(%19) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>) -> i64, sym_name = "sdot_vector_4xi8_i64"}> ({
  ^bb0(%arg28: vector<4xi8>):
    %18 = "spirv.SDot"(%arg28, %arg28) : (vector<4xi8>, vector<4xi8>) -> i64
    "func.return"(%18) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi16>) -> i64, sym_name = "sdot_vector_4xi16_i64"}> ({
  ^bb0(%arg27: vector<4xi16>):
    %17 = "spirv.SDot"(%arg27, %arg27) : (vector<4xi16>, vector<4xi16>) -> i64
    "func.return"(%17) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "sudot_scalar_i32_i32"}> ({
  ^bb0(%arg26: i32):
    %16 = "spirv.SUDot"(%arg26, %arg26) <{format = #spirv.packed_vector_format<PackedVectorFormat4x8Bit>}> : (i32, i32) -> i32
    "func.return"(%16) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>) -> i64, sym_name = "sudot_vector_4xi8_i64"}> ({
  ^bb0(%arg25: vector<4xi8>):
    %15 = "spirv.SUDot"(%arg25, %arg25) : (vector<4xi8>, vector<4xi8>) -> i64
    "func.return"(%15) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi16>) -> i64, sym_name = "sudot_vector_4xi16_i64"}> ({
  ^bb0(%arg24: vector<4xi16>):
    %14 = "spirv.SUDot"(%arg24, %arg24) : (vector<4xi16>, vector<4xi16>) -> i64
    "func.return"(%14) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "udot_scalar_i32_i32"}> ({
  ^bb0(%arg23: i32):
    %13 = "spirv.UDot"(%arg23, %arg23) <{format = #spirv.packed_vector_format<PackedVectorFormat4x8Bit>}> : (i32, i32) -> i32
    "func.return"(%13) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>) -> i64, sym_name = "udot_vector_4xi8_i64"}> ({
  ^bb0(%arg22: vector<4xi8>):
    %12 = "spirv.UDot"(%arg22, %arg22) : (vector<4xi8>, vector<4xi8>) -> i64
    "func.return"(%12) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi16>) -> i64, sym_name = "udot_vector_4xi16_i64"}> ({
  ^bb0(%arg21: vector<4xi16>):
    %11 = "spirv.UDot"(%arg21, %arg21) : (vector<4xi16>, vector<4xi16>) -> i64
    "func.return"(%11) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "sdot_acc_sat_scalar_i32_i32"}> ({
  ^bb0(%arg20: i32):
    %10 = "spirv.SDotAccSat"(%arg20, %arg20, %arg20) <{format = #spirv.packed_vector_format<PackedVectorFormat4x8Bit>}> : (i32, i32, i32) -> i32
    "func.return"(%10) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>, i64) -> i64, sym_name = "sdot_acc_sat_vector_4xi8_i64"}> ({
  ^bb0(%arg18: vector<4xi8>, %arg19: i64):
    %9 = "spirv.SDotAccSat"(%arg18, %arg18, %arg19) : (vector<4xi8>, vector<4xi8>, i64) -> i64
    "func.return"(%9) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi16>, i64) -> i64, sym_name = "sdot_acc_sat_vector_4xi16_i64"}> ({
  ^bb0(%arg16: vector<4xi16>, %arg17: i64):
    %8 = "spirv.SDotAccSat"(%arg16, %arg16, %arg17) : (vector<4xi16>, vector<4xi16>, i64) -> i64
    "func.return"(%8) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "sudot_acc_sat_scalar_i32_i32"}> ({
  ^bb0(%arg15: i32):
    %7 = "spirv.SUDotAccSat"(%arg15, %arg15, %arg15) <{format = #spirv.packed_vector_format<PackedVectorFormat4x8Bit>}> : (i32, i32, i32) -> i32
    "func.return"(%7) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>, i64) -> i64, sym_name = "sudot_acc_sat_vector_4xi8_i64"}> ({
  ^bb0(%arg13: vector<4xi8>, %arg14: i64):
    %6 = "spirv.SUDotAccSat"(%arg13, %arg13, %arg14) : (vector<4xi8>, vector<4xi8>, i64) -> i64
    "func.return"(%6) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi16>, i64) -> i64, sym_name = "sudot_acc_sat_vector_4xi16_i64"}> ({
  ^bb0(%arg11: vector<4xi16>, %arg12: i64):
    %5 = "spirv.SUDotAccSat"(%arg11, %arg11, %arg12) : (vector<4xi16>, vector<4xi16>, i64) -> i64
    "func.return"(%5) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "udot_acc_sat_scalar_i32_i32"}> ({
  ^bb0(%arg10: i32):
    %4 = "spirv.UDotAccSat"(%arg10, %arg10, %arg10) <{format = #spirv.packed_vector_format<PackedVectorFormat4x8Bit>}> : (i32, i32, i32) -> i32
    "func.return"(%4) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>, i64) -> i64, sym_name = "udot_acc_sat_vector_4xi8_i64"}> ({
  ^bb0(%arg8: vector<4xi8>, %arg9: i64):
    %3 = "spirv.UDotAccSat"(%arg8, %arg8, %arg9) : (vector<4xi8>, vector<4xi8>, i64) -> i64
    "func.return"(%3) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi16>, i64) -> i64, sym_name = "udot_acc_sat_vector_4xi16_i64"}> ({
  ^bb0(%arg6: vector<4xi16>, %arg7: i64):
    %2 = "spirv.UDotAccSat"(%arg6, %arg6, %arg7) : (vector<4xi16>, vector<4xi16>, i64) -> i64
    "func.return"(%2) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xbf16>, vector<4xbf16>) -> bf16, sym_name = "dot_vector_4xbf16_bf16"}> ({
  ^bb0(%arg4: vector<4xbf16>, %arg5: vector<4xbf16>):
    %1 = "spirv.Dot"(%arg4, %arg4) : (vector<4xbf16>, vector<4xbf16>) -> bf16
    "func.return"(%1) : (bf16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "emit_vertex"}> ({
    "spirv.EmitVertex"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "end_primitive"}> ({
    "spirv.EndPrimitive"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "emit_mesh_tasks"}> ({
  ^bb0(%arg3: i32):
    "spirv.EXT.EmitMeshTasks"(%arg3, %arg3, %arg3) : (i32, i32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "set_mesh_outputs"}> ({
  ^bb0(%arg1: i32, %arg2: i32):
    "spirv.EXT.SetMeshOutputs"(%arg1, %arg2) : (i32, i32) -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "constant_composite_replicate"}> ({
    %0 = "spirv.EXT.ConstantCompositeReplicate"() <{value = 1 : i32}> : () -> vector<2xi32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x16x16x16xi8>) -> !spirv.arm.tensor<1x16x16x16xi8>, sym_name = "graph_arm"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<1x16x16x16xi8>):
    "spirv.ARM.GraphOutputs"(%arg0) : (!spirv.arm.tensor<1x16x16x16xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_11 {
            input: r#"// Test nested loops with block arguments

spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader], []> {
  spirv.GlobalVariable @__builtin_var_NumWorkgroups__ built_in("NumWorkgroups") : !spirv.ptr<vector<3xi32>, Input>
  spirv.GlobalVariable @__builtin_var_WorkgroupId__ built_in("WorkgroupId") : !spirv.ptr<vector<3xi32>, Input>
  spirv.func @fmul_kernel() "None" {
    %3 = spirv.Constant 12 : i32
    %4 = spirv.Constant 32 : i32
    %5 = spirv.Constant 4 : i32
    %6 = spirv.mlir.addressof @__builtin_var_WorkgroupId__ : !spirv.ptr<vector<3xi32>, Input>
    %7 = spirv.Load "Input" %6 : vector<3xi32>
    %8 = spirv.CompositeExtract %7[0 : i32] : vector<3xi32>
    %9 = spirv.mlir.addressof @__builtin_var_WorkgroupId__ : !spirv.ptr<vector<3xi32>, Input>
    %10 = spirv.Load "Input" %9 : vector<3xi32>
    %11 = spirv.CompositeExtract %10[1 : i32] : vector<3xi32>
    %18 = spirv.mlir.addressof @__builtin_var_NumWorkgroups__ : !spirv.ptr<vector<3xi32>, Input>
    %19 = spirv.Load "Input" %18 : vector<3xi32>
    %20 = spirv.CompositeExtract %19[0 : i32] : vector<3xi32>
    %21 = spirv.mlir.addressof @__builtin_var_NumWorkgroups__ : !spirv.ptr<vector<3xi32>, Input>
    %22 = spirv.Load "Input" %21 : vector<3xi32>
    %23 = spirv.CompositeExtract %22[1 : i32] : vector<3xi32>
    %30 = spirv.IMul %11, %4 : i32
    %31 = spirv.IMul %23, %4 : i32

    spirv.mlir.loop {
      spirv.Branch ^bb1(%30 : i32)
    ^bb1(%32: i32):
      %33 = spirv.SLessThan %32, %3 : i32
      spirv.BranchConditional %33, ^bb2, ^bb3
    ^bb2:
      %34 = spirv.IMul %8, %5 : i32
      %35 = spirv.IMul %20, %5 : i32
      spirv.mlir.loop {
        spirv.Branch ^bb1(%34 : i32)
      ^bb1(%37: i32):
        %38 = spirv.SLessThan %37, %5 : i32
        spirv.BranchConditional %38, ^bb2, ^bb3
      ^bb2:
        %48 = spirv.IAdd %37, %35 : i32
        spirv.Branch ^bb1(%48 : i32)
      ^bb3:
        spirv.mlir.merge
      }
      %36 = spirv.IAdd %32, %31 : i32
      spirv.Branch ^bb1(%36 : i32)
    ^bb3:
      spirv.mlir.merge
    }
    spirv.Return
  }

  spirv.EntryPoint "GLCompute" @fmul_kernel, @__builtin_var_WorkgroupId__, @__builtin_var_NumWorkgroups__
  spirv.ExecutionMode @fmul_kernel "LocalSize", 32, 1, 1
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader], []> {
    spirv.GlobalVariable @__builtin_var_NumWorkgroups__ built_in("NumWorkgroups") : !spirv.ptr<vector<3xi32>, Input>
    spirv.GlobalVariable @__builtin_var_WorkgroupId__ built_in("WorkgroupId") : !spirv.ptr<vector<3xi32>, Input>
    spirv.func @fmul_kernel() "None" {
      %cst12_i32 = spirv.Constant 12 : i32
      %cst32_i32 = spirv.Constant 32 : i32
      %cst4_i32 = spirv.Constant 4 : i32
      %__builtin_var_WorkgroupId___addr = spirv.mlir.addressof @__builtin_var_WorkgroupId__ : !spirv.ptr<vector<3xi32>, Input>
      %0 = spirv.Load "Input" %__builtin_var_WorkgroupId___addr : vector<3xi32>
      %1 = spirv.CompositeExtract %0[0 : i32] : vector<3xi32>
      %__builtin_var_WorkgroupId___addr_0 = spirv.mlir.addressof @__builtin_var_WorkgroupId__ : !spirv.ptr<vector<3xi32>, Input>
      %2 = spirv.Load "Input" %__builtin_var_WorkgroupId___addr_0 : vector<3xi32>
      %3 = spirv.CompositeExtract %2[1 : i32] : vector<3xi32>
      %__builtin_var_NumWorkgroups___addr = spirv.mlir.addressof @__builtin_var_NumWorkgroups__ : !spirv.ptr<vector<3xi32>, Input>
      %4 = spirv.Load "Input" %__builtin_var_NumWorkgroups___addr : vector<3xi32>
      %5 = spirv.CompositeExtract %4[0 : i32] : vector<3xi32>
      %__builtin_var_NumWorkgroups___addr_1 = spirv.mlir.addressof @__builtin_var_NumWorkgroups__ : !spirv.ptr<vector<3xi32>, Input>
      %6 = spirv.Load "Input" %__builtin_var_NumWorkgroups___addr_1 : vector<3xi32>
      %7 = spirv.CompositeExtract %6[1 : i32] : vector<3xi32>
      %8 = spirv.IMul %3, %cst32_i32 : i32
      %9 = spirv.IMul %7, %cst32_i32 : i32
      spirv.mlir.loop {
        spirv.Branch ^bb1(%8 : i32)
      ^bb1(%10: i32):  // 2 preds: ^bb0, ^bb2
        %11 = spirv.SLessThan %10, %cst12_i32 : i32
        spirv.BranchConditional %11, ^bb2, ^bb3
      ^bb2:  // pred: ^bb1
        %12 = spirv.IMul %1, %cst4_i32 : i32
        %13 = spirv.IMul %5, %cst4_i32 : i32
        spirv.mlir.loop {
          spirv.Branch ^bb1(%12 : i32)
        ^bb1(%15: i32):  // 2 preds: ^bb0, ^bb2
          %16 = spirv.SLessThan %15, %cst4_i32 : i32
          spirv.BranchConditional %16, ^bb2, ^bb3
        ^bb2:  // pred: ^bb1
          %17 = spirv.IAdd %15, %13 : i32
          spirv.Branch ^bb1(%17 : i32)
        ^bb3:  // pred: ^bb1
          spirv.mlir.merge
        }
        %14 = spirv.IAdd %10, %9 : i32
        spirv.Branch ^bb1(%14 : i32)
      ^bb3:  // pred: ^bb1
        spirv.mlir.merge
      }
      spirv.Return
    }
    spirv.EntryPoint "GLCompute" @fmul_kernel, @__builtin_var_WorkgroupId__, @__builtin_var_NumWorkgroups__
    spirv.ExecutionMode @fmul_kernel "LocalSize", 32, 1, 1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader], []>}> ({
    "spirv.GlobalVariable"() <{built_in = "NumWorkgroups", sym_name = "__builtin_var_NumWorkgroups__", type = !spirv.ptr<vector<3xi32>, Input>}> : () -> ()
    "spirv.GlobalVariable"() <{built_in = "WorkgroupId", sym_name = "__builtin_var_WorkgroupId__", type = !spirv.ptr<vector<3xi32>, Input>}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "fmul_kernel"}> ({
      %0 = "spirv.Constant"() <{value = 12 : i32}> : () -> i32
      %1 = "spirv.Constant"() <{value = 32 : i32}> : () -> i32
      %2 = "spirv.Constant"() <{value = 4 : i32}> : () -> i32
      %3 = "spirv.mlir.addressof"() <{variable = @__builtin_var_WorkgroupId__}> : () -> !spirv.ptr<vector<3xi32>, Input>
      %4 = "spirv.Load"(%3) : (!spirv.ptr<vector<3xi32>, Input>) -> vector<3xi32>
      %5 = "spirv.CompositeExtract"(%4) <{indices = [0 : i32]}> : (vector<3xi32>) -> i32
      %6 = "spirv.mlir.addressof"() <{variable = @__builtin_var_WorkgroupId__}> : () -> !spirv.ptr<vector<3xi32>, Input>
      %7 = "spirv.Load"(%6) : (!spirv.ptr<vector<3xi32>, Input>) -> vector<3xi32>
      %8 = "spirv.CompositeExtract"(%7) <{indices = [1 : i32]}> : (vector<3xi32>) -> i32
      %9 = "spirv.mlir.addressof"() <{variable = @__builtin_var_NumWorkgroups__}> : () -> !spirv.ptr<vector<3xi32>, Input>
      %10 = "spirv.Load"(%9) : (!spirv.ptr<vector<3xi32>, Input>) -> vector<3xi32>
      %11 = "spirv.CompositeExtract"(%10) <{indices = [0 : i32]}> : (vector<3xi32>) -> i32
      %12 = "spirv.mlir.addressof"() <{variable = @__builtin_var_NumWorkgroups__}> : () -> !spirv.ptr<vector<3xi32>, Input>
      %13 = "spirv.Load"(%12) : (!spirv.ptr<vector<3xi32>, Input>) -> vector<3xi32>
      %14 = "spirv.CompositeExtract"(%13) <{indices = [1 : i32]}> : (vector<3xi32>) -> i32
      %15 = "spirv.IMul"(%8, %1) : (i32, i32) -> i32
      %16 = "spirv.IMul"(%14, %1) : (i32, i32) -> i32
      "spirv.mlir.loop"() <{loop_control = #spirv.loop_control<None>}> ({
        "spirv.Branch"(%15)[^bb1] : (i32) -> ()
      ^bb1(%17: i32):  // 2 preds: ^bb0, ^bb2
        %18 = "spirv.SLessThan"(%17, %0) : (i32, i32) -> i1
        "spirv.BranchConditional"(%18)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
      ^bb2:  // pred: ^bb1
        %19 = "spirv.IMul"(%5, %2) : (i32, i32) -> i32
        %20 = "spirv.IMul"(%11, %2) : (i32, i32) -> i32
        "spirv.mlir.loop"() <{loop_control = #spirv.loop_control<None>}> ({
          "spirv.Branch"(%19)[^bb1] : (i32) -> ()
        ^bb1(%22: i32):  // 2 preds: ^bb0, ^bb2
          %23 = "spirv.SLessThan"(%22, %2) : (i32, i32) -> i1
          "spirv.BranchConditional"(%23)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
        ^bb2:  // pred: ^bb1
          %24 = "spirv.IAdd"(%22, %20) : (i32, i32) -> i32
          "spirv.Branch"(%24)[^bb1] : (i32) -> ()
        ^bb3:  // pred: ^bb1
          "spirv.mlir.merge"() : () -> ()
        }) : () -> ()
        %21 = "spirv.IAdd"(%17, %16) : (i32, i32) -> i32
        "spirv.Branch"(%21)[^bb1] : (i32) -> ()
      ^bb3:  // pred: ^bb1
        "spirv.mlir.merge"() : () -> ()
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @fmul_kernel, interface = [@__builtin_var_WorkgroupId__, @__builtin_var_NumWorkgroups__]}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<LocalSize>, fn = @fmul_kernel, values = [32 : i32, 1 : i32, 1 : i32]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_12 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, Int16, Int8], []> {
  spirv.func @bitcount(%arg: i32) -> i32 "None" {
    %0 = spirv.BitCount %arg : i32
    spirv.ReturnValue %0 : i32
  }
  spirv.func @bit_field_insert(%base: vector<3xi32>, %insert: vector<3xi32>, %offset: i32, %count: i16) -> vector<3xi32> "None" {
    %0 = spirv.BitFieldInsert %base, %insert, %offset, %count : vector<3xi32>, i32, i16
    spirv.ReturnValue %0 : vector<3xi32>
  }
  spirv.func @bit_field_s_extract(%base: vector<3xi32>, %offset: i8, %count: i8) -> vector<3xi32> "None" {
    %0 = spirv.BitFieldSExtract %base, %offset, %count : vector<3xi32>, i8, i8
    spirv.ReturnValue %0 : vector<3xi32>
  }
  spirv.func @bit_field_u_extract(%base: vector<3xi32>, %offset: i8, %count: i8) -> vector<3xi32> "None" {
    %0 = spirv.BitFieldUExtract %base, %offset, %count : vector<3xi32>, i8, i8
    spirv.ReturnValue %0 : vector<3xi32>
  }
  spirv.func @bitreverse(%arg: i32) -> i32 "None" {
    %0 = spirv.BitReverse %arg : i32
    spirv.ReturnValue %0 : i32
  }
  spirv.func @not(%arg: i32) -> i32 "None" {
    %0 = spirv.Not %arg : i32
    spirv.ReturnValue %0 : i32
  }
  spirv.func @bitwise_scalar(%arg0 : i32, %arg1 : i32) "None" {
    %0 = spirv.BitwiseAnd %arg0, %arg1 : i32
    %1 = spirv.BitwiseOr %arg0, %arg1 : i32
    %2 = spirv.BitwiseXor %arg0, %arg1 : i32
    spirv.Return
  }
  spirv.func @shift_left_logical(%arg0: i32, %arg1 : i16) -> i32 "None" {
    %0 = spirv.ShiftLeftLogical %arg0, %arg1: i32, i16
    spirv.ReturnValue %0 : i32
  }
  spirv.func @shift_right_arithmetic(%arg0: vector<4xi32>, %arg1 : vector<4xi8>) -> vector<4xi32> "None" {
    %0 = spirv.ShiftRightArithmetic %arg0, %arg1: vector<4xi32>, vector<4xi8>
    spirv.ReturnValue %0 : vector<4xi32>
  }
  spirv.func @shift_right_logical(%arg0: vector<2xi32>, %arg1 : vector<2xi8>) -> vector<2xi32> "None" {
    %0 = spirv.ShiftRightLogical %arg0, %arg1: vector<2xi32>, vector<2xi8>
    spirv.ReturnValue %0 : vector<2xi32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, Int16, Int8], []> {
    spirv.func @bitcount(%arg0: i32) -> i32 "None" {
      %0 = spirv.BitCount %arg0 : i32
      spirv.ReturnValue %0 : i32
    }
    spirv.func @bit_field_insert(%arg0: vector<3xi32>, %arg1: vector<3xi32>, %arg2: i32, %arg3: i16) -> vector<3xi32> "None" {
      %0 = spirv.BitFieldInsert %arg0, %arg1, %arg2, %arg3 : vector<3xi32>, i32, i16
      spirv.ReturnValue %0 : vector<3xi32>
    }
    spirv.func @bit_field_s_extract(%arg0: vector<3xi32>, %arg1: i8, %arg2: i8) -> vector<3xi32> "None" {
      %0 = spirv.BitFieldSExtract %arg0, %arg1, %arg2 : vector<3xi32>, i8, i8
      spirv.ReturnValue %0 : vector<3xi32>
    }
    spirv.func @bit_field_u_extract(%arg0: vector<3xi32>, %arg1: i8, %arg2: i8) -> vector<3xi32> "None" {
      %0 = spirv.BitFieldUExtract %arg0, %arg1, %arg2 : vector<3xi32>, i8, i8
      spirv.ReturnValue %0 : vector<3xi32>
    }
    spirv.func @bitreverse(%arg0: i32) -> i32 "None" {
      %0 = spirv.BitReverse %arg0 : i32
      spirv.ReturnValue %0 : i32
    }
    spirv.func @not(%arg0: i32) -> i32 "None" {
      %0 = spirv.Not %arg0 : i32
      spirv.ReturnValue %0 : i32
    }
    spirv.func @bitwise_scalar(%arg0: i32, %arg1: i32) "None" {
      %0 = spirv.BitwiseAnd %arg0, %arg1 : i32
      %1 = spirv.BitwiseOr %arg0, %arg1 : i32
      %2 = spirv.BitwiseXor %arg0, %arg1 : i32
      spirv.Return
    }
    spirv.func @shift_left_logical(%arg0: i32, %arg1: i16) -> i32 "None" {
      %0 = spirv.ShiftLeftLogical %arg0, %arg1 : i32, i16
      spirv.ReturnValue %0 : i32
    }
    spirv.func @shift_right_arithmetic(%arg0: vector<4xi32>, %arg1: vector<4xi8>) -> vector<4xi32> "None" {
      %0 = spirv.ShiftRightArithmetic %arg0, %arg1 : vector<4xi32>, vector<4xi8>
      spirv.ReturnValue %0 : vector<4xi32>
    }
    spirv.func @shift_right_logical(%arg0: vector<2xi32>, %arg1: vector<2xi8>) -> vector<2xi32> "None" {
      %0 = spirv.ShiftRightLogical %arg0, %arg1 : vector<2xi32>, vector<2xi8>
      spirv.ReturnValue %0 : vector<2xi32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage, Int16, Int8], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "bitcount"}> ({
    ^bb0(%arg20: i32):
      %11 = "spirv.BitCount"(%arg20) : (i32) -> i32
      "spirv.ReturnValue"(%11) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xi32>, vector<3xi32>, i32, i16) -> vector<3xi32>, sym_name = "bit_field_insert"}> ({
    ^bb0(%arg16: vector<3xi32>, %arg17: vector<3xi32>, %arg18: i32, %arg19: i16):
      %10 = "spirv.BitFieldInsert"(%arg16, %arg17, %arg18, %arg19) : (vector<3xi32>, vector<3xi32>, i32, i16) -> vector<3xi32>
      "spirv.ReturnValue"(%10) : (vector<3xi32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xi32>, i8, i8) -> vector<3xi32>, sym_name = "bit_field_s_extract"}> ({
    ^bb0(%arg13: vector<3xi32>, %arg14: i8, %arg15: i8):
      %9 = "spirv.BitFieldSExtract"(%arg13, %arg14, %arg15) : (vector<3xi32>, i8, i8) -> vector<3xi32>
      "spirv.ReturnValue"(%9) : (vector<3xi32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xi32>, i8, i8) -> vector<3xi32>, sym_name = "bit_field_u_extract"}> ({
    ^bb0(%arg10: vector<3xi32>, %arg11: i8, %arg12: i8):
      %8 = "spirv.BitFieldUExtract"(%arg10, %arg11, %arg12) : (vector<3xi32>, i8, i8) -> vector<3xi32>
      "spirv.ReturnValue"(%8) : (vector<3xi32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "bitreverse"}> ({
    ^bb0(%arg9: i32):
      %7 = "spirv.BitReverse"(%arg9) : (i32) -> i32
      "spirv.ReturnValue"(%7) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "not"}> ({
    ^bb0(%arg8: i32):
      %6 = "spirv.Not"(%arg8) : (i32) -> i32
      "spirv.ReturnValue"(%6) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, i32) -> (), sym_name = "bitwise_scalar"}> ({
    ^bb0(%arg6: i32, %arg7: i32):
      %3 = "spirv.BitwiseAnd"(%arg6, %arg7) : (i32, i32) -> i32
      %4 = "spirv.BitwiseOr"(%arg6, %arg7) : (i32, i32) -> i32
      %5 = "spirv.BitwiseXor"(%arg6, %arg7) : (i32, i32) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, i16) -> i32, sym_name = "shift_left_logical"}> ({
    ^bb0(%arg4: i32, %arg5: i16):
      %2 = "spirv.ShiftLeftLogical"(%arg4, %arg5) : (i32, i16) -> i32
      "spirv.ReturnValue"(%2) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi8>) -> vector<4xi32>, sym_name = "shift_right_arithmetic"}> ({
    ^bb0(%arg2: vector<4xi32>, %arg3: vector<4xi8>):
      %1 = "spirv.ShiftRightArithmetic"(%arg2, %arg3) : (vector<4xi32>, vector<4xi8>) -> vector<4xi32>
      "spirv.ReturnValue"(%1) : (vector<4xi32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xi32>, vector<2xi8>) -> vector<2xi32>, sym_name = "shift_right_logical"}> ({
    ^bb0(%arg0: vector<2xi32>, %arg1: vector<2xi8>):
      %0 = "spirv.ShiftRightLogical"(%arg0, %arg1) : (vector<2xi32>, vector<2xi8>) -> vector<2xi32>
      "spirv.ReturnValue"(%0) : (vector<2xi32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_13 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.3,
  [Shader, Linkage, SubgroupBallotKHR, Groups, GroupNonUniformArithmetic, GroupUniformArithmeticKHR],
  [SPV_KHR_storage_buffer_storage_class, SPV_KHR_shader_ballot, SPV_KHR_uniform_group_instructions]> {
  spirv.func @subgroup_ballot(%predicate: i1) -> vector<4xi32> "None" {
    %0 = spirv.KHR.SubgroupBallot %predicate: vector<4xi32>
    spirv.ReturnValue %0: vector<4xi32>
  }
  spirv.func @group_broadcast_1(%value: f32, %localid: i32 ) -> f32 "None" {
    %0 = spirv.GroupBroadcast <Workgroup> %value, %localid : f32, i32
    spirv.ReturnValue %0: f32
  }
  spirv.func @group_broadcast_2(%value: f32, %localid: vector<3xi32> ) -> f32 "None" {
    %0 = spirv.GroupBroadcast <Workgroup> %value, %localid : f32, vector<3xi32>
    spirv.ReturnValue %0: f32
  }
  spirv.func @group_iadd(%value: i32) -> i32 "None" {
    %0 = spirv.GroupIAdd <Workgroup> <Reduce> %value : i32
    spirv.ReturnValue %0: i32
  }
  spirv.func @group_fadd(%value: f32) -> f32 "None" {
    %0 = spirv.GroupFAdd <Workgroup> <Reduce> %value : f32
    spirv.ReturnValue %0: f32
  }
  spirv.func @group_fmin(%value: f32) -> f32 "None" {
    %0 = spirv.GroupFMin <Workgroup> <Reduce> %value : f32
    spirv.ReturnValue %0: f32
  }
  spirv.func @group_umin(%value: i32) -> i32 "None" {
    %0 = spirv.GroupUMin <Workgroup> <Reduce> %value : i32
    spirv.ReturnValue %0: i32
  }
  spirv.func @group_smin(%value: i32) -> i32 "None" {
    %0 = spirv.GroupSMin <Workgroup> <Reduce> %value : i32
    spirv.ReturnValue %0: i32
  }
  spirv.func @group_fmax(%value: f32) -> f32 "None" {
    %0 = spirv.GroupFMax <Workgroup> <Reduce> %value : f32
    spirv.ReturnValue %0: f32
  }
  spirv.func @group_umax(%value: i32) -> i32 "None" {
    %0 = spirv.GroupUMax <Workgroup> <Reduce> %value : i32
    spirv.ReturnValue %0: i32
  }
  spirv.func @group_smax(%value: i32) -> i32 "None" {
    %0 = spirv.GroupSMax <Workgroup> <Reduce> %value : i32
    spirv.ReturnValue %0: i32
  }
  spirv.func @group_imul(%value: i32) -> i32 "None" {
    %0 = spirv.KHR.GroupIMul <Workgroup> <Reduce> %value : i32
    spirv.ReturnValue %0: i32
  }
  spirv.func @group_fmul(%value: f32) -> f32 "None" {
    %0 = spirv.KHR.GroupFMul <Workgroup> <Reduce> %value : f32
    spirv.ReturnValue %0: f32
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.3, [Shader, Linkage, SubgroupBallotKHR, Groups, GroupNonUniformArithmetic, GroupUniformArithmeticKHR], [SPV_KHR_storage_buffer_storage_class, SPV_KHR_shader_ballot, SPV_KHR_uniform_group_instructions]> {
    spirv.func @subgroup_ballot(%arg0: i1) -> vector<4xi32> "None" {
      %0 = spirv.KHR.SubgroupBallot %arg0 : vector<4xi32>
      spirv.ReturnValue %0 : vector<4xi32>
    }
    spirv.func @group_broadcast_1(%arg0: f32, %arg1: i32) -> f32 "None" {
      %0 = spirv.GroupBroadcast <Workgroup> %arg0, %arg1 : f32, i32
      spirv.ReturnValue %0 : f32
    }
    spirv.func @group_broadcast_2(%arg0: f32, %arg1: vector<3xi32>) -> f32 "None" {
      %0 = spirv.GroupBroadcast <Workgroup> %arg0, %arg1 : f32, vector<3xi32>
      spirv.ReturnValue %0 : f32
    }
    spirv.func @group_iadd(%arg0: i32) -> i32 "None" {
      %0 = spirv.GroupIAdd <Workgroup> <Reduce> %arg0 : i32
      spirv.ReturnValue %0 : i32
    }
    spirv.func @group_fadd(%arg0: f32) -> f32 "None" {
      %0 = spirv.GroupFAdd <Workgroup> <Reduce> %arg0 : f32
      spirv.ReturnValue %0 : f32
    }
    spirv.func @group_fmin(%arg0: f32) -> f32 "None" {
      %0 = spirv.GroupFMin <Workgroup> <Reduce> %arg0 : f32
      spirv.ReturnValue %0 : f32
    }
    spirv.func @group_umin(%arg0: i32) -> i32 "None" {
      %0 = spirv.GroupUMin <Workgroup> <Reduce> %arg0 : i32
      spirv.ReturnValue %0 : i32
    }
    spirv.func @group_smin(%arg0: i32) -> i32 "None" {
      %0 = spirv.GroupSMin <Workgroup> <Reduce> %arg0 : i32
      spirv.ReturnValue %0 : i32
    }
    spirv.func @group_fmax(%arg0: f32) -> f32 "None" {
      %0 = spirv.GroupFMax <Workgroup> <Reduce> %arg0 : f32
      spirv.ReturnValue %0 : f32
    }
    spirv.func @group_umax(%arg0: i32) -> i32 "None" {
      %0 = spirv.GroupUMax <Workgroup> <Reduce> %arg0 : i32
      spirv.ReturnValue %0 : i32
    }
    spirv.func @group_smax(%arg0: i32) -> i32 "None" {
      %0 = spirv.GroupSMax <Workgroup> <Reduce> %arg0 : i32
      spirv.ReturnValue %0 : i32
    }
    spirv.func @group_imul(%arg0: i32) -> i32 "None" {
      %0 = spirv.KHR.GroupIMul <Workgroup> <Reduce> %arg0 : i32
      spirv.ReturnValue %0 : i32
    }
    spirv.func @group_fmul(%arg0: f32) -> f32 "None" {
      %0 = spirv.KHR.GroupFMul <Workgroup> <Reduce> %arg0 : f32
      spirv.ReturnValue %0 : f32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.3, [Shader, Linkage, SubgroupBallotKHR, Groups, GroupNonUniformArithmetic, GroupUniformArithmeticKHR], [SPV_KHR_storage_buffer_storage_class, SPV_KHR_shader_ballot, SPV_KHR_uniform_group_instructions]>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> vector<4xi32>, sym_name = "subgroup_ballot"}> ({
    ^bb0(%arg14: i1):
      %12 = "spirv.KHR.SubgroupBallot"(%arg14) : (i1) -> vector<4xi32>
      "spirv.ReturnValue"(%12) : (vector<4xi32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, i32) -> f32, sym_name = "group_broadcast_1"}> ({
    ^bb0(%arg12: f32, %arg13: i32):
      %11 = "spirv.GroupBroadcast"(%arg12, %arg13) <{execution_scope = #spirv.scope<Workgroup>}> : (f32, i32) -> f32
      "spirv.ReturnValue"(%11) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<3xi32>) -> f32, sym_name = "group_broadcast_2"}> ({
    ^bb0(%arg10: f32, %arg11: vector<3xi32>):
      %10 = "spirv.GroupBroadcast"(%arg10, %arg11) <{execution_scope = #spirv.scope<Workgroup>}> : (f32, vector<3xi32>) -> f32
      "spirv.ReturnValue"(%10) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_iadd"}> ({
    ^bb0(%arg9: i32):
      %9 = "spirv.GroupIAdd"(%arg9) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%9) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_fadd"}> ({
    ^bb0(%arg8: f32):
      %8 = "spirv.GroupFAdd"(%arg8) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (f32) -> f32
      "spirv.ReturnValue"(%8) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_fmin"}> ({
    ^bb0(%arg7: f32):
      %7 = "spirv.GroupFMin"(%arg7) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (f32) -> f32
      "spirv.ReturnValue"(%7) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_umin"}> ({
    ^bb0(%arg6: i32):
      %6 = "spirv.GroupUMin"(%arg6) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%6) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_smin"}> ({
    ^bb0(%arg5: i32):
      %5 = "spirv.GroupSMin"(%arg5) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%5) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_fmax"}> ({
    ^bb0(%arg4: f32):
      %4 = "spirv.GroupFMax"(%arg4) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (f32) -> f32
      "spirv.ReturnValue"(%4) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_umax"}> ({
    ^bb0(%arg3: i32):
      %3 = "spirv.GroupUMax"(%arg3) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%3) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_smax"}> ({
    ^bb0(%arg2: i32):
      %2 = "spirv.GroupSMax"(%arg2) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%2) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_imul"}> ({
    ^bb0(%arg1: i32):
      %1 = "spirv.KHR.GroupIMul"(%arg1) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%1) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_fmul"}> ({
    ^bb0(%arg0: f32):
      %0 = "spirv.KHR.GroupFMul"(%arg0) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (f32) -> f32
      "spirv.ReturnValue"(%0) : (f32) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_14 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.Bitcast
//===----------------------------------------------------------------------===//

spirv.func @bitcast_float_to_integer_scalar(%arg0 : f32) "None" {
  %0 = spirv.Bitcast %arg0: f32 to i32
  spirv.Return
}

spirv.func @bitcast_float_to_integer_vector(%arg0 : vector<3xf32>) "None" {
  %0 = spirv.Bitcast %arg0: vector<3xf32> to vector<3xi32>
  spirv.Return
}

spirv.func @bitcast_vector_to_scalar(%arg0 : vector<2xf32>) "None" {
  %0 = spirv.Bitcast %arg0: vector<2xf32> to i64
  spirv.Return
}

spirv.func @bitcast_scalar_to_vector(%arg0 : f64) "None" {
  %0 = spirv.Bitcast %arg0: f64 to vector<2xi32>
  spirv.Return
}

spirv.func @bitcast_vector_to_vector(%arg0 : vector<4xf32>) "None" {
  %0 = spirv.Bitcast %arg0: vector<4xf32> to vector<2xi64>
  spirv.Return
}

spirv.func @bitcast_pointer(%arg0: !spirv.ptr<f32, Function>) "None" {
  %0 = spirv.Bitcast %arg0 : !spirv.ptr<f32, Function> to !spirv.ptr<i32, Function>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.ConvertFToS
//===----------------------------------------------------------------------===//

spirv.func @convert_float_to_signed_scalar(%arg0: f32) "None" {
  %0 = spirv.ConvertFToS %arg0: f32 to i32
  spirv.Return
}

spirv.func @convert_float_to_signed_vector(%arg0: vector<2xf32>) "None" {
    %0 = spirv.ConvertFToS %arg0: vector<2xf32> to vector<2xi32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.ConvertFToU
//===----------------------------------------------------------------------===//

spirv.func @convert_float_to_unsigned_scalar(%arg0: f32) "None" {
  %0 = spirv.ConvertFToU %arg0: f32 to i32
  spirv.Return
}

spirv.func @convert_float_to_unsigned_vector(%arg0: vector<2xf32>) "None" {
    %0 = spirv.ConvertFToU %arg0: vector<2xf32> to vector<2xi32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.ConvertSToF
//===----------------------------------------------------------------------===//

spirv.func @convert_signed_to_float_scalar(%arg0: i32) "None" {
  %0 = spirv.ConvertSToF %arg0: i32 to f32
  spirv.Return
}

spirv.func @convert_signed_to_float_vector(%arg0: vector<3xi32>) "None" {
    %0 = spirv.ConvertSToF %arg0: vector<3xi32> to vector<3xf32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.ConvertUToF
//===----------------------------------------------------------------------===//

spirv.func @convert_unsigned_to_float_scalar(%arg0: i32) "None" {
  %0 = spirv.ConvertUToF %arg0: i32 to f32
  spirv.Return
}

spirv.func @convert_unsigned_to_float_vector(%arg0: vector<3xi32>) "None" {
    %0 = spirv.ConvertUToF %arg0: vector<3xi32> to vector<3xf32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.FConvert
//===----------------------------------------------------------------------===//

spirv.func @fconvert_scalar(%arg0: f32, %arg1: f64) "None" {
  %0 = spirv.FConvert %arg0: f32 to f64

  %1 = spirv.FConvert %arg1: f64 to f32
  spirv.Return
}

spirv.func @fconvert_vector(%arg0: vector<2xf32>, %arg1: vector<2xf64>) "None" {
  %0 = spirv.FConvert %arg0: vector<2xf32> to vector<2xf64>

  %1 = spirv.FConvert %arg1: vector<2xf64> to vector<2xf32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.SConvert
//===----------------------------------------------------------------------===//

spirv.func @sconvert_scalar(%arg0: i32, %arg1: i64) "None" {
  %0 = spirv.SConvert %arg0: i32 to i64

  %1 = spirv.SConvert %arg1: i64 to i32
  spirv.Return
}

spirv.func @sconvert_vector(%arg0: vector<3xi32>, %arg1: vector<3xi64>) "None" {
  %0 = spirv.SConvert %arg0: vector<3xi32> to vector<3xi64>

  %1 = spirv.SConvert %arg1: vector<3xi64> to vector<3xi32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.UConvert
//===----------------------------------------------------------------------===//

spirv.func @uconvert_scalar(%arg0: i32, %arg1: i64) "None" {
  %0 = spirv.UConvert %arg0: i32 to i64

  %1 = spirv.UConvert %arg1: i64 to i32
  spirv.Return
}

spirv.func @uconvert_vector(%arg0: vector<3xi32>, %arg1: vector<3xi64>) "None" {
  %0 = spirv.UConvert %arg0: vector<3xi32> to vector<3xi64>

  %1 = spirv.UConvert %arg1: vector<3xi64> to vector<3xi32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.ConvertPtrToU
//===----------------------------------------------------------------------===//

spirv.func @convert_ptr_to_u(%arg0 : !spirv.ptr<i32, Generic>) "None" {
  %0 = spirv.ConvertPtrToU %arg0 : !spirv.ptr<i32, Generic> to i32
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.ConvertUToPtr
//===----------------------------------------------------------------------===//

spirv.func @convert_u_to_ptr(%arg0 : i32) "None" {
  %0 = spirv.ConvertUToPtr %arg0 : i32 to !spirv.ptr<i32, Generic>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.PtrCastToGeneric
//===----------------------------------------------------------------------===//

spirv.func @ptr_cast_to_generic(%arg0 : !spirv.ptr<f32, CrossWorkgroup>) "None" {
  %0 = spirv.PtrCastToGeneric %arg0 : !spirv.ptr<f32, CrossWorkgroup> to !spirv.ptr<f32, Generic>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GenericCastToPtr
//===----------------------------------------------------------------------===//

spirv.func @generic_cast_to_ptr(%arg0 : !spirv.ptr<vector<2xi32>, Generic>) "None" {
  %0 = spirv.GenericCastToPtr %arg0 : !spirv.ptr<vector<2xi32>, Generic> to !spirv.ptr<vector<2xi32>, CrossWorkgroup>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.GenericCastToPtrExplicit
//===----------------------------------------------------------------------===//

spirv.func @generic_cast_to_ptr_explicit(%arg0 : !spirv.ptr<vector<2xi32>, Generic>) "None" {
  %0 = spirv.GenericCastToPtrExplicit %arg0 : !spirv.ptr<vector<2xi32>, Generic> to !spirv.ptr<vector<2xi32>, CrossWorkgroup>
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @bitcast_float_to_integer_scalar(%arg0: f32) "None" {
    %0 = spirv.Bitcast %arg0 : f32 to i32
    spirv.Return
  }
  spirv.func @bitcast_float_to_integer_vector(%arg0: vector<3xf32>) "None" {
    %0 = spirv.Bitcast %arg0 : vector<3xf32> to vector<3xi32>
    spirv.Return
  }
  spirv.func @bitcast_vector_to_scalar(%arg0: vector<2xf32>) "None" {
    %0 = spirv.Bitcast %arg0 : vector<2xf32> to i64
    spirv.Return
  }
  spirv.func @bitcast_scalar_to_vector(%arg0: f64) "None" {
    %0 = spirv.Bitcast %arg0 : f64 to vector<2xi32>
    spirv.Return
  }
  spirv.func @bitcast_vector_to_vector(%arg0: vector<4xf32>) "None" {
    %0 = spirv.Bitcast %arg0 : vector<4xf32> to vector<2xi64>
    spirv.Return
  }
  spirv.func @bitcast_pointer(%arg0: !spirv.ptr<f32, Function>) "None" {
    %0 = spirv.Bitcast %arg0 : !spirv.ptr<f32, Function> to !spirv.ptr<i32, Function>
    spirv.Return
  }
  spirv.func @convert_float_to_signed_scalar(%arg0: f32) "None" {
    %0 = spirv.ConvertFToS %arg0 : f32 to i32
    spirv.Return
  }
  spirv.func @convert_float_to_signed_vector(%arg0: vector<2xf32>) "None" {
    %0 = spirv.ConvertFToS %arg0 : vector<2xf32> to vector<2xi32>
    spirv.Return
  }
  spirv.func @convert_float_to_unsigned_scalar(%arg0: f32) "None" {
    %0 = spirv.ConvertFToU %arg0 : f32 to i32
    spirv.Return
  }
  spirv.func @convert_float_to_unsigned_vector(%arg0: vector<2xf32>) "None" {
    %0 = spirv.ConvertFToU %arg0 : vector<2xf32> to vector<2xi32>
    spirv.Return
  }
  spirv.func @convert_signed_to_float_scalar(%arg0: i32) "None" {
    %0 = spirv.ConvertSToF %arg0 : i32 to f32
    spirv.Return
  }
  spirv.func @convert_signed_to_float_vector(%arg0: vector<3xi32>) "None" {
    %0 = spirv.ConvertSToF %arg0 : vector<3xi32> to vector<3xf32>
    spirv.Return
  }
  spirv.func @convert_unsigned_to_float_scalar(%arg0: i32) "None" {
    %0 = spirv.ConvertUToF %arg0 : i32 to f32
    spirv.Return
  }
  spirv.func @convert_unsigned_to_float_vector(%arg0: vector<3xi32>) "None" {
    %0 = spirv.ConvertUToF %arg0 : vector<3xi32> to vector<3xf32>
    spirv.Return
  }
  spirv.func @fconvert_scalar(%arg0: f32, %arg1: f64) "None" {
    %0 = spirv.FConvert %arg0 : f32 to f64
    %1 = spirv.FConvert %arg1 : f64 to f32
    spirv.Return
  }
  spirv.func @fconvert_vector(%arg0: vector<2xf32>, %arg1: vector<2xf64>) "None" {
    %0 = spirv.FConvert %arg0 : vector<2xf32> to vector<2xf64>
    %1 = spirv.FConvert %arg1 : vector<2xf64> to vector<2xf32>
    spirv.Return
  }
  spirv.func @sconvert_scalar(%arg0: i32, %arg1: i64) "None" {
    %0 = spirv.SConvert %arg0 : i32 to i64
    %1 = spirv.SConvert %arg1 : i64 to i32
    spirv.Return
  }
  spirv.func @sconvert_vector(%arg0: vector<3xi32>, %arg1: vector<3xi64>) "None" {
    %0 = spirv.SConvert %arg0 : vector<3xi32> to vector<3xi64>
    %1 = spirv.SConvert %arg1 : vector<3xi64> to vector<3xi32>
    spirv.Return
  }
  spirv.func @uconvert_scalar(%arg0: i32, %arg1: i64) "None" {
    %0 = spirv.UConvert %arg0 : i32 to i64
    %1 = spirv.UConvert %arg1 : i64 to i32
    spirv.Return
  }
  spirv.func @uconvert_vector(%arg0: vector<3xi32>, %arg1: vector<3xi64>) "None" {
    %0 = spirv.UConvert %arg0 : vector<3xi32> to vector<3xi64>
    %1 = spirv.UConvert %arg1 : vector<3xi64> to vector<3xi32>
    spirv.Return
  }
  spirv.func @convert_ptr_to_u(%arg0: !spirv.ptr<i32, Generic>) "None" {
    %0 = spirv.ConvertPtrToU %arg0 : !spirv.ptr<i32, Generic> to i32
    spirv.Return
  }
  spirv.func @convert_u_to_ptr(%arg0: i32) "None" {
    %0 = spirv.ConvertUToPtr %arg0 : i32 to !spirv.ptr<i32, Generic>
    spirv.Return
  }
  spirv.func @ptr_cast_to_generic(%arg0: !spirv.ptr<f32, CrossWorkgroup>) "None" {
    %0 = spirv.PtrCastToGeneric %arg0 : !spirv.ptr<f32, CrossWorkgroup> to !spirv.ptr<f32, Generic>
    spirv.Return
  }
  spirv.func @generic_cast_to_ptr(%arg0: !spirv.ptr<vector<2xi32>, Generic>) "None" {
    %0 = spirv.GenericCastToPtr %arg0 : !spirv.ptr<vector<2xi32>, Generic> to !spirv.ptr<vector<2xi32>, CrossWorkgroup>
    spirv.Return
  }
  spirv.func @generic_cast_to_ptr_explicit(%arg0: !spirv.ptr<vector<2xi32>, Generic>) "None" {
    %0 = spirv.GenericCastToPtrExplicit %arg0 : !spirv.ptr<vector<2xi32>, Generic> to !spirv.ptr<vector<2xi32>, CrossWorkgroup>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "bitcast_float_to_integer_scalar"}> ({
  ^bb0(%arg30: f32):
    %30 = "spirv.Bitcast"(%arg30) : (f32) -> i32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xf32>) -> (), sym_name = "bitcast_float_to_integer_vector"}> ({
  ^bb0(%arg29: vector<3xf32>):
    %29 = "spirv.Bitcast"(%arg29) : (vector<3xf32>) -> vector<3xi32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xf32>) -> (), sym_name = "bitcast_vector_to_scalar"}> ({
  ^bb0(%arg28: vector<2xf32>):
    %28 = "spirv.Bitcast"(%arg28) : (vector<2xf32>) -> i64
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f64) -> (), sym_name = "bitcast_scalar_to_vector"}> ({
  ^bb0(%arg27: f64):
    %27 = "spirv.Bitcast"(%arg27) : (f64) -> vector<2xi32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>) -> (), sym_name = "bitcast_vector_to_vector"}> ({
  ^bb0(%arg26: vector<4xf32>):
    %26 = "spirv.Bitcast"(%arg26) : (vector<4xf32>) -> vector<2xi64>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<f32, Function>) -> (), sym_name = "bitcast_pointer"}> ({
  ^bb0(%arg25: !spirv.ptr<f32, Function>):
    %25 = "spirv.Bitcast"(%arg25) : (!spirv.ptr<f32, Function>) -> !spirv.ptr<i32, Function>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "convert_float_to_signed_scalar"}> ({
  ^bb0(%arg24: f32):
    %24 = "spirv.ConvertFToS"(%arg24) : (f32) -> i32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xf32>) -> (), sym_name = "convert_float_to_signed_vector"}> ({
  ^bb0(%arg23: vector<2xf32>):
    %23 = "spirv.ConvertFToS"(%arg23) : (vector<2xf32>) -> vector<2xi32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "convert_float_to_unsigned_scalar"}> ({
  ^bb0(%arg22: f32):
    %22 = "spirv.ConvertFToU"(%arg22) : (f32) -> i32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xf32>) -> (), sym_name = "convert_float_to_unsigned_vector"}> ({
  ^bb0(%arg21: vector<2xf32>):
    %21 = "spirv.ConvertFToU"(%arg21) : (vector<2xf32>) -> vector<2xi32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "convert_signed_to_float_scalar"}> ({
  ^bb0(%arg20: i32):
    %20 = "spirv.ConvertSToF"(%arg20) : (i32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xi32>) -> (), sym_name = "convert_signed_to_float_vector"}> ({
  ^bb0(%arg19: vector<3xi32>):
    %19 = "spirv.ConvertSToF"(%arg19) : (vector<3xi32>) -> vector<3xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "convert_unsigned_to_float_scalar"}> ({
  ^bb0(%arg18: i32):
    %18 = "spirv.ConvertUToF"(%arg18) : (i32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xi32>) -> (), sym_name = "convert_unsigned_to_float_vector"}> ({
  ^bb0(%arg17: vector<3xi32>):
    %17 = "spirv.ConvertUToF"(%arg17) : (vector<3xi32>) -> vector<3xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f64) -> (), sym_name = "fconvert_scalar"}> ({
  ^bb0(%arg15: f32, %arg16: f64):
    %15 = "spirv.FConvert"(%arg15) : (f32) -> f64
    %16 = "spirv.FConvert"(%arg16) : (f64) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xf32>, vector<2xf64>) -> (), sym_name = "fconvert_vector"}> ({
  ^bb0(%arg13: vector<2xf32>, %arg14: vector<2xf64>):
    %13 = "spirv.FConvert"(%arg13) : (vector<2xf32>) -> vector<2xf64>
    %14 = "spirv.FConvert"(%arg14) : (vector<2xf64>) -> vector<2xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, i64) -> (), sym_name = "sconvert_scalar"}> ({
  ^bb0(%arg11: i32, %arg12: i64):
    %11 = "spirv.SConvert"(%arg11) : (i32) -> i64
    %12 = "spirv.SConvert"(%arg12) : (i64) -> i32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xi32>, vector<3xi64>) -> (), sym_name = "sconvert_vector"}> ({
  ^bb0(%arg9: vector<3xi32>, %arg10: vector<3xi64>):
    %9 = "spirv.SConvert"(%arg9) : (vector<3xi32>) -> vector<3xi64>
    %10 = "spirv.SConvert"(%arg10) : (vector<3xi64>) -> vector<3xi32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, i64) -> (), sym_name = "uconvert_scalar"}> ({
  ^bb0(%arg7: i32, %arg8: i64):
    %7 = "spirv.UConvert"(%arg7) : (i32) -> i64
    %8 = "spirv.UConvert"(%arg8) : (i64) -> i32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xi32>, vector<3xi64>) -> (), sym_name = "uconvert_vector"}> ({
  ^bb0(%arg5: vector<3xi32>, %arg6: vector<3xi64>):
    %5 = "spirv.UConvert"(%arg5) : (vector<3xi32>) -> vector<3xi64>
    %6 = "spirv.UConvert"(%arg6) : (vector<3xi64>) -> vector<3xi32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<i32, Generic>) -> (), sym_name = "convert_ptr_to_u"}> ({
  ^bb0(%arg4: !spirv.ptr<i32, Generic>):
    %4 = "spirv.ConvertPtrToU"(%arg4) : (!spirv.ptr<i32, Generic>) -> i32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "convert_u_to_ptr"}> ({
  ^bb0(%arg3: i32):
    %3 = "spirv.ConvertUToPtr"(%arg3) : (i32) -> !spirv.ptr<i32, Generic>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<f32, CrossWorkgroup>) -> (), sym_name = "ptr_cast_to_generic"}> ({
  ^bb0(%arg2: !spirv.ptr<f32, CrossWorkgroup>):
    %2 = "spirv.PtrCastToGeneric"(%arg2) : (!spirv.ptr<f32, CrossWorkgroup>) -> !spirv.ptr<f32, Generic>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<vector<2xi32>, Generic>) -> (), sym_name = "generic_cast_to_ptr"}> ({
  ^bb0(%arg1: !spirv.ptr<vector<2xi32>, Generic>):
    %1 = "spirv.GenericCastToPtr"(%arg1) : (!spirv.ptr<vector<2xi32>, Generic>) -> !spirv.ptr<vector<2xi32>, CrossWorkgroup>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<vector<2xi32>, Generic>) -> (), sym_name = "generic_cast_to_ptr_explicit"}> ({
  ^bb0(%arg0: !spirv.ptr<vector<2xi32>, Generic>):
    %0 = "spirv.GenericCastToPtrExplicit"(%arg0) : (!spirv.ptr<vector<2xi32>, Generic>) -> !spirv.ptr<vector<2xi32>, CrossWorkgroup>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_15 {
            input: r#"//===----------------------------------------------------------------------===//
// Standard ops that can be used CooperativeMatrix types
//===----------------------------------------------------------------------===//

!matA_i32 = !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>
!matB_i32 = !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>

!matA_f32 = !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>
!matB_f32 = !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>

// These tests are kept in the same order as the list of compatible ops in the
// SPV_KHR_cooperative_matrix extension spec.

spirv.func @snegate(%a: !matA_i32, %b: !matB_i32) "None" {
  %p = spirv.SNegate %a : !matA_i32
  %q = spirv.SNegate %b : !matB_i32
  spirv.Return
}

spirv.func @fnegate(%a: !matA_f32, %b: !matB_f32) "None" {
  %p = spirv.FNegate %a : !matA_f32
  %q = spirv.FNegate %b : !matB_f32
  spirv.Return
}

spirv.func @iadd(%a: !matA_i32, %b: !matB_i32) "None" {
  %p = spirv.IAdd %a, %a : !matA_i32
  %q = spirv.IAdd %b, %b : !matB_i32
  spirv.Return
}

spirv.func @fadd(%a: !matA_f32, %b: !matB_f32) "None" {
  %p = spirv.FAdd %a, %a : !matA_f32
  %q = spirv.FAdd %b, %b : !matB_f32
  spirv.Return
}

spirv.func @isub(%a: !matA_i32, %b: !matB_i32) "None" {
  %p = spirv.ISub %a, %a : !matA_i32
  %q = spirv.ISub %b, %b : !matB_i32
  spirv.Return
}

spirv.func @fsub(%a: !matA_f32, %b: !matB_f32) "None" {
  %p = spirv.FSub %a, %a : !matA_f32
  %q = spirv.FSub %b, %b : !matB_f32
  spirv.Return
}

spirv.func @fmul(%a: !matA_f32, %b: !matB_f32) "None" {
  %p = spirv.FMul %a, %a : !matA_f32
  %q = spirv.FMul %b, %b : !matB_f32
  spirv.Return
}

spirv.func @imul(%a: !matA_i32, %b: !matB_i32) "None" {
  %p = spirv.IMul %a, %a : !matA_i32
  %q = spirv.IMul %b, %b : !matB_i32
  spirv.Return
}

spirv.func @fdiv(%a: !matA_f32, %b: !matB_f32) "None" {
  %p = spirv.FDiv %a, %a : !matA_f32
  %q = spirv.FDiv %b, %b : !matB_f32
  spirv.Return
}

spirv.func @sdiv(%a: !matA_i32, %b: !matB_i32) "None" {
  %p = spirv.SDiv %a, %a : !matA_i32
  %q = spirv.SDiv %b, %b : !matB_i32
  spirv.Return
}

spirv.func @udiv(%a: !matA_i32, %b: !matB_i32) "None" {
  %p = spirv.UDiv %a, %a : !matA_i32
  %q = spirv.UDiv %b, %b : !matB_i32
  spirv.Return
}

spirv.func @matrix_times_scalar(%a: !matA_f32, %b: f32) "None" {
  %p = spirv.MatrixTimesScalar %a, %b : !matA_f32, f32
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @snegate(%arg0: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, %arg1: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) "None" {
    %0 = spirv.SNegate %arg0 : !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>
    %1 = spirv.SNegate %arg1 : !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>
    spirv.Return
  }
  spirv.func @fnegate(%arg0: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, %arg1: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>) "None" {
    %0 = spirv.FNegate %arg0 : !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>
    %1 = spirv.FNegate %arg1 : !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>
    spirv.Return
  }
  spirv.func @iadd(%arg0: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, %arg1: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) "None" {
    %0 = spirv.IAdd %arg0, %arg0 : !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>
    %1 = spirv.IAdd %arg1, %arg1 : !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>
    spirv.Return
  }
  spirv.func @fadd(%arg0: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, %arg1: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>) "None" {
    %0 = spirv.FAdd %arg0, %arg0 : !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>
    %1 = spirv.FAdd %arg1, %arg1 : !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>
    spirv.Return
  }
  spirv.func @isub(%arg0: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, %arg1: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) "None" {
    %0 = spirv.ISub %arg0, %arg0 : !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>
    %1 = spirv.ISub %arg1, %arg1 : !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>
    spirv.Return
  }
  spirv.func @fsub(%arg0: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, %arg1: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>) "None" {
    %0 = spirv.FSub %arg0, %arg0 : !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>
    %1 = spirv.FSub %arg1, %arg1 : !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>
    spirv.Return
  }
  spirv.func @fmul(%arg0: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, %arg1: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>) "None" {
    %0 = spirv.FMul %arg0, %arg0 : !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>
    %1 = spirv.FMul %arg1, %arg1 : !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>
    spirv.Return
  }
  spirv.func @imul(%arg0: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, %arg1: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) "None" {
    %0 = spirv.IMul %arg0, %arg0 : !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>
    %1 = spirv.IMul %arg1, %arg1 : !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>
    spirv.Return
  }
  spirv.func @fdiv(%arg0: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, %arg1: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>) "None" {
    %0 = spirv.FDiv %arg0, %arg0 : !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>
    %1 = spirv.FDiv %arg1, %arg1 : !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>
    spirv.Return
  }
  spirv.func @sdiv(%arg0: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, %arg1: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) "None" {
    %0 = spirv.SDiv %arg0, %arg0 : !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>
    %1 = spirv.SDiv %arg1, %arg1 : !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>
    spirv.Return
  }
  spirv.func @udiv(%arg0: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, %arg1: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) "None" {
    %0 = spirv.UDiv %arg0, %arg0 : !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>
    %1 = spirv.UDiv %arg1, %arg1 : !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>
    spirv.Return
  }
  spirv.func @matrix_times_scalar(%arg0: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, %arg1: f32) "None" {
    %0 = spirv.MatrixTimesScalar %arg0, %arg1 : !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, f32
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) -> (), sym_name = "snegate"}> ({
  ^bb0(%arg22: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, %arg23: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>):
    %21 = "spirv.SNegate"(%arg22) : (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>) -> !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>
    %22 = "spirv.SNegate"(%arg23) : (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) -> !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>) -> (), sym_name = "fnegate"}> ({
  ^bb0(%arg20: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, %arg21: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>):
    %19 = "spirv.FNegate"(%arg20) : (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>) -> !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>
    %20 = "spirv.FNegate"(%arg21) : (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>) -> !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) -> (), sym_name = "iadd"}> ({
  ^bb0(%arg18: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, %arg19: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>):
    %17 = "spirv.IAdd"(%arg18, %arg18) : (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>) -> !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>
    %18 = "spirv.IAdd"(%arg19, %arg19) : (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>, !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) -> !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>) -> (), sym_name = "fadd"}> ({
  ^bb0(%arg16: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, %arg17: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>):
    %15 = "spirv.FAdd"(%arg16, %arg16) : (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>) -> !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>
    %16 = "spirv.FAdd"(%arg17, %arg17) : (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>, !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>) -> !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) -> (), sym_name = "isub"}> ({
  ^bb0(%arg14: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, %arg15: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>):
    %13 = "spirv.ISub"(%arg14, %arg14) : (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>) -> !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>
    %14 = "spirv.ISub"(%arg15, %arg15) : (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>, !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) -> !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>) -> (), sym_name = "fsub"}> ({
  ^bb0(%arg12: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, %arg13: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>):
    %11 = "spirv.FSub"(%arg12, %arg12) : (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>) -> !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>
    %12 = "spirv.FSub"(%arg13, %arg13) : (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>, !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>) -> !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>) -> (), sym_name = "fmul"}> ({
  ^bb0(%arg10: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, %arg11: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>):
    %9 = "spirv.FMul"(%arg10, %arg10) : (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>) -> !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>
    %10 = "spirv.FMul"(%arg11, %arg11) : (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>, !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>) -> !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) -> (), sym_name = "imul"}> ({
  ^bb0(%arg8: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, %arg9: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>):
    %7 = "spirv.IMul"(%arg8, %arg8) : (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>) -> !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>
    %8 = "spirv.IMul"(%arg9, %arg9) : (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>, !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) -> !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>) -> (), sym_name = "fdiv"}> ({
  ^bb0(%arg6: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, %arg7: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>):
    %5 = "spirv.FDiv"(%arg6, %arg6) : (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>) -> !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>
    %6 = "spirv.FDiv"(%arg7, %arg7) : (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>, !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>) -> !spirv.coopmatrix<2x2xf32, Subgroup, MatrixB>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) -> (), sym_name = "sdiv"}> ({
  ^bb0(%arg4: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, %arg5: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>):
    %3 = "spirv.SDiv"(%arg4, %arg4) : (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>) -> !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>
    %4 = "spirv.SDiv"(%arg5, %arg5) : (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>, !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) -> !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) -> (), sym_name = "udiv"}> ({
  ^bb0(%arg2: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, %arg3: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>):
    %1 = "spirv.UDiv"(%arg2, %arg2) : (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>) -> !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>
    %2 = "spirv.UDiv"(%arg3, %arg3) : (!spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>, !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>) -> !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, f32) -> (), sym_name = "matrix_times_scalar"}> ({
  ^bb0(%arg0: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, %arg1: f32):
    %0 = "spirv.MatrixTimesScalar"(%arg0, %arg1) : (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, f32) -> !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_16 {
            input: r#"//===----------------------------------------------------------------------===//
// Version
//===----------------------------------------------------------------------===//

// Test deducing minimal version.
// spirv.IAdd is available from v1.0.

spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.5, [Shader], []>, #spirv.resource_limits<>>
} {
  spirv.func @iadd(%val : i32) -> i32 "None" {
    %0 = spirv.IAdd %val, %val: i32
    spirv.ReturnValue %0: i32
  }
}

// Test deducing minimal version.
// spirv.GroupNonUniformBallot is available since v1.3.

spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.5, [Shader, GroupNonUniformBallot], []>, #spirv.resource_limits<>>
} {
  spirv.func @group_non_uniform_ballot(%predicate : i1) -> vector<4xi32> "None" {
    %0 = spirv.GroupNonUniformBallot <Workgroup> %predicate : vector<4xi32>
    spirv.ReturnValue %0: vector<4xi32>
  }
}

spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.6, [Shader], []>, #spirv.resource_limits<>>
} {
  spirv.func @select_with_scalar_condition(%predicate : i1, %a: vector<2xf32>, %b: vector<2xf32>) -> vector<2xf32> "None" {
    %0 = spirv.Select %predicate, %a, %b : i1, vector<2xf32>
    spirv.ReturnValue %0: vector<2xf32>
  }
}

//===----------------------------------------------------------------------===//
// Capability
//===----------------------------------------------------------------------===//

// Test minimal capabilities.

spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.0, [Shader, Float16, Float64, Int16, Int64, VariablePointers], []>, #spirv.resource_limits<>>
} {
  spirv.func @iadd(%val : i32) -> i32 "None" {
    %0 = spirv.IAdd %val, %val: i32
    spirv.ReturnValue %0: i32
  }
}

// Test Physical Storage Buffers are deduced correctly.

spirv.module PhysicalStorageBuffer64 GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.0, [PhysicalStorageBufferAddresses], [SPV_EXT_physical_storage_buffer]>, #spirv.resource_limits<>>
} {
  spirv.func @physical_ptr(%val : !spirv.ptr<f32, PhysicalStorageBuffer> { spirv.decoration = #spirv.decoration<Aliased> }) "None" {
    spirv.Return
  }
}

// Test deducing implied capability.
// AtomicStorage implies Shader.

spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.0, [AtomicStorage], []>, #spirv.resource_limits<>>
} {
  spirv.func @iadd(%val : i32) -> i32 "None" {
    %0 = spirv.IAdd %val, %val: i32
    spirv.ReturnValue %0: i32
  }
}

// Test selecting the capability available in the target environment.
// spirv.GroupNonUniform op itself can be enabled via any of
// * GroupNonUniformArithmetic
// * GroupNonUniformClustered
// * GroupNonUniformPartitionedNV
// Its 'Reduce' group operation can be enabled via any of
// * Kernel
// * GroupNonUniformArithmetic
// * GroupNonUniformBallot

spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.3, [Shader, GroupNonUniformArithmetic], []>, #spirv.resource_limits<>>
} {
  spirv.func @group_non_uniform_iadd(%val : i32) -> i32 "None" {
    %0 = spirv.GroupNonUniformIAdd <Subgroup> <Reduce> %val : i32 -> i32
    spirv.ReturnValue %0: i32
  }
}

spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.3, [Shader, GroupNonUniformClustered, GroupNonUniformBallot], []>, #spirv.resource_limits<>>
} {
  spirv.func @group_non_uniform_iadd(%val : i32) -> i32 "None" {
    %0 = spirv.GroupNonUniformIAdd <Subgroup> <Reduce> %val : i32 -> i32
    spirv.ReturnValue %0: i32
  }
}

// Test type required capabilities

// Using 8-bit integers in non-interface storage class requires Int8.
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.3, [Shader, Int8], []>, #spirv.resource_limits<>>
} {
  spirv.func @iadd_function(%val : i8) -> i8 "None" {
    %0 = spirv.IAdd %val, %val : i8
    spirv.ReturnValue %0: i8
  }
}

// Using 16-bit floats in non-interface storage class requires Float16.
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.3, [Shader, Float16], []>, #spirv.resource_limits<>>
} {
  spirv.func @fadd_function(%val : f16) -> f16 "None" {
    %0 = spirv.FAdd %val, %val : f16
    spirv.ReturnValue %0: f16
  }
}

// Using 16-element vectors requires Vector16.
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.3, [Shader, Vector16], []>, #spirv.resource_limits<>>
} {
  spirv.func @iadd_v16_function(%val : vector<16xi32>) -> vector<16xi32> "None" {
    %0 = spirv.IAdd %val, %val : vector<16xi32>
    spirv.ReturnValue %0: vector<16xi32>
  }
}

//===----------------------------------------------------------------------===//
// Extension
//===----------------------------------------------------------------------===//

// Test deducing minimal extensions.
// spirv.KHR.SubgroupBallot requires the SPV_KHR_shader_ballot extension.

spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.0, [Shader, SubgroupBallotKHR],
             [SPV_KHR_shader_ballot, SPV_KHR_shader_clock, SPV_KHR_variable_pointers]>, #spirv.resource_limits<>>
} {
  spirv.func @subgroup_ballot(%predicate : i1) -> vector<4xi32> "None" {
    %0 = spirv.KHR.SubgroupBallot %predicate: vector<4xi32>
    spirv.ReturnValue %0: vector<4xi32>
  }
}

// Test deducing implied extension.
// Vulkan memory model requires SPV_KHR_vulkan_memory_model, which is enabled
// implicitly by v1.5.

spirv.module Logical Vulkan attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.5, [Shader, VulkanMemoryModel], []>, #spirv.resource_limits<>>
} {
  spirv.func @iadd(%val : i32) -> i32 "None" {
    %0 = spirv.IAdd %val, %val: i32
    spirv.ReturnValue %0: i32
  }
}

// Test type required extensions

// Using 8-bit integers in interface storage class requires additional
// extensions and capabilities.
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.3, [Shader, StorageBuffer16BitAccess, Int16], []>, #spirv.resource_limits<>>
} {
  spirv.func @iadd_storage_buffer(%ptr : !spirv.ptr<i16, StorageBuffer>) -> i16 "None" {
    %0 = spirv.Load "StorageBuffer" %ptr : i16
    %1 = spirv.IAdd %0, %0 : i16
    spirv.ReturnValue %1: i16
  }
}

// Complicated nested types
// * Buffer requires ImageBuffer or SampledBuffer.
// * Rg32f requires StorageImageExtendedFormats.
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.5, [Shader, UniformAndStorageBuffer8BitAccess, StorageBuffer16BitAccess, StorageUniform16, Int16, Int64, ImageBuffer, StorageImageExtendedFormats], []>,
    #spirv.resource_limits<>>
} {
  spirv.GlobalVariable @data : !spirv.ptr<!spirv.struct<(i8 [0], f16 [2], i64 [4])>, Uniform>
  spirv.GlobalVariable @img  : !spirv.ptr<!spirv.image<f32, Buffer, NoDepth, NonArrayed, SingleSampled, SamplerUnknown, Rg32f>, UniformConstant>
}

// Using bfloat16 requires BFloat16TypeKHR capability and SPV_KHR_bfloat16 extension.
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.0, [Shader, StorageBuffer16BitAccess, BFloat16TypeKHR], [SPV_KHR_bfloat16, SPV_KHR_16bit_storage, SPV_KHR_storage_buffer_storage_class]>,
    #spirv.resource_limits<>
  >
} {
  spirv.func @load_bf16(%ptr : !spirv.ptr<bf16, StorageBuffer>) -> bf16 "None" {
    %val = spirv.Load "StorageBuffer" %ptr : bf16
    spirv.ReturnValue %val : bf16
  }
}

// Cooperative matrix with bf16 component type
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.6, [Shader, CooperativeMatrixKHR, BFloat16TypeKHR, BFloat16CooperativeMatrixKHR], [SPV_KHR_cooperative_matrix, SPV_KHR_bfloat16]>,
    #spirv.resource_limits<>
  >
} {
  spirv.func @bf16_coopmatrix(%arg0: !spirv.coopmatrix<4x4xbf16, Subgroup, MatrixA>) -> !spirv.coopmatrix<4x4xbf16, Subgroup, MatrixA> "None" {
    spirv.ReturnValue %arg0 : !spirv.coopmatrix<4x4xbf16, Subgroup, MatrixA>
  }
}

// Cooperative matrix with f8E4M3FN component type
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.6, [Shader, CooperativeMatrixKHR, Float8EXT, Float8CooperativeMatrixEXT], [SPV_KHR_cooperative_matrix, SPV_EXT_float8]>,
    #spirv.resource_limits<>
  >
} {
  spirv.func @f8_coopmatrix(%arg0: !spirv.coopmatrix<4x4xf8E4M3FN, Subgroup, MatrixA>) -> !spirv.coopmatrix<4x4xf8E4M3FN, Subgroup, MatrixA> "None" {
    spirv.ReturnValue %arg0 : !spirv.coopmatrix<4x4xf8E4M3FN, Subgroup, MatrixA>
  }
}

// Cooperative matrix with f8E5M2 component type
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.6, [Shader, CooperativeMatrixKHR, Float8EXT, Float8CooperativeMatrixEXT], [SPV_KHR_cooperative_matrix, SPV_EXT_float8]>,
    #spirv.resource_limits<>
  >
} {
  spirv.func @f8_coopmatrix(%arg0: !spirv.coopmatrix<4x4xf8E5M2, Subgroup, MatrixA>) -> !spirv.coopmatrix<4x4xf8E5M2, Subgroup, MatrixA> "None" {
    spirv.ReturnValue %arg0 : !spirv.coopmatrix<4x4xf8E5M2, Subgroup, MatrixA>
  }
}

spirv.module Logical Vulkan attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.5, [VulkanMemoryModel, GraphARM, TensorsARM, Float16], [SPV_ARM_tensors, SPV_ARM_graph]>,
    #spirv.resource_limits<>>
} {
  spirv.ARM.Graph @argmax(%arg0: !spirv.arm.tensor<14x19xi8>, %arg1 : !spirv.arm.tensor<1xf16>) -> !spirv.arm.tensor<14x19xi8> {
      spirv.ARM.GraphOutputs %arg0 : !spirv.arm.tensor<14x19xi8>
  }
}

// Check that `bind(set, binding)` on spirv.GlobalVariable deduces the Shader
// capability (DescriptorSet and Binding decorations require Shader per the spec).
spirv.module Logical Vulkan attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.5, [Shader, VulkanMemoryModel], [SPV_KHR_vulkan_memory_model]>,
    #spirv.resource_limits<>>
} {
  spirv.GlobalVariable @var bind(0, 0) : !spirv.ptr<!spirv.struct<(i32 [0])>, UniformConstant>
}

// Check that extension and capability queries handle recursive types.
spirv.module Physical64 GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.6, [Shader, Addresses], [SPV_KHR_storage_buffer_storage_class]>,
    #spirv.resource_limits<>>
} {
  spirv.GlobalVariable @recursive:
    !spirv.ptr<!spirv.struct<rec, (!spirv.ptr<!spirv.struct<rec>, StorageBuffer>)>, StorageBuffer>
}

//===----------------------------------------------------------------------===//
// Image type capabilities
//===----------------------------------------------------------------------===//

// 2D + MultiSampled + NoSampler requires StorageImageMultisample.
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.5, [Shader, StorageImageMultisample], []>,
    #spirv.resource_limits<>>
} {
  spirv.GlobalVariable @img_2d_ms_storage bind(0, 0) :
    !spirv.ptr<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, MultiSampled, NoSampler, Unknown>, UniformConstant>
}

// 2D + MultiSampled + Arrayed + NoSampler requires both StorageImageMultisample
// and ImageMSArray.
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.5, [Shader, StorageImageMultisample, ImageMSArray], []>,
    #spirv.resource_limits<>>
} {
  spirv.GlobalVariable @img_2d_ms_arrayed_storage bind(0, 0) :
    !spirv.ptr<!spirv.image<f32, Dim2D, NoDepth, Arrayed, MultiSampled, NoSampler, Unknown>, UniformConstant>
}

// 2D + SingleSampled does not request multisample-related caps.
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.5, [Shader], []>,
    #spirv.resource_limits<>>
} {
  spirv.GlobalVariable @img_2d_storage bind(0, 0) :
    !spirv.ptr<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>, UniformConstant>
}

// Cube without Arrayed requires Shader but not ImageCubeArray.
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.5, [Shader], []>,
    #spirv.resource_limits<>>
} {
  spirv.GlobalVariable @img_cube bind(0, 0) :
    !spirv.ptr<!spirv.image<f32, Cube, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, UniformConstant>
}

// Cube + Arrayed requires ImageCubeArray (which transitively implies
// SampledCubeArray).
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.5, [Shader, ImageCubeArray], []>,
    #spirv.resource_limits<>>
} {
  spirv.GlobalVariable @img_cube_arrayed bind(0, 0) :
    !spirv.ptr<!spirv.image<f32, Cube, NoDepth, Arrayed, SingleSampled, NeedSampler, Unknown>, UniformConstant>
}

// 1D + NoSampler requires Image1D directly (and pulls in Sampled1D as an
// implied capability, but the target_env need not list Sampled1D).
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.5, [Shader, Image1D], []>,
    #spirv.resource_limits<>>
} {
  spirv.GlobalVariable @img_1d_storage bind(0, 0) :
    !spirv.ptr<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>, UniformConstant>
}

// 1D + NeedSampler requires Sampled1D.
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.5, [Shader, Sampled1D], []>,
    #spirv.resource_limits<>>
} {
  spirv.GlobalVariable @img_1d_sampled bind(0, 0) :
    !spirv.ptr<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, UniformConstant>
}

// Buffer + NoSampler requires ImageBuffer (which transitively implies
// SampledBuffer).
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.5, [Shader, ImageBuffer], []>,
    #spirv.resource_limits<>>
} {
  spirv.GlobalVariable @img_buffer_storage bind(0, 0) :
    !spirv.ptr<!spirv.image<f32, Buffer, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>, UniformConstant>
}

// 64-bit integer sampled type requires Int64ImageEXT and the
// SPV_EXT_shader_image_int64 extension.
spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.5, [Shader, Int64, Int64ImageEXT], [SPV_EXT_shader_image_int64]>,
    #spirv.resource_limits<>>
} {
  spirv.GlobalVariable @img_2d_i64 bind(0, 0) :
    !spirv.ptr<!spirv.image<i64, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>, UniformConstant>
}

spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.5, [Shader, Linkage], [SPV_KHR_linkonce_odr]>,
    #spirv.resource_limits<>>
} {
  spirv.func @linkonce_odr_fn() "None" attributes {
    linkage_attributes = #spirv.linkage_attributes<
      linkage_name = "linkonce_odr_fn",
      linkage_type = <LinkOnceODR>>
  } {
    spirv.Return
  }
}

spirv.module Logical GLSL450 attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.5, [Shader, WeakLinkageAMD], [SPV_AMD_weak_linkage]>,
    #spirv.resource_limits<>>
} {
  spirv.GlobalVariable @weak_var {
    linkage_attributes = #spirv.linkage_attributes<
      linkage_name = "weak_var",
      linkage_type = <Weak>>
  } : !spirv.ptr<i32, Private>
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader], []>, #spirv.resource_limits<>>} {
    spirv.func @iadd(%arg0: i32) -> i32 "None" {
      %0 = spirv.IAdd %arg0, %arg0 : i32
      spirv.ReturnValue %0 : i32
    }
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, GroupNonUniformBallot], []>, #spirv.resource_limits<>>} {
    spirv.func @group_non_uniform_ballot(%arg0: i1) -> vector<4xi32> "None" {
      %0 = spirv.GroupNonUniformBallot <Workgroup> %arg0 : vector<4xi32>
      spirv.ReturnValue %0 : vector<4xi32>
    }
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.6, [Shader], []>, #spirv.resource_limits<>>} {
    spirv.func @select_with_scalar_condition(%arg0: i1, %arg1: vector<2xf32>, %arg2: vector<2xf32>) -> vector<2xf32> "None" {
      %0 = spirv.Select %arg0, %arg1, %arg2 : i1, vector<2xf32>
      spirv.ReturnValue %0 : vector<2xf32>
    }
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Float16, Float64, Int16, Int64, VariablePointers], []>, #spirv.resource_limits<>>} {
    spirv.func @iadd(%arg0: i32) -> i32 "None" {
      %0 = spirv.IAdd %arg0, %arg0 : i32
      spirv.ReturnValue %0 : i32
    }
  }
  spirv.module PhysicalStorageBuffer64 GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [PhysicalStorageBufferAddresses], [SPV_EXT_physical_storage_buffer]>, #spirv.resource_limits<>>} {
    spirv.func @physical_ptr(%arg0: !spirv.ptr<f32, PhysicalStorageBuffer> {spirv.decoration = #spirv.decoration<Aliased>}) "None" {
      spirv.Return
    }
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [AtomicStorage], []>, #spirv.resource_limits<>>} {
    spirv.func @iadd(%arg0: i32) -> i32 "None" {
      %0 = spirv.IAdd %arg0, %arg0 : i32
      spirv.ReturnValue %0 : i32
    }
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformArithmetic], []>, #spirv.resource_limits<>>} {
    spirv.func @group_non_uniform_iadd(%arg0: i32) -> i32 "None" {
      %0 = spirv.GroupNonUniformIAdd <Subgroup> <Reduce> %arg0 : i32 -> i32
      spirv.ReturnValue %0 : i32
    }
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformClustered, GroupNonUniformBallot], []>, #spirv.resource_limits<>>} {
    spirv.func @group_non_uniform_iadd(%arg0: i32) -> i32 "None" {
      %0 = spirv.GroupNonUniformIAdd <Subgroup> <Reduce> %arg0 : i32 -> i32
      spirv.ReturnValue %0 : i32
    }
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, Int8], []>, #spirv.resource_limits<>>} {
    spirv.func @iadd_function(%arg0: i8) -> i8 "None" {
      %0 = spirv.IAdd %arg0, %arg0 : i8
      spirv.ReturnValue %0 : i8
    }
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, Float16], []>, #spirv.resource_limits<>>} {
    spirv.func @fadd_function(%arg0: f16) -> f16 "None" {
      %0 = spirv.FAdd %arg0, %arg0 : f16
      spirv.ReturnValue %0 : f16
    }
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, Vector16], []>, #spirv.resource_limits<>>} {
    spirv.func @iadd_v16_function(%arg0: vector<16xi32>) -> vector<16xi32> "None" {
      %0 = spirv.IAdd %arg0, %arg0 : vector<16xi32>
      spirv.ReturnValue %0 : vector<16xi32>
    }
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, SubgroupBallotKHR], [SPV_KHR_shader_ballot, SPV_KHR_shader_clock, SPV_KHR_variable_pointers]>, #spirv.resource_limits<>>} {
    spirv.func @subgroup_ballot(%arg0: i1) -> vector<4xi32> "None" {
      %0 = spirv.KHR.SubgroupBallot %arg0 : vector<4xi32>
      spirv.ReturnValue %0 : vector<4xi32>
    }
  }
  spirv.module Logical Vulkan attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, VulkanMemoryModel], []>, #spirv.resource_limits<>>} {
    spirv.func @iadd(%arg0: i32) -> i32 "None" {
      %0 = spirv.IAdd %arg0, %arg0 : i32
      spirv.ReturnValue %0 : i32
    }
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, StorageBuffer16BitAccess, Int16], []>, #spirv.resource_limits<>>} {
    spirv.func @iadd_storage_buffer(%arg0: !spirv.ptr<i16, StorageBuffer>) -> i16 "None" {
      %0 = spirv.Load "StorageBuffer" %arg0 : i16
      %1 = spirv.IAdd %0, %0 : i16
      spirv.ReturnValue %1 : i16
    }
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, UniformAndStorageBuffer8BitAccess, StorageBuffer16BitAccess, StorageUniform16, Int16, Int64, ImageBuffer, StorageImageExtendedFormats], []>, #spirv.resource_limits<>>} {
    spirv.GlobalVariable @data : !spirv.ptr<!spirv.struct<(i8 [0], f16 [2], i64 [4])>, Uniform>
    spirv.GlobalVariable @img : !spirv.ptr<!spirv.image<f32, Buffer, NoDepth, NonArrayed, SingleSampled, SamplerUnknown, Rg32f>, UniformConstant>
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, StorageBuffer16BitAccess, BFloat16TypeKHR], [SPV_KHR_bfloat16, SPV_KHR_16bit_storage, SPV_KHR_storage_buffer_storage_class]>, #spirv.resource_limits<>>} {
    spirv.func @load_bf16(%arg0: !spirv.ptr<bf16, StorageBuffer>) -> bf16 "None" {
      %0 = spirv.Load "StorageBuffer" %arg0 : bf16
      spirv.ReturnValue %0 : bf16
    }
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.6, [Shader, CooperativeMatrixKHR, BFloat16TypeKHR, BFloat16CooperativeMatrixKHR], [SPV_KHR_cooperative_matrix, SPV_KHR_bfloat16]>, #spirv.resource_limits<>>} {
    spirv.func @bf16_coopmatrix(%arg0: !spirv.coopmatrix<4x4xbf16, Subgroup, MatrixA>) -> !spirv.coopmatrix<4x4xbf16, Subgroup, MatrixA> "None" {
      spirv.ReturnValue %arg0 : !spirv.coopmatrix<4x4xbf16, Subgroup, MatrixA>
    }
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.6, [Shader, CooperativeMatrixKHR, Float8EXT, Float8CooperativeMatrixEXT], [SPV_KHR_cooperative_matrix, SPV_EXT_float8]>, #spirv.resource_limits<>>} {
    spirv.func @f8_coopmatrix(%arg0: !spirv.coopmatrix<4x4xf8E4M3FN, Subgroup, MatrixA>) -> !spirv.coopmatrix<4x4xf8E4M3FN, Subgroup, MatrixA> "None" {
      spirv.ReturnValue %arg0 : !spirv.coopmatrix<4x4xf8E4M3FN, Subgroup, MatrixA>
    }
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.6, [Shader, CooperativeMatrixKHR, Float8EXT, Float8CooperativeMatrixEXT], [SPV_KHR_cooperative_matrix, SPV_EXT_float8]>, #spirv.resource_limits<>>} {
    spirv.func @f8_coopmatrix(%arg0: !spirv.coopmatrix<4x4xf8E5M2, Subgroup, MatrixA>) -> !spirv.coopmatrix<4x4xf8E5M2, Subgroup, MatrixA> "None" {
      spirv.ReturnValue %arg0 : !spirv.coopmatrix<4x4xf8E5M2, Subgroup, MatrixA>
    }
  }
  spirv.module Logical Vulkan attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [VulkanMemoryModel, GraphARM, TensorsARM, Float16], [SPV_ARM_tensors, SPV_ARM_graph]>, #spirv.resource_limits<>>} {
    spirv.ARM.Graph @argmax(%arg0: !spirv.arm.tensor<14x19xi8>, %arg1: !spirv.arm.tensor<1xf16>) -> !spirv.arm.tensor<14x19xi8> {
      spirv.ARM.GraphOutputs %arg0 : !spirv.arm.tensor<14x19xi8>
    }
  }
  spirv.module Logical Vulkan attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, VulkanMemoryModel], [SPV_KHR_vulkan_memory_model]>, #spirv.resource_limits<>>} {
    spirv.GlobalVariable @var bind(0, 0) : !spirv.ptr<!spirv.struct<(i32 [0])>, UniformConstant>
  }
  spirv.module Physical64 GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.6, [Shader, Addresses], [SPV_KHR_storage_buffer_storage_class]>, #spirv.resource_limits<>>} {
    spirv.GlobalVariable @recursive : !spirv.ptr<!spirv.struct<rec, (!spirv.ptr<!spirv.struct<rec>, StorageBuffer>)>, StorageBuffer>
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, StorageImageMultisample], []>, #spirv.resource_limits<>>} {
    spirv.GlobalVariable @img_2d_ms_storage bind(0, 0) : !spirv.ptr<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, MultiSampled, NoSampler, Unknown>, UniformConstant>
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, StorageImageMultisample, ImageMSArray], []>, #spirv.resource_limits<>>} {
    spirv.GlobalVariable @img_2d_ms_arrayed_storage bind(0, 0) : !spirv.ptr<!spirv.image<f32, Dim2D, NoDepth, Arrayed, MultiSampled, NoSampler, Unknown>, UniformConstant>
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader], []>, #spirv.resource_limits<>>} {
    spirv.GlobalVariable @img_2d_storage bind(0, 0) : !spirv.ptr<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>, UniformConstant>
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader], []>, #spirv.resource_limits<>>} {
    spirv.GlobalVariable @img_cube bind(0, 0) : !spirv.ptr<!spirv.image<f32, Cube, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, UniformConstant>
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, ImageCubeArray], []>, #spirv.resource_limits<>>} {
    spirv.GlobalVariable @img_cube_arrayed bind(0, 0) : !spirv.ptr<!spirv.image<f32, Cube, NoDepth, Arrayed, SingleSampled, NeedSampler, Unknown>, UniformConstant>
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, Image1D], []>, #spirv.resource_limits<>>} {
    spirv.GlobalVariable @img_1d_storage bind(0, 0) : !spirv.ptr<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>, UniformConstant>
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, Sampled1D], []>, #spirv.resource_limits<>>} {
    spirv.GlobalVariable @img_1d_sampled bind(0, 0) : !spirv.ptr<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, UniformConstant>
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, ImageBuffer], []>, #spirv.resource_limits<>>} {
    spirv.GlobalVariable @img_buffer_storage bind(0, 0) : !spirv.ptr<!spirv.image<f32, Buffer, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>, UniformConstant>
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, Int64, Int64ImageEXT], [SPV_EXT_shader_image_int64]>, #spirv.resource_limits<>>} {
    spirv.GlobalVariable @img_2d_i64 bind(0, 0) : !spirv.ptr<!spirv.image<i64, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>, UniformConstant>
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, Linkage], [SPV_KHR_linkonce_odr]>, #spirv.resource_limits<>>} {
    spirv.func @linkonce_odr_fn() "None" attributes {linkage_attributes = #spirv.linkage_attributes<linkage_name = "linkonce_odr_fn", linkage_type = <LinkOnceODR>>} {
      spirv.Return
    }
  }
  spirv.module Logical GLSL450 attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, WeakLinkageAMD], [SPV_AMD_weak_linkage]>, #spirv.resource_limits<>>} {
    spirv.GlobalVariable @weak_var {linkage_attributes = #spirv.linkage_attributes<linkage_name = "weak_var", linkage_type = <Weak>>} : !spirv.ptr<i32, Private>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "iadd"}> ({
    ^bb0(%arg21: i32):
      %14 = "spirv.IAdd"(%arg21, %arg21) : (i32, i32) -> i32
      "spirv.ReturnValue"(%14) : (i32) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> vector<4xi32>, sym_name = "group_non_uniform_ballot"}> ({
    ^bb0(%arg20: i1):
      %13 = "spirv.GroupNonUniformBallot"(%arg20) <{execution_scope = #spirv.scope<Workgroup>}> : (i1) -> vector<4xi32>
      "spirv.ReturnValue"(%13) : (vector<4xi32>) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, GroupNonUniformBallot], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1, vector<2xf32>, vector<2xf32>) -> vector<2xf32>, sym_name = "select_with_scalar_condition"}> ({
    ^bb0(%arg17: i1, %arg18: vector<2xf32>, %arg19: vector<2xf32>):
      %12 = "spirv.Select"(%arg17, %arg18, %arg19) : (i1, vector<2xf32>, vector<2xf32>) -> vector<2xf32>
      "spirv.ReturnValue"(%12) : (vector<2xf32>) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.6, [Shader], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "iadd"}> ({
    ^bb0(%arg16: i32):
      %11 = "spirv.IAdd"(%arg16, %arg16) : (i32, i32) -> i32
      "spirv.ReturnValue"(%11) : (i32) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Float16, Float64, Int16, Int64, VariablePointers], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<PhysicalStorageBuffer64>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{arg_attrs = [{spirv.decoration = #spirv.decoration<Aliased>}], function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<f32, PhysicalStorageBuffer>) -> (), sym_name = "physical_ptr"}> ({
    ^bb0(%arg15: !spirv.ptr<f32, PhysicalStorageBuffer>):
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [PhysicalStorageBufferAddresses], [SPV_EXT_physical_storage_buffer]>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "iadd"}> ({
    ^bb0(%arg14: i32):
      %10 = "spirv.IAdd"(%arg14, %arg14) : (i32, i32) -> i32
      "spirv.ReturnValue"(%10) : (i32) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [AtomicStorage], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_non_uniform_iadd"}> ({
    ^bb0(%arg13: i32):
      %9 = "spirv.GroupNonUniformIAdd"(%arg13) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%9) : (i32) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformArithmetic], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_non_uniform_iadd"}> ({
    ^bb0(%arg12: i32):
      %8 = "spirv.GroupNonUniformIAdd"(%arg12) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%8) : (i32) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformClustered, GroupNonUniformBallot], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i8) -> i8, sym_name = "iadd_function"}> ({
    ^bb0(%arg11: i8):
      %7 = "spirv.IAdd"(%arg11, %arg11) : (i8, i8) -> i8
      "spirv.ReturnValue"(%7) : (i8) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, Int8], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f16) -> f16, sym_name = "fadd_function"}> ({
    ^bb0(%arg10: f16):
      %6 = "spirv.FAdd"(%arg10, %arg10) : (f16, f16) -> f16
      "spirv.ReturnValue"(%6) : (f16) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, Float16], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<16xi32>) -> vector<16xi32>, sym_name = "iadd_v16_function"}> ({
    ^bb0(%arg9: vector<16xi32>):
      %5 = "spirv.IAdd"(%arg9, %arg9) : (vector<16xi32>, vector<16xi32>) -> vector<16xi32>
      "spirv.ReturnValue"(%5) : (vector<16xi32>) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, Vector16], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> vector<4xi32>, sym_name = "subgroup_ballot"}> ({
    ^bb0(%arg8: i1):
      %4 = "spirv.KHR.SubgroupBallot"(%arg8) : (i1) -> vector<4xi32>
      "spirv.ReturnValue"(%4) : (vector<4xi32>) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, SubgroupBallotKHR], [SPV_KHR_shader_ballot, SPV_KHR_shader_clock, SPV_KHR_variable_pointers]>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "iadd"}> ({
    ^bb0(%arg7: i32):
      %3 = "spirv.IAdd"(%arg7, %arg7) : (i32, i32) -> i32
      "spirv.ReturnValue"(%3) : (i32) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, VulkanMemoryModel], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<i16, StorageBuffer>) -> i16, sym_name = "iadd_storage_buffer"}> ({
    ^bb0(%arg6: !spirv.ptr<i16, StorageBuffer>):
      %1 = "spirv.Load"(%arg6) : (!spirv.ptr<i16, StorageBuffer>) -> i16
      %2 = "spirv.IAdd"(%1, %1) : (i16, i16) -> i16
      "spirv.ReturnValue"(%2) : (i16) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, StorageBuffer16BitAccess, Int16], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{sym_name = "data", type = !spirv.ptr<!spirv.struct<(i8 [0], f16 [2], i64 [4])>, Uniform>}> : () -> ()
    "spirv.GlobalVariable"() <{sym_name = "img", type = !spirv.ptr<!spirv.image<f32, Buffer, NoDepth, NonArrayed, SingleSampled, SamplerUnknown, Rg32f>, UniformConstant>}> : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, UniformAndStorageBuffer8BitAccess, StorageBuffer16BitAccess, StorageUniform16, Int16, Int64, ImageBuffer, StorageImageExtendedFormats], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<bf16, StorageBuffer>) -> bf16, sym_name = "load_bf16"}> ({
    ^bb0(%arg5: !spirv.ptr<bf16, StorageBuffer>):
      %0 = "spirv.Load"(%arg5) : (!spirv.ptr<bf16, StorageBuffer>) -> bf16
      "spirv.ReturnValue"(%0) : (bf16) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, StorageBuffer16BitAccess, BFloat16TypeKHR], [SPV_KHR_bfloat16, SPV_KHR_16bit_storage, SPV_KHR_storage_buffer_storage_class]>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<4x4xbf16, Subgroup, MatrixA>) -> !spirv.coopmatrix<4x4xbf16, Subgroup, MatrixA>, sym_name = "bf16_coopmatrix"}> ({
    ^bb0(%arg4: !spirv.coopmatrix<4x4xbf16, Subgroup, MatrixA>):
      "spirv.ReturnValue"(%arg4) : (!spirv.coopmatrix<4x4xbf16, Subgroup, MatrixA>) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.6, [Shader, CooperativeMatrixKHR, BFloat16TypeKHR, BFloat16CooperativeMatrixKHR], [SPV_KHR_cooperative_matrix, SPV_KHR_bfloat16]>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<4x4xf8E4M3FN, Subgroup, MatrixA>) -> !spirv.coopmatrix<4x4xf8E4M3FN, Subgroup, MatrixA>, sym_name = "f8_coopmatrix"}> ({
    ^bb0(%arg3: !spirv.coopmatrix<4x4xf8E4M3FN, Subgroup, MatrixA>):
      "spirv.ReturnValue"(%arg3) : (!spirv.coopmatrix<4x4xf8E4M3FN, Subgroup, MatrixA>) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.6, [Shader, CooperativeMatrixKHR, Float8EXT, Float8CooperativeMatrixEXT], [SPV_KHR_cooperative_matrix, SPV_EXT_float8]>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<4x4xf8E5M2, Subgroup, MatrixA>) -> !spirv.coopmatrix<4x4xf8E5M2, Subgroup, MatrixA>, sym_name = "f8_coopmatrix"}> ({
    ^bb0(%arg2: !spirv.coopmatrix<4x4xf8E5M2, Subgroup, MatrixA>):
      "spirv.ReturnValue"(%arg2) : (!spirv.coopmatrix<4x4xf8E5M2, Subgroup, MatrixA>) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.6, [Shader, CooperativeMatrixKHR, Float8EXT, Float8CooperativeMatrixEXT], [SPV_KHR_cooperative_matrix, SPV_EXT_float8]>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>}> ({
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<14x19xi8>, !spirv.arm.tensor<1xf16>) -> !spirv.arm.tensor<14x19xi8>, sym_name = "argmax"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<14x19xi8>, %arg1: !spirv.arm.tensor<1xf16>):
      "spirv.ARM.GraphOutputs"(%arg0) : (!spirv.arm.tensor<14x19xi8>) -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [VulkanMemoryModel, GraphARM, TensorsARM, Float16], [SPV_ARM_tensors, SPV_ARM_graph]>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "var", type = !spirv.ptr<!spirv.struct<(i32 [0])>, UniformConstant>}> : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, VulkanMemoryModel], [SPV_KHR_vulkan_memory_model]>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Physical64>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{sym_name = "recursive", type = !spirv.ptr<!spirv.struct<rec, (!spirv.ptr<!spirv.struct<rec>, StorageBuffer>)>, StorageBuffer>}> : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.6, [Shader, Addresses], [SPV_KHR_storage_buffer_storage_class]>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "img_2d_ms_storage", type = !spirv.ptr<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, MultiSampled, NoSampler, Unknown>, UniformConstant>}> : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, StorageImageMultisample], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "img_2d_ms_arrayed_storage", type = !spirv.ptr<!spirv.image<f32, Dim2D, NoDepth, Arrayed, MultiSampled, NoSampler, Unknown>, UniformConstant>}> : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, StorageImageMultisample, ImageMSArray], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "img_2d_storage", type = !spirv.ptr<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>, UniformConstant>}> : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "img_cube", type = !spirv.ptr<!spirv.image<f32, Cube, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, UniformConstant>}> : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "img_cube_arrayed", type = !spirv.ptr<!spirv.image<f32, Cube, NoDepth, Arrayed, SingleSampled, NeedSampler, Unknown>, UniformConstant>}> : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, ImageCubeArray], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "img_1d_storage", type = !spirv.ptr<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>, UniformConstant>}> : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, Image1D], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "img_1d_sampled", type = !spirv.ptr<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, UniformConstant>}> : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, Sampled1D], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "img_buffer_storage", type = !spirv.ptr<!spirv.image<f32, Buffer, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>, UniformConstant>}> : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, ImageBuffer], []>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "img_2d_i64", type = !spirv.ptr<!spirv.image<i64, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>, UniformConstant>}> : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, Int64, Int64ImageEXT], [SPV_EXT_shader_image_int64]>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), linkage_attributes = #spirv.linkage_attributes<linkage_name = "linkonce_odr_fn", linkage_type = <LinkOnceODR>>, sym_name = "linkonce_odr_fn"}> ({
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, Linkage], [SPV_KHR_linkonce_odr]>, #spirv.resource_limits<>>} : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{linkage_attributes = #spirv.linkage_attributes<linkage_name = "weak_var", linkage_type = <Weak>>, sym_name = "weak_var", type = !spirv.ptr<i32, Private>}> : () -> ()
  }) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.5, [Shader, WeakLinkageAMD], [SPV_AMD_weak_linkage]>, #spirv.resource_limits<>>} : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_17 {
            input: r#"// Selection with switch

spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader], []> {
  spirv.func @selection_switch(%selector: i32) -> () "None" {
    %zero = spirv.Constant 0: i32
    %one = spirv.Constant 1: i32
    %two = spirv.Constant 2: i32
    %three = spirv.Constant 3: i32
    %four = spirv.Constant 4: i32
    %var = spirv.Variable init(%zero) : !spirv.ptr<i32, Function>
    spirv.mlir.selection {
      spirv.Switch %selector : i32, [
        default: ^default,
        0: ^case0,
        1: ^case1,
        2: ^case2
      ]
    ^default:
      spirv.Store "Function" %var, %one : i32
      spirv.Branch ^merge
    ^case0:
      spirv.Store "Function" %var, %two : i32
      spirv.Branch ^merge
    ^case1:
      spirv.Store "Function" %var, %three : i32
      spirv.Branch ^merge
    ^case2:
      spirv.Store "Function" %var, %four : i32
      spirv.Branch ^merge
    ^merge:
      spirv.mlir.merge
    }
    spirv.Return
  }

  spirv.func @main() -> () "None" {
    spirv.Return
  }
  spirv.EntryPoint "GLCompute" @main
  spirv.ExecutionMode @main "LocalSize", 1, 1, 1
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader], []> {
    spirv.func @selection_switch(%arg0: i32) "None" {
      %cst0_i32 = spirv.Constant 0 : i32
      %cst1_i32 = spirv.Constant 1 : i32
      %cst2_i32 = spirv.Constant 2 : i32
      %cst3_i32 = spirv.Constant 3 : i32
      %cst4_i32 = spirv.Constant 4 : i32
      %0 = spirv.Variable init(%cst0_i32) : !spirv.ptr<i32, Function>
      spirv.mlir.selection {
        spirv.Switch %arg0 : i32, [
          default: ^bb1,
          0: ^bb2,
          1: ^bb3,
          2: ^bb4
        ]
      ^bb1:  // pred: ^bb0
        spirv.Store "Function" %0, %cst1_i32 : i32
        spirv.Branch ^bb5
      ^bb2:  // pred: ^bb0
        spirv.Store "Function" %0, %cst2_i32 : i32
        spirv.Branch ^bb5
      ^bb3:  // pred: ^bb0
        spirv.Store "Function" %0, %cst3_i32 : i32
        spirv.Branch ^bb5
      ^bb4:  // pred: ^bb0
        spirv.Store "Function" %0, %cst4_i32 : i32
        spirv.Branch ^bb5
      ^bb5:  // 4 preds: ^bb1, ^bb2, ^bb3, ^bb4
        spirv.mlir.merge
      }
      spirv.Return
    }
    spirv.func @main() "None" {
      spirv.Return
    }
    spirv.EntryPoint "GLCompute" @main
    spirv.ExecutionMode @main "LocalSize", 1, 1, 1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "selection_switch"}> ({
    ^bb0(%arg0: i32):
      %0 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      %1 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
      %2 = "spirv.Constant"() <{value = 2 : i32}> : () -> i32
      %3 = "spirv.Constant"() <{value = 3 : i32}> : () -> i32
      %4 = "spirv.Constant"() <{value = 4 : i32}> : () -> i32
      %5 = "spirv.Variable"(%0) <{storage_class = #spirv.storage_class<Function>}> : (i32) -> !spirv.ptr<i32, Function>
      "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
        "spirv.Switch"(%arg0)[^bb1, ^bb2, ^bb3, ^bb4] <{case_operand_segments = array<i32: 0, 0, 0>, literals = dense<[0, 1, 2]> : vector<3xi32>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> ()
      ^bb1:  // pred: ^bb0
        "spirv.Store"(%5, %1) : (!spirv.ptr<i32, Function>, i32) -> ()
        "spirv.Branch"()[^bb5] : () -> ()
      ^bb2:  // pred: ^bb0
        "spirv.Store"(%5, %2) : (!spirv.ptr<i32, Function>, i32) -> ()
        "spirv.Branch"()[^bb5] : () -> ()
      ^bb3:  // pred: ^bb0
        "spirv.Store"(%5, %3) : (!spirv.ptr<i32, Function>, i32) -> ()
        "spirv.Branch"()[^bb5] : () -> ()
      ^bb4:  // pred: ^bb0
        "spirv.Store"(%5, %4) : (!spirv.ptr<i32, Function>, i32) -> ()
        "spirv.Branch"()[^bb5] : () -> ()
      ^bb5:  // 4 preds: ^bb1, ^bb2, ^bb3, ^bb4
        "spirv.mlir.merge"() : () -> ()
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "main"}> ({
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @main, interface = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<LocalSize>, fn = @main, values = [1 : i32, 1 : i32, 1 : i32]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_18 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.mlir.referenceof
//===----------------------------------------------------------------------===//

spirv.module Logical GLSL450 {
  spirv.SpecConstant @sc1 = false
  spirv.SpecConstant @sc2 = 42 : i64
  spirv.SpecConstant @sc3 = 1.5 : f32

  spirv.SpecConstantComposite @scc (@sc1, @sc2, @sc3) : !spirv.struct<(i1, i64, f32)>

  spirv.func @reference() -> i1 "None" {
    %0 = spirv.mlir.referenceof @sc1 : i1
    spirv.ReturnValue %0 : i1
  }

  spirv.func @reference_composite() -> i1 "None" {
    %0 = spirv.mlir.referenceof @scc : !spirv.struct<(i1, i64, f32)>
    %1 = spirv.CompositeExtract %0[0 : i32] : !spirv.struct<(i1, i64, f32)>
    spirv.ReturnValue %1 : i1
  }

  spirv.func @initialize() -> i64 "None" {
    %0 = spirv.mlir.referenceof @sc2 : i64
    %1 = spirv.Variable init(%0) : !spirv.ptr<i64, Function>
    %2 = spirv.Load "Function" %1 : i64
    spirv.ReturnValue %2 : i64
  }

  spirv.func @compute() -> f32 "None" {
    %0 = spirv.mlir.referenceof @sc3 : f32
    %1 = spirv.Constant 6.0 : f32
    %2 = spirv.FAdd %0, %1 : f32
    spirv.ReturnValue %2 : f32
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.SpecConstant @sc1 = false
    spirv.SpecConstant @sc2 = 42 : i64
    spirv.SpecConstant @sc3 = 1.500000e+00 : f32
    spirv.SpecConstantComposite @scc (@sc1, @sc2, @sc3) : !spirv.struct<(i1, i64, f32)>
    spirv.func @reference() -> i1 "None" {
      %0 = spirv.mlir.referenceof @sc1 : i1
      spirv.ReturnValue %0 : i1
    }
    spirv.func @reference_composite() -> i1 "None" {
      %0 = spirv.mlir.referenceof @scc : !spirv.struct<(i1, i64, f32)>
      %1 = spirv.CompositeExtract %0[0 : i32] : !spirv.struct<(i1, i64, f32)>
      spirv.ReturnValue %1 : i1
    }
    spirv.func @initialize() -> i64 "None" {
      %0 = spirv.mlir.referenceof @sc2 : i64
      %1 = spirv.Variable init(%0) : !spirv.ptr<i64, Function>
      %2 = spirv.Load "Function" %1 : i64
      spirv.ReturnValue %2 : i64
    }
    spirv.func @compute() -> f32 "None" {
      %0 = spirv.mlir.referenceof @sc3 : f32
      %cst_f32 = spirv.Constant 6.000000e+00 : f32
      %1 = spirv.FAdd %0, %cst_f32 : f32
      spirv.ReturnValue %1 : f32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.SpecConstant"() <{default_value = false, sym_name = "sc1"}> : () -> ()
    "spirv.SpecConstant"() <{default_value = 42 : i64, sym_name = "sc2"}> : () -> ()
    "spirv.SpecConstant"() <{default_value = 1.500000e+00 : f32, sym_name = "sc3"}> : () -> ()
    "spirv.SpecConstantComposite"() <{constituents = [@sc1, @sc2, @sc3], sym_name = "scc", type = !spirv.struct<(i1, i64, f32)>}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> i1, sym_name = "reference"}> ({
      %8 = "spirv.mlir.referenceof"() <{spec_const = @sc1}> : () -> i1
      "spirv.ReturnValue"(%8) : (i1) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> i1, sym_name = "reference_composite"}> ({
      %6 = "spirv.mlir.referenceof"() <{spec_const = @scc}> : () -> !spirv.struct<(i1, i64, f32)>
      %7 = "spirv.CompositeExtract"(%6) <{indices = [0 : i32]}> : (!spirv.struct<(i1, i64, f32)>) -> i1
      "spirv.ReturnValue"(%7) : (i1) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> i64, sym_name = "initialize"}> ({
      %3 = "spirv.mlir.referenceof"() <{spec_const = @sc2}> : () -> i64
      %4 = "spirv.Variable"(%3) <{storage_class = #spirv.storage_class<Function>}> : (i64) -> !spirv.ptr<i64, Function>
      %5 = "spirv.Load"(%4) : (!spirv.ptr<i64, Function>) -> i64
      "spirv.ReturnValue"(%5) : (i64) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> f32, sym_name = "compute"}> ({
      %0 = "spirv.mlir.referenceof"() <{spec_const = @sc3}> : () -> f32
      %1 = "spirv.Constant"() <{value = 6.000000e+00 : f32}> : () -> f32
      %2 = "spirv.FAdd"(%0, %1) : (f32, f32) -> f32
      "spirv.ReturnValue"(%2) : (f32) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_19 {
            input: r#"// Selection with switch and block operands

spirv.module Logical GLSL450 requires #spirv.vce<v1.5, [Shader], []> {
  spirv.func @selection_switch_operands(%selector : si32) "None" {
    %cst1 = spirv.Constant 1.000000e+00 : f32
    %vec0 = spirv.Undef : vector<3xf32>
    %vec1 = spirv.CompositeInsert %cst1, %vec0[0 : i32] : f32 into vector<3xf32>
    spirv.Branch ^bb1
  ^bb1:
    %vec4 = spirv.mlir.selection -> vector<3xf32> {
      spirv.Switch %selector : si32, [
        default: ^bb3(%vec1 : vector<3xf32>),
        0: ^bb1(%vec1 : vector<3xf32>),
        1: ^bb2(%vec1 : vector<3xf32>)
      ]
    ^bb1(%vecbb1: vector<3xf32>):
      %cst3 = spirv.Constant 3.000000e+00 : f32
      %vec2 = spirv.CompositeInsert %cst3, %vecbb1[1 : i32] : f32 into vector<3xf32>
      spirv.Branch ^bb3(%vec2 : vector<3xf32>)
    ^bb2(%vecbb2: vector<3xf32>):
      %cst4 = spirv.Constant 4.000000e+00 : f32
      %vec3 = spirv.CompositeInsert %cst4, %vecbb2[1 : i32] : f32 into vector<3xf32>
      spirv.Branch ^bb3(%vec3 : vector<3xf32>)
    ^bb3(%vecbb3: vector<3xf32>):
      spirv.mlir.merge %vecbb3 : vector<3xf32>
    }
    %cst2 = spirv.Constant 2.000000e+00 : f32
    %vec5 = spirv.CompositeInsert %cst2, %vec4[2 : i32] : f32 into vector<3xf32>
    spirv.Return
  }

  spirv.func @main() -> () "None" {
    spirv.Return
  }

  spirv.EntryPoint "GLCompute" @main
  spirv.ExecutionMode @main "LocalSize", 1, 1, 1
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.5, [Shader], []> {
    spirv.func @selection_switch_operands(%arg0: si32) "None" {
      %cst_f32 = spirv.Constant 1.000000e+00 : f32
      %0 = spirv.Undef : vector<3xf32>
      %1 = spirv.CompositeInsert %cst_f32, %0[0 : i32] : f32 into vector<3xf32>
      spirv.Branch ^bb1
    ^bb1:  // pred: ^bb0
      %2 = spirv.mlir.selection -> vector<3xf32> {
        spirv.Switch %arg0 : si32, [
          default: ^bb3(%1 : vector<3xf32>),
          0: ^bb1(%1 : vector<3xf32>),
          1: ^bb2(%1 : vector<3xf32>)
        ]
      ^bb1(%4: vector<3xf32>):  // pred: ^bb0
        %cst_f32_1 = spirv.Constant 3.000000e+00 : f32
        %5 = spirv.CompositeInsert %cst_f32_1, %4[1 : i32] : f32 into vector<3xf32>
        spirv.Branch ^bb3(%5 : vector<3xf32>)
      ^bb2(%6: vector<3xf32>):  // pred: ^bb0
        %cst_f32_2 = spirv.Constant 4.000000e+00 : f32
        %7 = spirv.CompositeInsert %cst_f32_2, %6[1 : i32] : f32 into vector<3xf32>
        spirv.Branch ^bb3(%7 : vector<3xf32>)
      ^bb3(%8: vector<3xf32>):  // 3 preds: ^bb0, ^bb1, ^bb2
        spirv.mlir.merge %8 : vector<3xf32>
      }
      %cst_f32_0 = spirv.Constant 2.000000e+00 : f32
      %3 = spirv.CompositeInsert %cst_f32_0, %2[2 : i32] : f32 into vector<3xf32>
      spirv.Return
    }
    spirv.func @main() "None" {
      spirv.Return
    }
    spirv.EntryPoint "GLCompute" @main
    spirv.ExecutionMode @main "LocalSize", 1, 1, 1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.5, [Shader], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (si32) -> (), sym_name = "selection_switch_operands"}> ({
    ^bb0(%arg0: si32):
      %0 = "spirv.Constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %1 = "spirv.Undef"() : () -> vector<3xf32>
      %2 = "spirv.CompositeInsert"(%0, %1) <{indices = [0 : i32]}> : (f32, vector<3xf32>) -> vector<3xf32>
      "spirv.Branch"()[^bb1] : () -> ()
    ^bb1:  // pred: ^bb0
      %3 = "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
        "spirv.Switch"(%arg0, %2, %2, %2)[^bb3, ^bb1, ^bb2] <{case_operand_segments = array<i32: 1, 1>, literals = dense<[0, 1]> : vector<2xsi32>, operandSegmentSizes = array<i32: 1, 1, 2>}> : (si32, vector<3xf32>, vector<3xf32>, vector<3xf32>) -> ()
      ^bb1(%6: vector<3xf32>):  // pred: ^bb0
        %7 = "spirv.Constant"() <{value = 3.000000e+00 : f32}> : () -> f32
        %8 = "spirv.CompositeInsert"(%7, %6) <{indices = [1 : i32]}> : (f32, vector<3xf32>) -> vector<3xf32>
        "spirv.Branch"(%8)[^bb3] : (vector<3xf32>) -> ()
      ^bb2(%9: vector<3xf32>):  // pred: ^bb0
        %10 = "spirv.Constant"() <{value = 4.000000e+00 : f32}> : () -> f32
        %11 = "spirv.CompositeInsert"(%10, %9) <{indices = [1 : i32]}> : (f32, vector<3xf32>) -> vector<3xf32>
        "spirv.Branch"(%11)[^bb3] : (vector<3xf32>) -> ()
      ^bb3(%12: vector<3xf32>):  // 3 preds: ^bb0, ^bb1, ^bb2
        "spirv.mlir.merge"(%12) : (vector<3xf32>) -> ()
      }) : () -> vector<3xf32>
      %4 = "spirv.Constant"() <{value = 2.000000e+00 : f32}> : () -> f32
      %5 = "spirv.CompositeInsert"(%4, %3) <{indices = [2 : i32]}> : (f32, vector<3xf32>) -> vector<3xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "main"}> ({
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @main, interface = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<LocalSize>, fn = @main, values = [1 : i32, 1 : i32, 1 : i32]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_20 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, ImageQuery, Linkage], []> {
  spirv.func @image(%arg0 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>>, %arg1 : vector<4xf32>, %arg2 : f32) "None" {
    %0 = spirv.Image %arg0 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>>
    %1 = spirv.ImageDrefGather %arg0, %arg1, %arg2 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>>, vector<4xf32>, f32 -> vector<4xf32>
    spirv.Return
  }
  spirv.func @image_query_size(%arg0 : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>) "None" {
    %0 = spirv.ImageQuerySize %arg0 : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown> -> vector<2xi32>
    spirv.Return
  }
  spirv.func @image_read(%arg0 : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, %arg1 : vector<2xsi32>) "None" {
    %0 = spirv.ImageRead %arg0, %arg1 : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, vector<2xsi32> -> vector<4xf32>
    spirv.Return
  }
  spirv.func @image_write(%arg0 : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, %arg1 : vector<2xsi32>, %arg2 : vector<4xf32>) "None" {
    spirv.ImageWrite %arg0, %arg1, %arg2 : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, vector<2xsi32>, vector<4xf32>
    spirv.Return
  }
  spirv.func @explicit_sample(%arg0 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1 : vector<2xf32>, %arg2 : f32) "None" {
    %0 = spirv.ImageSampleExplicitLod %arg0, %arg1 ["Lod"], %arg2 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32>, f32 -> vector<4xf32>
    spirv.Return
  }
  spirv.func @implicit_sample(%arg0 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1 : vector<3xf32>) "None" {
    %0 = spirv.ImageSampleImplicitLod %arg0, %arg1 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<3xf32> -> vector<4xf32>
    spirv.Return
  }
  spirv.func @implicit_sample_proj_dref(%arg0 : !spirv.sampled_image<!spirv.image<f32, Dim2D, IsDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1 : vector<4xf32>, %arg2 : f32) "None" {
    %0 = spirv.ImageSampleProjDrefImplicitLod %arg0, %arg1, %arg2 : !spirv.sampled_image<!spirv.image<f32, Dim2D, IsDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<4xf32>, f32 -> f32
    spirv.Return
  }
  spirv.func @image_fetch(%arg0 : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, %arg1 : vector<2xsi32>) "None" {
    %0 = spirv.ImageFetch %arg0, %arg1 : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, vector<2xsi32> -> vector<4xf32>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, ImageQuery, Linkage], []> {
    spirv.func @image(%arg0: !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>>, %arg1: vector<4xf32>, %arg2: f32) "None" {
      %0 = spirv.Image %arg0 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>>
      %1 = spirv.ImageDrefGather %arg0, %arg1, %arg2  : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>>, vector<4xf32>, f32 -> vector<4xf32>
      spirv.Return
    }
    spirv.func @image_query_size(%arg0: !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>) "None" {
      %0 = spirv.ImageQuerySize %arg0 : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown> -> vector<2xi32>
      spirv.Return
    }
    spirv.func @image_read(%arg0: !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, %arg1: vector<2xsi32>) "None" {
      %0 = spirv.ImageRead %arg0, %arg1  : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, vector<2xsi32> -> vector<4xf32>
      spirv.Return
    }
    spirv.func @image_write(%arg0: !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, %arg1: vector<2xsi32>, %arg2: vector<4xf32>) "None" {
      spirv.ImageWrite %arg0, %arg1, %arg2  : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, vector<2xsi32>, vector<4xf32>
      spirv.Return
    }
    spirv.func @explicit_sample(%arg0: !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1: vector<2xf32>, %arg2: f32) "None" {
      %0 = spirv.ImageSampleExplicitLod %arg0, %arg1 ["Lod"], %arg2 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32>, f32 -> vector<4xf32>
      spirv.Return
    }
    spirv.func @implicit_sample(%arg0: !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1: vector<3xf32>) "None" {
      %0 = spirv.ImageSampleImplicitLod %arg0, %arg1  : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<3xf32> -> vector<4xf32>
      spirv.Return
    }
    spirv.func @implicit_sample_proj_dref(%arg0: !spirv.sampled_image<!spirv.image<f32, Dim2D, IsDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1: vector<4xf32>, %arg2: f32) "None" {
      %0 = spirv.ImageSampleProjDrefImplicitLod %arg0, %arg1, %arg2  : !spirv.sampled_image<!spirv.image<f32, Dim2D, IsDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<4xf32>, f32 -> f32
      spirv.Return
    }
    spirv.func @image_fetch(%arg0: !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, %arg1: vector<2xsi32>) "None" {
      %0 = spirv.ImageFetch %arg0, %arg1  : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, vector<2xsi32> -> vector<4xf32>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, ImageQuery, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>>, vector<4xf32>, f32) -> (), sym_name = "image"}> ({
    ^bb0(%arg16: !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>>, %arg17: vector<4xf32>, %arg18: f32):
      %6 = "spirv.Image"(%arg16) : (!spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>>) -> !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>
      %7 = "spirv.ImageDrefGather"(%arg16, %arg17, %arg18) : (!spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>>, vector<4xf32>, f32) -> vector<4xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>) -> (), sym_name = "image_query_size"}> ({
    ^bb0(%arg15: !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>):
      %5 = "spirv.ImageQuerySize"(%arg15) : (!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>) -> vector<2xi32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, vector<2xsi32>) -> (), sym_name = "image_read"}> ({
    ^bb0(%arg13: !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, %arg14: vector<2xsi32>):
      %4 = "spirv.ImageRead"(%arg13, %arg14) : (!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, vector<2xsi32>) -> vector<4xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, vector<2xsi32>, vector<4xf32>) -> (), sym_name = "image_write"}> ({
    ^bb0(%arg10: !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, %arg11: vector<2xsi32>, %arg12: vector<4xf32>):
      "spirv.ImageWrite"(%arg10, %arg11, %arg12) : (!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, vector<2xsi32>, vector<4xf32>) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32>, f32) -> (), sym_name = "explicit_sample"}> ({
    ^bb0(%arg7: !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg8: vector<2xf32>, %arg9: f32):
      %3 = "spirv.ImageSampleExplicitLod"(%arg7, %arg8, %arg9) <{image_operands = #spirv.image_operands<Lod>}> : (!spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32>, f32) -> vector<4xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<3xf32>) -> (), sym_name = "implicit_sample"}> ({
    ^bb0(%arg5: !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg6: vector<3xf32>):
      %2 = "spirv.ImageSampleImplicitLod"(%arg5, %arg6) : (!spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<3xf32>) -> vector<4xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.sampled_image<!spirv.image<f32, Dim2D, IsDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<4xf32>, f32) -> (), sym_name = "implicit_sample_proj_dref"}> ({
    ^bb0(%arg2: !spirv.sampled_image<!spirv.image<f32, Dim2D, IsDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg3: vector<4xf32>, %arg4: f32):
      %1 = "spirv.ImageSampleProjDrefImplicitLod"(%arg2, %arg3, %arg4) : (!spirv.sampled_image<!spirv.image<f32, Dim2D, IsDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<4xf32>, f32) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, vector<2xsi32>) -> (), sym_name = "image_fetch"}> ({
    ^bb0(%arg0: !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, %arg1: vector<2xsi32>):
      %0 = "spirv.ImageFetch"(%arg0, %arg1) : (!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, vector<2xsi32>) -> vector<4xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_21 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.UMulExtended
//===----------------------------------------------------------------------===//

spirv.module Logical GLSL450 {

spirv.func @umul_extended_i32(%arg0 : i32, %arg1 : i32) -> !spirv.struct<(i32, i32)> "None" {
  %0 = spirv.UMulExtended %arg0, %arg1 : !spirv.struct<(i32, i32)>
  spirv.ReturnValue %0 : !spirv.struct<(i32, i32)>
}

spirv.func @umul_extended_vector_i32(%arg0 : vector<3xi32>, %arg1 : vector<3xi32>)
  -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> "None" {
  %0 = spirv.UMulExtended %arg0, %arg1 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
  spirv.ReturnValue %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
}

spirv.func @umul_extended_i16(%arg : i16) -> !spirv.struct<(i16, i16)> "None" {
  %0 = spirv.UMulExtended %arg, %arg : !spirv.struct<(i16, i16)>
  spirv.ReturnValue %0 : !spirv.struct<(i16, i16)>
}

//===----------------------------------------------------------------------===//
// spirv.SMulExtended
//===----------------------------------------------------------------------===//

spirv.func @smul_extended_i32(%arg0 : i32, %arg1 : i32) -> !spirv.struct<(i32, i32)> "None" {
  %0 = spirv.SMulExtended %arg0, %arg1 : !spirv.struct<(i32, i32)>
  spirv.ReturnValue %0 : !spirv.struct<(i32, i32)>
}

spirv.func @smul_extended_vector_i32(%arg0 : vector<3xi32>, %arg1 : vector<3xi32>)
  -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> "None" {
  %0 = spirv.SMulExtended %arg0, %arg1 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
  spirv.ReturnValue %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
}

spirv.func @smul_extended_i16(%arg : i16) -> !spirv.struct<(i16, i16)> "None" {
  %0 = spirv.SMulExtended %arg, %arg : !spirv.struct<(i16, i16)>
  spirv.ReturnValue %0 : !spirv.struct<(i16, i16)>
}

spirv.func @iaddcarry_i32(%a : i32, %b : i32) -> !spirv.struct<(i32, i32)> "None" {
  %0 = spirv.IAddCarry %a, %b : !spirv.struct<(i32, i32)>
  spirv.ReturnValue %0 : !spirv.struct<(i32, i32)>
}

spirv.func @iaddcarry_vector_i32(%a : vector<3xi32>, %b : vector<3xi32>)
  -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> "None" {
  %0 = spirv.IAddCarry %a, %b : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
  spirv.ReturnValue %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
}

spirv.func @iaddcarry_i16(%a : i16, %b : i16) -> !spirv.struct<(i16, i16)> "None" {
  %0 = spirv.IAddCarry %a, %b : !spirv.struct<(i16, i16)>
  spirv.ReturnValue %0 : !spirv.struct<(i16, i16)>
}

spirv.func @isubborrow_i32(%a : i32, %b : i32) -> !spirv.struct<(i32, i32)> "None" {
  %0 = spirv.ISubBorrow %a, %b : !spirv.struct<(i32, i32)>
  spirv.ReturnValue %0 : !spirv.struct<(i32, i32)>
}

spirv.func @isubborrow_vector_i32(%a : vector<3xi32>, %b : vector<3xi32>)
  -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> "None" {
  %0 = spirv.ISubBorrow %a, %b : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
  spirv.ReturnValue %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
}

spirv.func @isubborrow_i16(%a : i16, %b : i16) -> !spirv.struct<(i16, i16)> "None" {
  %0 = spirv.ISubBorrow %a, %b : !spirv.struct<(i16, i16)>
  spirv.ReturnValue %0 : !spirv.struct<(i16, i16)>
}

spirv.func @is_inf_f32(%a : f32) -> i1 "None" {
  %0 = spirv.IsInf %a : f32
  spirv.ReturnValue %0 : i1
}

spirv.func @is_inf_4xf32(%a : vector<4xf32>) -> vector<4xi1> "None" {
  %0 = spirv.IsInf %a : vector<4xf32>
  spirv.ReturnValue %0 : vector<4xi1>
}

spirv.func @is_nan_f32(%a : f32) -> i1 "None" {
  %0 = spirv.IsNan %a : f32
  spirv.ReturnValue %0 : i1
}

spirv.func @is_nan_4xf32(%a : vector<4xf32>) -> vector<4xi1> "None" {
  %0 = spirv.IsNan %a : vector<4xf32>
  spirv.ReturnValue %0 : vector<4xi1>
}

} // end module
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.func @umul_extended_i32(%arg0: i32, %arg1: i32) -> !spirv.struct<(i32, i32)> "None" {
      %0 = spirv.UMulExtended %arg0, %arg1 : !spirv.struct<(i32, i32)>
      spirv.ReturnValue %0 : !spirv.struct<(i32, i32)>
    }
    spirv.func @umul_extended_vector_i32(%arg0: vector<3xi32>, %arg1: vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> "None" {
      %0 = spirv.UMulExtended %arg0, %arg1 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
      spirv.ReturnValue %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
    }
    spirv.func @umul_extended_i16(%arg0: i16) -> !spirv.struct<(i16, i16)> "None" {
      %0 = spirv.UMulExtended %arg0, %arg0 : !spirv.struct<(i16, i16)>
      spirv.ReturnValue %0 : !spirv.struct<(i16, i16)>
    }
    spirv.func @smul_extended_i32(%arg0: i32, %arg1: i32) -> !spirv.struct<(i32, i32)> "None" {
      %0 = spirv.SMulExtended %arg0, %arg1 : !spirv.struct<(i32, i32)>
      spirv.ReturnValue %0 : !spirv.struct<(i32, i32)>
    }
    spirv.func @smul_extended_vector_i32(%arg0: vector<3xi32>, %arg1: vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> "None" {
      %0 = spirv.SMulExtended %arg0, %arg1 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
      spirv.ReturnValue %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
    }
    spirv.func @smul_extended_i16(%arg0: i16) -> !spirv.struct<(i16, i16)> "None" {
      %0 = spirv.SMulExtended %arg0, %arg0 : !spirv.struct<(i16, i16)>
      spirv.ReturnValue %0 : !spirv.struct<(i16, i16)>
    }
    spirv.func @iaddcarry_i32(%arg0: i32, %arg1: i32) -> !spirv.struct<(i32, i32)> "None" {
      %0 = spirv.IAddCarry %arg0, %arg1 : !spirv.struct<(i32, i32)>
      spirv.ReturnValue %0 : !spirv.struct<(i32, i32)>
    }
    spirv.func @iaddcarry_vector_i32(%arg0: vector<3xi32>, %arg1: vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> "None" {
      %0 = spirv.IAddCarry %arg0, %arg1 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
      spirv.ReturnValue %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
    }
    spirv.func @iaddcarry_i16(%arg0: i16, %arg1: i16) -> !spirv.struct<(i16, i16)> "None" {
      %0 = spirv.IAddCarry %arg0, %arg1 : !spirv.struct<(i16, i16)>
      spirv.ReturnValue %0 : !spirv.struct<(i16, i16)>
    }
    spirv.func @isubborrow_i32(%arg0: i32, %arg1: i32) -> !spirv.struct<(i32, i32)> "None" {
      %0 = spirv.ISubBorrow %arg0, %arg1 : !spirv.struct<(i32, i32)>
      spirv.ReturnValue %0 : !spirv.struct<(i32, i32)>
    }
    spirv.func @isubborrow_vector_i32(%arg0: vector<3xi32>, %arg1: vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> "None" {
      %0 = spirv.ISubBorrow %arg0, %arg1 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
      spirv.ReturnValue %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
    }
    spirv.func @isubborrow_i16(%arg0: i16, %arg1: i16) -> !spirv.struct<(i16, i16)> "None" {
      %0 = spirv.ISubBorrow %arg0, %arg1 : !spirv.struct<(i16, i16)>
      spirv.ReturnValue %0 : !spirv.struct<(i16, i16)>
    }
    spirv.func @is_inf_f32(%arg0: f32) -> i1 "None" {
      %0 = spirv.IsInf %arg0 : f32
      spirv.ReturnValue %0 : i1
    }
    spirv.func @is_inf_4xf32(%arg0: vector<4xf32>) -> vector<4xi1> "None" {
      %0 = spirv.IsInf %arg0 : vector<4xf32>
      spirv.ReturnValue %0 : vector<4xi1>
    }
    spirv.func @is_nan_f32(%arg0: f32) -> i1 "None" {
      %0 = spirv.IsNan %arg0 : f32
      spirv.ReturnValue %0 : i1
    }
    spirv.func @is_nan_4xf32(%arg0: vector<4xf32>) -> vector<4xi1> "None" {
      %0 = spirv.IsNan %arg0 : vector<4xf32>
      spirv.ReturnValue %0 : vector<4xi1>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, i32) -> !spirv.struct<(i32, i32)>, sym_name = "umul_extended_i32"}> ({
    ^bb0(%arg24: i32, %arg25: i32):
      %15 = "spirv.UMulExtended"(%arg24, %arg25) : (i32, i32) -> !spirv.struct<(i32, i32)>
      "spirv.ReturnValue"(%15) : (!spirv.struct<(i32, i32)>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xi32>, vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>, sym_name = "umul_extended_vector_i32"}> ({
    ^bb0(%arg22: vector<3xi32>, %arg23: vector<3xi32>):
      %14 = "spirv.UMulExtended"(%arg22, %arg23) : (vector<3xi32>, vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>
      "spirv.ReturnValue"(%14) : (!spirv.struct<(vector<3xi32>, vector<3xi32>)>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i16) -> !spirv.struct<(i16, i16)>, sym_name = "umul_extended_i16"}> ({
    ^bb0(%arg21: i16):
      %13 = "spirv.UMulExtended"(%arg21, %arg21) : (i16, i16) -> !spirv.struct<(i16, i16)>
      "spirv.ReturnValue"(%13) : (!spirv.struct<(i16, i16)>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, i32) -> !spirv.struct<(i32, i32)>, sym_name = "smul_extended_i32"}> ({
    ^bb0(%arg19: i32, %arg20: i32):
      %12 = "spirv.SMulExtended"(%arg19, %arg20) : (i32, i32) -> !spirv.struct<(i32, i32)>
      "spirv.ReturnValue"(%12) : (!spirv.struct<(i32, i32)>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xi32>, vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>, sym_name = "smul_extended_vector_i32"}> ({
    ^bb0(%arg17: vector<3xi32>, %arg18: vector<3xi32>):
      %11 = "spirv.SMulExtended"(%arg17, %arg18) : (vector<3xi32>, vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>
      "spirv.ReturnValue"(%11) : (!spirv.struct<(vector<3xi32>, vector<3xi32>)>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i16) -> !spirv.struct<(i16, i16)>, sym_name = "smul_extended_i16"}> ({
    ^bb0(%arg16: i16):
      %10 = "spirv.SMulExtended"(%arg16, %arg16) : (i16, i16) -> !spirv.struct<(i16, i16)>
      "spirv.ReturnValue"(%10) : (!spirv.struct<(i16, i16)>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, i32) -> !spirv.struct<(i32, i32)>, sym_name = "iaddcarry_i32"}> ({
    ^bb0(%arg14: i32, %arg15: i32):
      %9 = "spirv.IAddCarry"(%arg14, %arg15) : (i32, i32) -> !spirv.struct<(i32, i32)>
      "spirv.ReturnValue"(%9) : (!spirv.struct<(i32, i32)>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xi32>, vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>, sym_name = "iaddcarry_vector_i32"}> ({
    ^bb0(%arg12: vector<3xi32>, %arg13: vector<3xi32>):
      %8 = "spirv.IAddCarry"(%arg12, %arg13) : (vector<3xi32>, vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>
      "spirv.ReturnValue"(%8) : (!spirv.struct<(vector<3xi32>, vector<3xi32>)>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i16, i16) -> !spirv.struct<(i16, i16)>, sym_name = "iaddcarry_i16"}> ({
    ^bb0(%arg10: i16, %arg11: i16):
      %7 = "spirv.IAddCarry"(%arg10, %arg11) : (i16, i16) -> !spirv.struct<(i16, i16)>
      "spirv.ReturnValue"(%7) : (!spirv.struct<(i16, i16)>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, i32) -> !spirv.struct<(i32, i32)>, sym_name = "isubborrow_i32"}> ({
    ^bb0(%arg8: i32, %arg9: i32):
      %6 = "spirv.ISubBorrow"(%arg8, %arg9) : (i32, i32) -> !spirv.struct<(i32, i32)>
      "spirv.ReturnValue"(%6) : (!spirv.struct<(i32, i32)>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xi32>, vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>, sym_name = "isubborrow_vector_i32"}> ({
    ^bb0(%arg6: vector<3xi32>, %arg7: vector<3xi32>):
      %5 = "spirv.ISubBorrow"(%arg6, %arg7) : (vector<3xi32>, vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>
      "spirv.ReturnValue"(%5) : (!spirv.struct<(vector<3xi32>, vector<3xi32>)>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i16, i16) -> !spirv.struct<(i16, i16)>, sym_name = "isubborrow_i16"}> ({
    ^bb0(%arg4: i16, %arg5: i16):
      %4 = "spirv.ISubBorrow"(%arg4, %arg5) : (i16, i16) -> !spirv.struct<(i16, i16)>
      "spirv.ReturnValue"(%4) : (!spirv.struct<(i16, i16)>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> i1, sym_name = "is_inf_f32"}> ({
    ^bb0(%arg3: f32):
      %3 = "spirv.IsInf"(%arg3) : (f32) -> i1
      "spirv.ReturnValue"(%3) : (i1) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>) -> vector<4xi1>, sym_name = "is_inf_4xf32"}> ({
    ^bb0(%arg2: vector<4xf32>):
      %2 = "spirv.IsInf"(%arg2) : (vector<4xf32>) -> vector<4xi1>
      "spirv.ReturnValue"(%2) : (vector<4xi1>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> i1, sym_name = "is_nan_f32"}> ({
    ^bb0(%arg1: f32):
      %1 = "spirv.IsNan"(%arg1) : (f32) -> i1
      "spirv.ReturnValue"(%1) : (i1) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>) -> vector<4xi1>, sym_name = "is_nan_4xf32"}> ({
    ^bb0(%arg0: vector<4xf32>):
      %0 = "spirv.IsNan"(%arg0) : (vector<4xf32>) -> vector<4xi1>
      "spirv.ReturnValue"(%0) : (vector<4xi1>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_22 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.CompositeExtract
//===----------------------------------------------------------------------===//

spirv.func @composite_extract_array(%arg: !spirv.array<4x!spirv.array<4xf32>>) "None" {
  %0 = spirv.CompositeExtract %arg[1 : i32, 3 : i32] : !spirv.array<4x!spirv.array<4xf32>>
  spirv.Return
}

spirv.func @composite_extract_vector(%arg: vector<3xf32>) "None" {
  %0 = spirv.CompositeExtract %arg[0 : i32] : vector<3xf32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.CompositeInsert
//===----------------------------------------------------------------------===//

spirv.func @composite_insert_struct(%arg0: i32, %arg1: !spirv.struct<(f32, !spirv.array<4xi32>)>) "None" {
  %0 = spirv.CompositeInsert %arg0, %arg1[1 : i32, 3 : i32] : i32 into !spirv.struct<(f32, !spirv.array<4xi32>)>
  spirv.Return
}

spirv.func @composite_insert_vector(%arg0: vector<3xf32>, %arg1: f32) "None" {
  %0 = spirv.CompositeInsert %arg1, %arg0[1 : i32] : f32 into vector<3xf32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.Select
//===----------------------------------------------------------------------===//

spirv.func @select_scalar(%arg0: i1, %arg1: vector<3xi32>, %arg2: vector<3xi32>, %arg3: f32, %arg4: f32) "None" {
  %0 = spirv.Select %arg0, %arg1, %arg2 : i1, vector<3xi32>
  %1 = spirv.Select %arg0, %arg3, %arg4 : i1, f32
  spirv.Return
}

spirv.func @select_vector(%arg0: vector<2xi1>, %arg1: vector<2xi32>, %arg2: vector<2xi32>) "None" {
  %0 = spirv.Select %arg0, %arg1, %arg2 : vector<2xi1>, vector<2xi32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.VectorShuffle
//===----------------------------------------------------------------------===//

spirv.func @vector_shuffle_same_size(%vector1: vector<2xf32>, %vector2: vector<2xf32>) -> vector<3xf32> "None" {
  %0 = spirv.VectorShuffle [0: i32, 2: i32, 0xffffffff: i32] %vector1, %vector2 : vector<2xf32>, vector<2xf32> -> vector<3xf32>
  spirv.ReturnValue %0: vector<3xf32>
}

spirv.func @vector_shuffle_different_size(%vector1: vector<3xf32>, %vector2: vector<2xf32>) -> vector<3xf32> "None" {
  %0 = spirv.VectorShuffle [0: i32, 4: i32, 0xffffffff: i32] %vector1, %vector2 : vector<3xf32>, vector<2xf32> -> vector<3xf32>
  spirv.ReturnValue %0: vector<3xf32>
}

//===----------------------------------------------------------------------===//
// spirv.EntryPoint and spirv.ExecutionMode
//===----------------------------------------------------------------------===//

spirv.module Logical OpenCL {
  spirv.func @empty() "None" {
    spirv.Return
  }
  spirv.EntryPoint "Kernel" @empty
  spirv.ExecutionMode @empty "ContractionOff"
}

spirv.module Logical OpenCL {
  spirv.func @bar() "None" {
    spirv.Return
  }
  spirv.EntryPoint "Kernel" @bar
  spirv.ExecutionMode @bar "ContractionOff"
  spirv.ExecutionMode @bar "LocalSizeHint", 32, 1, 1
}

//===----------------------------------------------------------------------===//
// spirv.Undef
//===----------------------------------------------------------------------===//

spirv.func @undef_scalar() "None" {
  %0 = spirv.Undef : f32
  spirv.Return
}

spirv.func @undef_vector() "None" {
  %0 = spirv.Undef : vector<2xi32>
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @composite_extract_array(%arg0: !spirv.array<4 x !spirv.array<4 x f32>>) "None" {
    %0 = spirv.CompositeExtract %arg0[1 : i32, 3 : i32] : !spirv.array<4 x !spirv.array<4 x f32>>
    spirv.Return
  }
  spirv.func @composite_extract_vector(%arg0: vector<3xf32>) "None" {
    %0 = spirv.CompositeExtract %arg0[0 : i32] : vector<3xf32>
    spirv.Return
  }
  spirv.func @composite_insert_struct(%arg0: i32, %arg1: !spirv.struct<(f32, !spirv.array<4 x i32>)>) "None" {
    %0 = spirv.CompositeInsert %arg0, %arg1[1 : i32, 3 : i32] : i32 into !spirv.struct<(f32, !spirv.array<4 x i32>)>
    spirv.Return
  }
  spirv.func @composite_insert_vector(%arg0: vector<3xf32>, %arg1: f32) "None" {
    %0 = spirv.CompositeInsert %arg1, %arg0[1 : i32] : f32 into vector<3xf32>
    spirv.Return
  }
  spirv.func @select_scalar(%arg0: i1, %arg1: vector<3xi32>, %arg2: vector<3xi32>, %arg3: f32, %arg4: f32) "None" {
    %0 = spirv.Select %arg0, %arg1, %arg2 : i1, vector<3xi32>
    %1 = spirv.Select %arg0, %arg3, %arg4 : i1, f32
    spirv.Return
  }
  spirv.func @select_vector(%arg0: vector<2xi1>, %arg1: vector<2xi32>, %arg2: vector<2xi32>) "None" {
    %0 = spirv.Select %arg0, %arg1, %arg2 : vector<2xi1>, vector<2xi32>
    spirv.Return
  }
  spirv.func @vector_shuffle_same_size(%arg0: vector<2xf32>, %arg1: vector<2xf32>) -> vector<3xf32> "None" {
    %0 = spirv.VectorShuffle [0 : i32, 2 : i32, -1 : i32] %arg0, %arg1 : vector<2xf32>, vector<2xf32> -> vector<3xf32>
    spirv.ReturnValue %0 : vector<3xf32>
  }
  spirv.func @vector_shuffle_different_size(%arg0: vector<3xf32>, %arg1: vector<2xf32>) -> vector<3xf32> "None" {
    %0 = spirv.VectorShuffle [0 : i32, 4 : i32, -1 : i32] %arg0, %arg1 : vector<3xf32>, vector<2xf32> -> vector<3xf32>
    spirv.ReturnValue %0 : vector<3xf32>
  }
  spirv.module Logical OpenCL {
    spirv.func @empty() "None" {
      spirv.Return
    }
    spirv.EntryPoint "Kernel" @empty
    spirv.ExecutionMode @empty "ContractionOff"
  }
  spirv.module Logical OpenCL {
    spirv.func @bar() "None" {
      spirv.Return
    }
    spirv.EntryPoint "Kernel" @bar
    spirv.ExecutionMode @bar "ContractionOff"
    spirv.ExecutionMode @bar "LocalSizeHint", 32, 1, 1
  }
  spirv.func @undef_scalar() "None" {
    %0 = spirv.Undef : f32
    spirv.Return
  }
  spirv.func @undef_vector() "None" {
    %0 = spirv.Undef : vector<2xi32>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.array<4 x !spirv.array<4 x f32>>) -> (), sym_name = "composite_extract_array"}> ({
  ^bb0(%arg17: !spirv.array<4 x !spirv.array<4 x f32>>):
    %10 = "spirv.CompositeExtract"(%arg17) <{indices = [1 : i32, 3 : i32]}> : (!spirv.array<4 x !spirv.array<4 x f32>>) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xf32>) -> (), sym_name = "composite_extract_vector"}> ({
  ^bb0(%arg16: vector<3xf32>):
    %9 = "spirv.CompositeExtract"(%arg16) <{indices = [0 : i32]}> : (vector<3xf32>) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, !spirv.struct<(f32, !spirv.array<4 x i32>)>) -> (), sym_name = "composite_insert_struct"}> ({
  ^bb0(%arg14: i32, %arg15: !spirv.struct<(f32, !spirv.array<4 x i32>)>):
    %8 = "spirv.CompositeInsert"(%arg14, %arg15) <{indices = [1 : i32, 3 : i32]}> : (i32, !spirv.struct<(f32, !spirv.array<4 x i32>)>) -> !spirv.struct<(f32, !spirv.array<4 x i32>)>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xf32>, f32) -> (), sym_name = "composite_insert_vector"}> ({
  ^bb0(%arg12: vector<3xf32>, %arg13: f32):
    %7 = "spirv.CompositeInsert"(%arg13, %arg12) <{indices = [1 : i32]}> : (f32, vector<3xf32>) -> vector<3xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1, vector<3xi32>, vector<3xi32>, f32, f32) -> (), sym_name = "select_scalar"}> ({
  ^bb0(%arg7: i1, %arg8: vector<3xi32>, %arg9: vector<3xi32>, %arg10: f32, %arg11: f32):
    %5 = "spirv.Select"(%arg7, %arg8, %arg9) : (i1, vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    %6 = "spirv.Select"(%arg7, %arg10, %arg11) : (i1, f32, f32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xi1>, vector<2xi32>, vector<2xi32>) -> (), sym_name = "select_vector"}> ({
  ^bb0(%arg4: vector<2xi1>, %arg5: vector<2xi32>, %arg6: vector<2xi32>):
    %4 = "spirv.Select"(%arg4, %arg5, %arg6) : (vector<2xi1>, vector<2xi32>, vector<2xi32>) -> vector<2xi32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xf32>, vector<2xf32>) -> vector<3xf32>, sym_name = "vector_shuffle_same_size"}> ({
  ^bb0(%arg2: vector<2xf32>, %arg3: vector<2xf32>):
    %3 = "spirv.VectorShuffle"(%arg2, %arg3) <{components = [0 : i32, 2 : i32, -1 : i32]}> : (vector<2xf32>, vector<2xf32>) -> vector<3xf32>
    "spirv.ReturnValue"(%3) : (vector<3xf32>) -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xf32>, vector<2xf32>) -> vector<3xf32>, sym_name = "vector_shuffle_different_size"}> ({
  ^bb0(%arg0: vector<3xf32>, %arg1: vector<2xf32>):
    %2 = "spirv.VectorShuffle"(%arg0, %arg1) <{components = [0 : i32, 4 : i32, -1 : i32]}> : (vector<3xf32>, vector<2xf32>) -> vector<3xf32>
    "spirv.ReturnValue"(%2) : (vector<3xf32>) -> ()
  }) : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<OpenCL>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "empty"}> ({
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<Kernel>, fn = @empty, interface = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<ContractionOff>, fn = @empty, values = []}> : () -> ()
  }) : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<OpenCL>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "bar"}> ({
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<Kernel>, fn = @bar, interface = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<ContractionOff>, fn = @bar, values = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<LocalSizeHint>, fn = @bar, values = [32 : i32, 1 : i32, 1 : i32]}> : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "undef_scalar"}> ({
    %1 = "spirv.Undef"() : () -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "undef_vector"}> ({
    %0 = "spirv.Undef"() : () -> vector<2xi32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_23 {
            input: r#"spirv.module Physical64 Vulkan requires #spirv.vce<v1.3, [Shader, Linkage, CooperativeMatrixKHR, VulkanMemoryModel, Float16, Addresses], [SPV_KHR_cooperative_matrix, SPV_KHR_vulkan_memory_model]> {
  spirv.func @matrix_access_chain(%arg0 : !spirv.ptr<!spirv.matrix<3 x vector<3xf32>>, Function>, %arg1 : i32) -> !spirv.ptr<vector<3xf32>, Function> "None" {
    %0 = spirv.AccessChain %arg0[%arg1] : !spirv.ptr<!spirv.matrix<3 x vector<3xf32>>, Function>, i32 -> !spirv.ptr<vector<3xf32>, Function>
    spirv.ReturnValue %0 : !spirv.ptr<vector<3xf32>, Function>
  }

  spirv.func @matrix_times_scalar_1(%arg0 : !spirv.matrix<3 x vector<3xf32>>, %arg1 : f32) -> !spirv.matrix<3 x vector<3xf32>> "None" {
    %result = spirv.MatrixTimesScalar %arg0, %arg1 : !spirv.matrix<3 x vector<3xf32>>, f32
    spirv.ReturnValue %result : !spirv.matrix<3 x vector<3xf32>>
  }

  spirv.func @matrix_times_scalar_2(%arg0 : !spirv.matrix<3 x vector<3xf16>>, %arg1 : f16) -> !spirv.matrix<3 x vector<3xf16>> "None" {
    %result = spirv.MatrixTimesScalar %arg0, %arg1 : !spirv.matrix<3 x vector<3xf16>>, f16
    spirv.ReturnValue %result : !spirv.matrix<3 x vector<3xf16>>
  }

  spirv.func @matrix_times_scalar_3(%arg0 : !spirv.coopmatrix<16x16xf16, Subgroup, MatrixAcc>, %arg1 : f16) -> !spirv.coopmatrix<16x16xf16, Subgroup, MatrixAcc> "None" {
    %result = spirv.MatrixTimesScalar %arg0, %arg1 : !spirv.coopmatrix<16x16xf16, Subgroup, MatrixAcc>, f16
    spirv.ReturnValue %result : !spirv.coopmatrix<16x16xf16, Subgroup, MatrixAcc>
  }

  spirv.func @matrix_transpose_1(%arg0 : !spirv.matrix<3 x vector<2xf32>>) -> !spirv.matrix<2 x vector<3xf32>> "None" {
    %result = spirv.Transpose %arg0 : !spirv.matrix<3 x vector<2xf32>> -> !spirv.matrix<2 x vector<3xf32>>
    spirv.ReturnValue %result : !spirv.matrix<2 x vector<3xf32>>
  }

  spirv.func @matrix_times_vector_1(%arg0: !spirv.matrix<3 x vector<4xf32>>, %arg1: vector<3xf32>) -> vector<4xf32> "None" {
    %result = spirv.MatrixTimesVector %arg0, %arg1 : !spirv.matrix<3 x vector<4xf32>>, vector<3xf32> -> vector<4xf32>
    spirv.ReturnValue %result : vector<4xf32>
  }

  spirv.func @vector_times_matrix_1(%arg0: vector<3xf32>, %arg1: !spirv.matrix<4 x vector<3xf32>>) -> vector<4xf32> "None" {
    %result = spirv.VectorTimesMatrix %arg0, %arg1 : vector<3xf32>, !spirv.matrix<4 x vector<3xf32>> -> vector<4xf32>
    spirv.ReturnValue %result : vector<4xf32>
  }

  spirv.func @outer_product_1(%arg0: vector<3xf32>, %arg1: vector<2xf32>) -> !spirv.matrix<2 x vector<3xf32>> "None" {
    %result = spirv.OuterProduct %arg0, %arg1 : vector<3xf32>, vector<2xf32> -> !spirv.matrix<2 x vector<3xf32>>
    spirv.ReturnValue %result : !spirv.matrix<2 x vector<3xf32>>
  }
  
  spirv.func @matrix_times_matrix_1(%arg0: !spirv.matrix<3 x vector<3xf32>>, %arg1: !spirv.matrix<3 x vector<3xf32>>) -> !spirv.matrix<3 x vector<3xf32>> "None"{
    %result = spirv.MatrixTimesMatrix %arg0, %arg1 : !spirv.matrix<3 x vector<3xf32>>, !spirv.matrix<3 x vector<3xf32>> -> !spirv.matrix<3 x vector<3xf32>>
    spirv.ReturnValue %result : !spirv.matrix<3 x vector<3xf32>>
  }

  spirv.func @matrix_times_matrix_2(%arg0: !spirv.matrix<3 x vector<2xf32>>, %arg1: !spirv.matrix<2 x vector<3xf32>>) -> !spirv.matrix<2 x vector<2xf32>> "None"{
    %result = spirv.MatrixTimesMatrix %arg0, %arg1 : !spirv.matrix<3 x vector<2xf32>>, !spirv.matrix<2 x vector<3xf32>> -> !spirv.matrix<2 x vector<2xf32>>
    spirv.ReturnValue %result : !spirv.matrix<2 x vector<2xf32>>
  }
}
"#,
            custom: r#"module {
  spirv.module Physical64 Vulkan requires #spirv.vce<v1.3, [Shader, Linkage, CooperativeMatrixKHR, VulkanMemoryModel, Float16, Addresses], [SPV_KHR_cooperative_matrix, SPV_KHR_vulkan_memory_model]> {
    spirv.func @matrix_access_chain(%arg0: !spirv.ptr<!spirv.matrix<3 x vector<3xf32>>, Function>, %arg1: i32) -> !spirv.ptr<vector<3xf32>, Function> "None" {
      %0 = spirv.AccessChain %arg0[%arg1] : !spirv.ptr<!spirv.matrix<3 x vector<3xf32>>, Function>, i32 -> !spirv.ptr<vector<3xf32>, Function>
      spirv.ReturnValue %0 : !spirv.ptr<vector<3xf32>, Function>
    }
    spirv.func @matrix_times_scalar_1(%arg0: !spirv.matrix<3 x vector<3xf32>>, %arg1: f32) -> !spirv.matrix<3 x vector<3xf32>> "None" {
      %0 = spirv.MatrixTimesScalar %arg0, %arg1 : !spirv.matrix<3 x vector<3xf32>>, f32
      spirv.ReturnValue %0 : !spirv.matrix<3 x vector<3xf32>>
    }
    spirv.func @matrix_times_scalar_2(%arg0: !spirv.matrix<3 x vector<3xf16>>, %arg1: f16) -> !spirv.matrix<3 x vector<3xf16>> "None" {
      %0 = spirv.MatrixTimesScalar %arg0, %arg1 : !spirv.matrix<3 x vector<3xf16>>, f16
      spirv.ReturnValue %0 : !spirv.matrix<3 x vector<3xf16>>
    }
    spirv.func @matrix_times_scalar_3(%arg0: !spirv.coopmatrix<16x16xf16, Subgroup, MatrixAcc>, %arg1: f16) -> !spirv.coopmatrix<16x16xf16, Subgroup, MatrixAcc> "None" {
      %0 = spirv.MatrixTimesScalar %arg0, %arg1 : !spirv.coopmatrix<16x16xf16, Subgroup, MatrixAcc>, f16
      spirv.ReturnValue %0 : !spirv.coopmatrix<16x16xf16, Subgroup, MatrixAcc>
    }
    spirv.func @matrix_transpose_1(%arg0: !spirv.matrix<3 x vector<2xf32>>) -> !spirv.matrix<2 x vector<3xf32>> "None" {
      %0 = spirv.Transpose %arg0 : !spirv.matrix<3 x vector<2xf32>> -> !spirv.matrix<2 x vector<3xf32>>
      spirv.ReturnValue %0 : !spirv.matrix<2 x vector<3xf32>>
    }
    spirv.func @matrix_times_vector_1(%arg0: !spirv.matrix<3 x vector<4xf32>>, %arg1: vector<3xf32>) -> vector<4xf32> "None" {
      %0 = spirv.MatrixTimesVector %arg0, %arg1 : !spirv.matrix<3 x vector<4xf32>>, vector<3xf32> -> vector<4xf32>
      spirv.ReturnValue %0 : vector<4xf32>
    }
    spirv.func @vector_times_matrix_1(%arg0: vector<3xf32>, %arg1: !spirv.matrix<4 x vector<3xf32>>) -> vector<4xf32> "None" {
      %0 = spirv.VectorTimesMatrix %arg0, %arg1 : vector<3xf32>, !spirv.matrix<4 x vector<3xf32>> -> vector<4xf32>
      spirv.ReturnValue %0 : vector<4xf32>
    }
    spirv.func @outer_product_1(%arg0: vector<3xf32>, %arg1: vector<2xf32>) -> !spirv.matrix<2 x vector<3xf32>> "None" {
      %0 = spirv.OuterProduct %arg0, %arg1 : vector<3xf32>, vector<2xf32> -> !spirv.matrix<2 x vector<3xf32>>
      spirv.ReturnValue %0 : !spirv.matrix<2 x vector<3xf32>>
    }
    spirv.func @matrix_times_matrix_1(%arg0: !spirv.matrix<3 x vector<3xf32>>, %arg1: !spirv.matrix<3 x vector<3xf32>>) -> !spirv.matrix<3 x vector<3xf32>> "None" {
      %0 = spirv.MatrixTimesMatrix %arg0, %arg1 : !spirv.matrix<3 x vector<3xf32>>, !spirv.matrix<3 x vector<3xf32>> -> !spirv.matrix<3 x vector<3xf32>>
      spirv.ReturnValue %0 : !spirv.matrix<3 x vector<3xf32>>
    }
    spirv.func @matrix_times_matrix_2(%arg0: !spirv.matrix<3 x vector<2xf32>>, %arg1: !spirv.matrix<2 x vector<3xf32>>) -> !spirv.matrix<2 x vector<2xf32>> "None" {
      %0 = spirv.MatrixTimesMatrix %arg0, %arg1 : !spirv.matrix<3 x vector<2xf32>>, !spirv.matrix<2 x vector<3xf32>> -> !spirv.matrix<2 x vector<2xf32>>
      spirv.ReturnValue %0 : !spirv.matrix<2 x vector<2xf32>>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Physical64>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [Shader, Linkage, CooperativeMatrixKHR, VulkanMemoryModel, Float16, Addresses], [SPV_KHR_cooperative_matrix, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<!spirv.matrix<3 x vector<3xf32>>, Function>, i32) -> !spirv.ptr<vector<3xf32>, Function>, sym_name = "matrix_access_chain"}> ({
    ^bb0(%arg17: !spirv.ptr<!spirv.matrix<3 x vector<3xf32>>, Function>, %arg18: i32):
      %9 = "spirv.AccessChain"(%arg17, %arg18) : (!spirv.ptr<!spirv.matrix<3 x vector<3xf32>>, Function>, i32) -> !spirv.ptr<vector<3xf32>, Function>
      "spirv.ReturnValue"(%9) : (!spirv.ptr<vector<3xf32>, Function>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.matrix<3 x vector<3xf32>>, f32) -> !spirv.matrix<3 x vector<3xf32>>, sym_name = "matrix_times_scalar_1"}> ({
    ^bb0(%arg15: !spirv.matrix<3 x vector<3xf32>>, %arg16: f32):
      %8 = "spirv.MatrixTimesScalar"(%arg15, %arg16) : (!spirv.matrix<3 x vector<3xf32>>, f32) -> !spirv.matrix<3 x vector<3xf32>>
      "spirv.ReturnValue"(%8) : (!spirv.matrix<3 x vector<3xf32>>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.matrix<3 x vector<3xf16>>, f16) -> !spirv.matrix<3 x vector<3xf16>>, sym_name = "matrix_times_scalar_2"}> ({
    ^bb0(%arg13: !spirv.matrix<3 x vector<3xf16>>, %arg14: f16):
      %7 = "spirv.MatrixTimesScalar"(%arg13, %arg14) : (!spirv.matrix<3 x vector<3xf16>>, f16) -> !spirv.matrix<3 x vector<3xf16>>
      "spirv.ReturnValue"(%7) : (!spirv.matrix<3 x vector<3xf16>>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<16x16xf16, Subgroup, MatrixAcc>, f16) -> !spirv.coopmatrix<16x16xf16, Subgroup, MatrixAcc>, sym_name = "matrix_times_scalar_3"}> ({
    ^bb0(%arg11: !spirv.coopmatrix<16x16xf16, Subgroup, MatrixAcc>, %arg12: f16):
      %6 = "spirv.MatrixTimesScalar"(%arg11, %arg12) : (!spirv.coopmatrix<16x16xf16, Subgroup, MatrixAcc>, f16) -> !spirv.coopmatrix<16x16xf16, Subgroup, MatrixAcc>
      "spirv.ReturnValue"(%6) : (!spirv.coopmatrix<16x16xf16, Subgroup, MatrixAcc>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.matrix<3 x vector<2xf32>>) -> !spirv.matrix<2 x vector<3xf32>>, sym_name = "matrix_transpose_1"}> ({
    ^bb0(%arg10: !spirv.matrix<3 x vector<2xf32>>):
      %5 = "spirv.Transpose"(%arg10) : (!spirv.matrix<3 x vector<2xf32>>) -> !spirv.matrix<2 x vector<3xf32>>
      "spirv.ReturnValue"(%5) : (!spirv.matrix<2 x vector<3xf32>>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.matrix<3 x vector<4xf32>>, vector<3xf32>) -> vector<4xf32>, sym_name = "matrix_times_vector_1"}> ({
    ^bb0(%arg8: !spirv.matrix<3 x vector<4xf32>>, %arg9: vector<3xf32>):
      %4 = "spirv.MatrixTimesVector"(%arg8, %arg9) : (!spirv.matrix<3 x vector<4xf32>>, vector<3xf32>) -> vector<4xf32>
      "spirv.ReturnValue"(%4) : (vector<4xf32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xf32>, !spirv.matrix<4 x vector<3xf32>>) -> vector<4xf32>, sym_name = "vector_times_matrix_1"}> ({
    ^bb0(%arg6: vector<3xf32>, %arg7: !spirv.matrix<4 x vector<3xf32>>):
      %3 = "spirv.VectorTimesMatrix"(%arg6, %arg7) : (vector<3xf32>, !spirv.matrix<4 x vector<3xf32>>) -> vector<4xf32>
      "spirv.ReturnValue"(%3) : (vector<4xf32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<3xf32>, vector<2xf32>) -> !spirv.matrix<2 x vector<3xf32>>, sym_name = "outer_product_1"}> ({
    ^bb0(%arg4: vector<3xf32>, %arg5: vector<2xf32>):
      %2 = "spirv.OuterProduct"(%arg4, %arg5) : (vector<3xf32>, vector<2xf32>) -> !spirv.matrix<2 x vector<3xf32>>
      "spirv.ReturnValue"(%2) : (!spirv.matrix<2 x vector<3xf32>>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.matrix<3 x vector<3xf32>>, !spirv.matrix<3 x vector<3xf32>>) -> !spirv.matrix<3 x vector<3xf32>>, sym_name = "matrix_times_matrix_1"}> ({
    ^bb0(%arg2: !spirv.matrix<3 x vector<3xf32>>, %arg3: !spirv.matrix<3 x vector<3xf32>>):
      %1 = "spirv.MatrixTimesMatrix"(%arg2, %arg3) : (!spirv.matrix<3 x vector<3xf32>>, !spirv.matrix<3 x vector<3xf32>>) -> !spirv.matrix<3 x vector<3xf32>>
      "spirv.ReturnValue"(%1) : (!spirv.matrix<3 x vector<3xf32>>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.matrix<3 x vector<2xf32>>, !spirv.matrix<2 x vector<3xf32>>) -> !spirv.matrix<2 x vector<2xf32>>, sym_name = "matrix_times_matrix_2"}> ({
    ^bb0(%arg0: !spirv.matrix<3 x vector<2xf32>>, %arg1: !spirv.matrix<2 x vector<3xf32>>):
      %0 = "spirv.MatrixTimesMatrix"(%arg0, %arg1) : (!spirv.matrix<3 x vector<2xf32>>, !spirv.matrix<2 x vector<3xf32>>) -> !spirv.matrix<2 x vector<2xf32>>
      "spirv.ReturnValue"(%0) : (!spirv.matrix<2 x vector<2xf32>>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_24 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {

  spirv.SpecConstant @sc_i32_1 = 1 : i32

  spirv.func @use_composite() -> (i32) "None" {




    %0 = spirv.mlir.referenceof @sc_i32_1 : i32
    %1 = spirv.Constant 0 : i32
    %2 = spirv.SpecConstantOperation wraps "spirv.ISub"(%0, %1) : (i32, i32) -> i32

    %3 = spirv.SpecConstantOperation wraps "spirv.IMul"(%2, %2) : (i32, i32) -> i32

    // Make sure deserialization continues from the right place after creating
    // the previous op.
    spirv.ReturnValue %3 : i32
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.SpecConstant @sc_i32_1 = 1 : i32
    spirv.func @use_composite() -> i32 "None" {
      %0 = spirv.mlir.referenceof @sc_i32_1 : i32
      %cst0_i32 = spirv.Constant 0 : i32
      %1 = spirv.SpecConstantOperation wraps "spirv.ISub"(%0, %cst0_i32) : (i32, i32) -> i32
      %2 = spirv.SpecConstantOperation wraps "spirv.IMul"(%1, %1) : (i32, i32) -> i32
      spirv.ReturnValue %2 : i32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.SpecConstant"() <{default_value = 1 : i32, sym_name = "sc_i32_1"}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> i32, sym_name = "use_composite"}> ({
      %0 = "spirv.mlir.referenceof"() <{spec_const = @sc_i32_1}> : () -> i32
      %1 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      %2 = "spirv.SpecConstantOperation"() ({
        %5 = "spirv.ISub"(%0, %1) : (i32, i32) -> i32
        "spirv.mlir.yield"(%5) : (i32) -> ()
      }) : () -> i32
      %3 = "spirv.SpecConstantOperation"() ({
        %4 = "spirv.IMul"(%2, %2) : (i32, i32) -> i32
        "spirv.mlir.yield"(%4) : (i32) -> ()
      }) : () -> i32
      "spirv.ReturnValue"(%3) : (i32) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_25 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  spirv.func @composite_insert(%arg0 : !spirv.struct<(f32, !spirv.struct<(!spirv.array<4xf32>, f32)>)>, %arg1: !spirv.array<4xf32>) -> !spirv.struct<(f32, !spirv.struct<(!spirv.array<4xf32>, f32)>)> "None" {
    %0 = spirv.CompositeInsert %arg1, %arg0[1 : i32, 0 : i32] : !spirv.array<4xf32> into !spirv.struct<(f32, !spirv.struct<(!spirv.array<4xf32>, f32)>)>
    spirv.ReturnValue %0: !spirv.struct<(f32, !spirv.struct<(!spirv.array<4xf32>, f32)>)>
  }
  spirv.func @composite_construct_vector(%arg0: f32, %arg1: f32, %arg2 : f32) -> vector<3xf32> "None" {
    %0 = spirv.CompositeConstruct %arg0, %arg1, %arg2 : (f32, f32, f32) -> vector<3xf32>
    spirv.ReturnValue %0: vector<3xf32>
  }
  spirv.func @vector_dynamic_extract(%vec: vector<4xf32>, %id : i32) -> f32 "None" {
    %0 = spirv.VectorExtractDynamic %vec[%id] : vector<4xf32>, i32
    spirv.ReturnValue %0: f32
  }
  spirv.func @vector_dynamic_insert(%val: f32, %vec: vector<4xf32>, %id : i32) -> vector<4xf32> "None" {
    %0 = spirv.VectorInsertDynamic %val, %vec[%id] : vector<4xf32>, i32
    spirv.ReturnValue %0: vector<4xf32>
  }
  spirv.func @vector_shuffle(%vector1: vector<4xf32>, %vector2: vector<2xf32>) -> vector<3xf32> "None" {
    %0 = spirv.VectorShuffle [1: i32, 3: i32, 0xffffffff: i32] %vector1, %vector2 : vector<4xf32>, vector<2xf32> -> vector<3xf32>
    spirv.ReturnValue %0: vector<3xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.func @composite_insert(%arg0: !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>, %arg1: !spirv.array<4 x f32>) -> !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)> "None" {
      %0 = spirv.CompositeInsert %arg1, %arg0[1 : i32, 0 : i32] : !spirv.array<4 x f32> into !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>
      spirv.ReturnValue %0 : !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>
    }
    spirv.func @composite_construct_vector(%arg0: f32, %arg1: f32, %arg2: f32) -> vector<3xf32> "None" {
      %0 = spirv.CompositeConstruct %arg0, %arg1, %arg2 : (f32, f32, f32) -> vector<3xf32>
      spirv.ReturnValue %0 : vector<3xf32>
    }
    spirv.func @vector_dynamic_extract(%arg0: vector<4xf32>, %arg1: i32) -> f32 "None" {
      %0 = spirv.VectorExtractDynamic %arg0[%arg1] : vector<4xf32>, i32
      spirv.ReturnValue %0 : f32
    }
    spirv.func @vector_dynamic_insert(%arg0: f32, %arg1: vector<4xf32>, %arg2: i32) -> vector<4xf32> "None" {
      %0 = spirv.VectorInsertDynamic %arg0, %arg1[%arg2] : vector<4xf32>, i32
      spirv.ReturnValue %0 : vector<4xf32>
    }
    spirv.func @vector_shuffle(%arg0: vector<4xf32>, %arg1: vector<2xf32>) -> vector<3xf32> "None" {
      %0 = spirv.VectorShuffle [1 : i32, 3 : i32, -1 : i32] %arg0, %arg1 : vector<4xf32>, vector<2xf32> -> vector<3xf32>
      spirv.ReturnValue %0 : vector<3xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>, !spirv.array<4 x f32>) -> !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>, sym_name = "composite_insert"}> ({
    ^bb0(%arg10: !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>, %arg11: !spirv.array<4 x f32>):
      %4 = "spirv.CompositeInsert"(%arg11, %arg10) <{indices = [1 : i32, 0 : i32]}> : (!spirv.array<4 x f32>, !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>) -> !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>
      "spirv.ReturnValue"(%4) : (!spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32, f32) -> vector<3xf32>, sym_name = "composite_construct_vector"}> ({
    ^bb0(%arg7: f32, %arg8: f32, %arg9: f32):
      %3 = "spirv.CompositeConstruct"(%arg7, %arg8, %arg9) : (f32, f32, f32) -> vector<3xf32>
      "spirv.ReturnValue"(%3) : (vector<3xf32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>, i32) -> f32, sym_name = "vector_dynamic_extract"}> ({
    ^bb0(%arg5: vector<4xf32>, %arg6: i32):
      %2 = "spirv.VectorExtractDynamic"(%arg5, %arg6) : (vector<4xf32>, i32) -> f32
      "spirv.ReturnValue"(%2) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<4xf32>, i32) -> vector<4xf32>, sym_name = "vector_dynamic_insert"}> ({
    ^bb0(%arg2: f32, %arg3: vector<4xf32>, %arg4: i32):
      %1 = "spirv.VectorInsertDynamic"(%arg3, %arg2, %arg4) : (vector<4xf32>, f32, i32) -> vector<4xf32>
      "spirv.ReturnValue"(%1) : (vector<4xf32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>, vector<2xf32>) -> vector<3xf32>, sym_name = "vector_shuffle"}> ({
    ^bb0(%arg0: vector<4xf32>, %arg1: vector<2xf32>):
      %0 = "spirv.VectorShuffle"(%arg0, %arg1) <{components = [1 : i32, 3 : i32, -1 : i32]}> : (vector<4xf32>, vector<2xf32>) -> vector<3xf32>
      "spirv.ReturnValue"(%0) : (vector<3xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_26 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv DebugInfo: Multiple tosa ops with same locations
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.6, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_non_semantic_info]> {
  spirv.GlobalVariable @test_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<2x9x3x32xi16>, UniformConstant>
  spirv.GlobalVariable @test_res_0 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<2x9x3x32xi8>, UniformConstant>
  spirv.ARM.GraphEntryPoint @test, @test_arg_0, @test_res_0
  spirv.ARM.Graph @test(%arg0: !spirv.arm.tensor<2x9x3x32xi16> loc("tensor_0")) -> (!spirv.arm.tensor<2x9x3x32xi8>) attributes {entry_point = true} {
    %weight = spirv.ARM.GraphConstant {graph_constant_id = 0 : i32} : !spirv.arm.tensor<32x1x1x32xi8>
    %bias = spirv.ARM.GraphConstant {graph_constant_id = 1 : i32} : !spirv.arm.tensor<32xi64>
    %0 = spirv.Constant dense<0> : !spirv.arm.tensor<1xi16>
    %1 = spirv.Constant dense<0> : !spirv.arm.tensor<1xi8>
    %conv2d = spirv.Tosa.Conv2D pad = [0, 0, 0, 0], stride = [1, 1], dilation = [1, 1], acc_type = <INT48>, local_bound = false, %arg0, %weight, %bias, %0, %1  : !spirv.arm.tensor<2x9x3x32xi16>, !spirv.arm.tensor<32x1x1x32xi8>, !spirv.arm.tensor<32xi64>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<2x9x3x32xi64> loc("op_0")
    %multiplier = spirv.ARM.GraphConstant {graph_constant_id = 2 : i32} : !spirv.arm.tensor<1xi16>
    %shift = spirv.ARM.GraphConstant {graph_constant_id = 3 : i32} : !spirv.arm.tensor<1xi8>
    %5 = spirv.Constant dense<0> : !spirv.arm.tensor<1xi64>
    %6 = spirv.Constant dense<-4> : !spirv.arm.tensor<1xi8>
    %rescale = spirv.Tosa.Rescale scale32 = false, rounding_mode = <SingleRound>, per_channel = false, input_unsigned = false, output_unsigned = false, %conv2d, %multiplier, %shift, %5, %6 : !spirv.arm.tensor<2x9x3x32xi64>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi64>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<2x9x3x32xi8> loc("op_0")
    spirv.ARM.GraphOutputs %rescale : !spirv.arm.tensor<2x9x3x32xi8>
  } loc("graph_0")
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.6, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_non_semantic_info]> {
    spirv.GlobalVariable @test_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<2x9x3x32xi16>, UniformConstant>
    spirv.GlobalVariable @test_res_0 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<2x9x3x32xi8>, UniformConstant>
    spirv.ARM.GraphEntryPoint @test, @test_arg_0, @test_res_0
    spirv.ARM.Graph @test(%arg0: !spirv.arm.tensor<2x9x3x32xi16>) -> !spirv.arm.tensor<2x9x3x32xi8> attributes {entry_point = true} {
      %0 = spirv.ARM.GraphConstant {graph_constant_id = 0 : i32} : !spirv.arm.tensor<32x1x1x32xi8>
      %1 = spirv.ARM.GraphConstant {graph_constant_id = 1 : i32} : !spirv.arm.tensor<32xi64>
      %cst = spirv.Constant dense<0> : !spirv.arm.tensor<1xi16>
      %cst_0 = spirv.Constant dense<0> : !spirv.arm.tensor<1xi8>
      %2 = spirv.Tosa.Conv2D pad = [0, 0, 0, 0], stride = [1, 1], dilation = [1, 1], acc_type = <INT48>, local_bound = false, %arg0, %0, %1, %cst, %cst_0 : !spirv.arm.tensor<2x9x3x32xi16>, !spirv.arm.tensor<32x1x1x32xi8>, !spirv.arm.tensor<32xi64>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<2x9x3x32xi64>
      %3 = spirv.ARM.GraphConstant {graph_constant_id = 2 : i32} : !spirv.arm.tensor<1xi16>
      %4 = spirv.ARM.GraphConstant {graph_constant_id = 3 : i32} : !spirv.arm.tensor<1xi8>
      %cst_1 = spirv.Constant dense<0> : !spirv.arm.tensor<1xi64>
      %cst_2 = spirv.Constant dense<-4> : !spirv.arm.tensor<1xi8>
      %5 = spirv.Tosa.Rescale scale32 = false, rounding_mode = <SingleRound>, per_channel = false, input_unsigned = false, output_unsigned = false, %2, %3, %4, %cst_1, %cst_2 : !spirv.arm.tensor<2x9x3x32xi64>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi64>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<2x9x3x32xi8>
      spirv.ARM.GraphOutputs %5 : !spirv.arm.tensor<2x9x3x32xi8>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.6, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_non_semantic_info]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "test_arg_0", type = !spirv.ptr<!spirv.arm.tensor<2x9x3x32xi16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "test_res_0", type = !spirv.ptr<!spirv.arm.tensor<2x9x3x32xi8>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @test, interface = [@test_arg_0, @test_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{entry_point = true, function_type = (!spirv.arm.tensor<2x9x3x32xi16>) -> !spirv.arm.tensor<2x9x3x32xi8>, sym_name = "test"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<2x9x3x32xi16>):
      %0 = "spirv.ARM.GraphConstant"() <{graph_constant_id = 0 : i32}> : () -> !spirv.arm.tensor<32x1x1x32xi8>
      %1 = "spirv.ARM.GraphConstant"() <{graph_constant_id = 1 : i32}> : () -> !spirv.arm.tensor<32xi64>
      %2 = "spirv.Constant"() <{value = dense<0> : !spirv.arm.tensor<1xi16>}> : () -> !spirv.arm.tensor<1xi16>
      %3 = "spirv.Constant"() <{value = dense<0> : !spirv.arm.tensor<1xi8>}> : () -> !spirv.arm.tensor<1xi8>
      %4 = "spirv.Tosa.Conv2D"(%arg0, %0, %1, %2, %3) <{acc_type = #spirv.tosa_ext_acc_type<INT48>, dilation = dense<1> : !spirv.arm.tensor<2xi32>, local_bound = false, pad = dense<0> : !spirv.arm.tensor<4xi32>, stride = dense<1> : !spirv.arm.tensor<2xi32>}> : (!spirv.arm.tensor<2x9x3x32xi16>, !spirv.arm.tensor<32x1x1x32xi8>, !spirv.arm.tensor<32xi64>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<2x9x3x32xi64>
      %5 = "spirv.ARM.GraphConstant"() <{graph_constant_id = 2 : i32}> : () -> !spirv.arm.tensor<1xi16>
      %6 = "spirv.ARM.GraphConstant"() <{graph_constant_id = 3 : i32}> : () -> !spirv.arm.tensor<1xi8>
      %7 = "spirv.Constant"() <{value = dense<0> : !spirv.arm.tensor<1xi64>}> : () -> !spirv.arm.tensor<1xi64>
      %8 = "spirv.Constant"() <{value = dense<-4> : !spirv.arm.tensor<1xi8>}> : () -> !spirv.arm.tensor<1xi8>
      %9 = "spirv.Tosa.Rescale"(%4, %5, %6, %7, %8) <{input_unsigned = false, output_unsigned = false, per_channel = false, rounding_mode = #spirv.tosa_ext_rounding_mode_type<SingleRound>, scale32 = false}> : (!spirv.arm.tensor<2x9x3x32xi64>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi64>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<2x9x3x32xi8>
      "spirv.ARM.GraphOutputs"(%9) : (!spirv.arm.tensor<2x9x3x32xi8>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_27 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.LogicalEqual
//===----------------------------------------------------------------------===//

spirv.func @logical_equal_scalar(%arg0: i1, %arg1: i1) "None" {
  %0 = spirv.LogicalEqual %arg0, %arg1 : i1
  spirv.Return
}

spirv.func @logical_equal_vector(%arg0: vector<4xi1>, %arg1: vector<4xi1>) "None" {
  %0 = spirv.LogicalEqual %arg0, %arg1 : vector<4xi1>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.LogicalNotEqual
//===----------------------------------------------------------------------===//

spirv.func @logical_not_equal_scalar(%arg0: i1, %arg1: i1) "None" {
  %0 = spirv.LogicalNotEqual %arg0, %arg1 : i1
  spirv.Return
}

spirv.func @logical_not_equal_vector(%arg0: vector<4xi1>, %arg1: vector<4xi1>) "None" {
  %0 = spirv.LogicalNotEqual %arg0, %arg1 : vector<4xi1>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.LogicalNot
//===----------------------------------------------------------------------===//

spirv.func @logical_not_scalar(%arg0: i1) "None" {
  %0 = spirv.LogicalNot %arg0 : i1
  spirv.Return
}

spirv.func @logical_not_vector(%arg0: vector<4xi1>) "None" {
  %0 = spirv.LogicalNot %arg0 : vector<4xi1>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.LogicalAnd
//===----------------------------------------------------------------------===//

spirv.func @logical_and_scalar(%arg0: i1, %arg1: i1) "None" {
  %0 = spirv.LogicalAnd %arg0, %arg1 : i1
  spirv.Return
}

spirv.func @logical_and_vector(%arg0: vector<4xi1>, %arg1: vector<4xi1>) "None" {
  %0 = spirv.LogicalAnd %arg0, %arg1 : vector<4xi1>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.LogicalOr
//===----------------------------------------------------------------------===//

spirv.func @logical_or_scalar(%arg0: i1, %arg1: i1) "None" {
  %0 = spirv.LogicalOr %arg0, %arg1 : i1
  spirv.Return
}

spirv.func @logical_or_vector(%arg0: vector<4xi1>, %arg1: vector<4xi1>) "None" {
  %0 = spirv.LogicalOr %arg0, %arg1 : vector<4xi1>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.Ordered
//===----------------------------------------------------------------------===//

spirv.func @ordered_scalar(%arg0: f32, %arg1: f32) "None" {
  %0 = spirv.Ordered %arg0, %arg1 : f32
  spirv.Return
}

spirv.func @ordered_vector(%arg0: vector<4xf32>, %arg1: vector<4xf32>) "None" {
  %0 = spirv.Ordered %arg0, %arg1 : vector<4xf32>
  spirv.Return
}

//===----------------------------------------------------------------------===//
// spirv.Unordered
//===----------------------------------------------------------------------===//

spirv.func @unordered_scalar(%arg0: f32, %arg1: f32) "None" {
  %0 = spirv.Unordered %arg0, %arg1 : f32
  spirv.Return
}

spirv.func @unordered_vector(%arg0: vector<4xf32>, %arg1: vector<4xf32>) "None" {
  %0 = spirv.Unordered %arg0, %arg1 : vector<4xf32>
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @logical_equal_scalar(%arg0: i1, %arg1: i1) "None" {
    %0 = spirv.LogicalEqual %arg0, %arg1 : i1
    spirv.Return
  }
  spirv.func @logical_equal_vector(%arg0: vector<4xi1>, %arg1: vector<4xi1>) "None" {
    %0 = spirv.LogicalEqual %arg0, %arg1 : vector<4xi1>
    spirv.Return
  }
  spirv.func @logical_not_equal_scalar(%arg0: i1, %arg1: i1) "None" {
    %0 = spirv.LogicalNotEqual %arg0, %arg1 : i1
    spirv.Return
  }
  spirv.func @logical_not_equal_vector(%arg0: vector<4xi1>, %arg1: vector<4xi1>) "None" {
    %0 = spirv.LogicalNotEqual %arg0, %arg1 : vector<4xi1>
    spirv.Return
  }
  spirv.func @logical_not_scalar(%arg0: i1) "None" {
    %0 = spirv.LogicalNot %arg0 : i1
    spirv.Return
  }
  spirv.func @logical_not_vector(%arg0: vector<4xi1>) "None" {
    %0 = spirv.LogicalNot %arg0 : vector<4xi1>
    spirv.Return
  }
  spirv.func @logical_and_scalar(%arg0: i1, %arg1: i1) "None" {
    %0 = spirv.LogicalAnd %arg0, %arg1 : i1
    spirv.Return
  }
  spirv.func @logical_and_vector(%arg0: vector<4xi1>, %arg1: vector<4xi1>) "None" {
    %0 = spirv.LogicalAnd %arg0, %arg1 : vector<4xi1>
    spirv.Return
  }
  spirv.func @logical_or_scalar(%arg0: i1, %arg1: i1) "None" {
    %0 = spirv.LogicalOr %arg0, %arg1 : i1
    spirv.Return
  }
  spirv.func @logical_or_vector(%arg0: vector<4xi1>, %arg1: vector<4xi1>) "None" {
    %0 = spirv.LogicalOr %arg0, %arg1 : vector<4xi1>
    spirv.Return
  }
  spirv.func @ordered_scalar(%arg0: f32, %arg1: f32) "None" {
    %0 = spirv.Ordered %arg0, %arg1 : f32
    spirv.Return
  }
  spirv.func @ordered_vector(%arg0: vector<4xf32>, %arg1: vector<4xf32>) "None" {
    %0 = spirv.Ordered %arg0, %arg1 : vector<4xf32>
    spirv.Return
  }
  spirv.func @unordered_scalar(%arg0: f32, %arg1: f32) "None" {
    %0 = spirv.Unordered %arg0, %arg1 : f32
    spirv.Return
  }
  spirv.func @unordered_vector(%arg0: vector<4xf32>, %arg1: vector<4xf32>) "None" {
    %0 = spirv.Unordered %arg0, %arg1 : vector<4xf32>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1, i1) -> (), sym_name = "logical_equal_scalar"}> ({
  ^bb0(%arg24: i1, %arg25: i1):
    %13 = "spirv.LogicalEqual"(%arg24, %arg25) : (i1, i1) -> i1
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi1>, vector<4xi1>) -> (), sym_name = "logical_equal_vector"}> ({
  ^bb0(%arg22: vector<4xi1>, %arg23: vector<4xi1>):
    %12 = "spirv.LogicalEqual"(%arg22, %arg23) : (vector<4xi1>, vector<4xi1>) -> vector<4xi1>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1, i1) -> (), sym_name = "logical_not_equal_scalar"}> ({
  ^bb0(%arg20: i1, %arg21: i1):
    %11 = "spirv.LogicalNotEqual"(%arg20, %arg21) : (i1, i1) -> i1
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi1>, vector<4xi1>) -> (), sym_name = "logical_not_equal_vector"}> ({
  ^bb0(%arg18: vector<4xi1>, %arg19: vector<4xi1>):
    %10 = "spirv.LogicalNotEqual"(%arg18, %arg19) : (vector<4xi1>, vector<4xi1>) -> vector<4xi1>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> (), sym_name = "logical_not_scalar"}> ({
  ^bb0(%arg17: i1):
    %9 = "spirv.LogicalNot"(%arg17) : (i1) -> i1
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi1>) -> (), sym_name = "logical_not_vector"}> ({
  ^bb0(%arg16: vector<4xi1>):
    %8 = "spirv.LogicalNot"(%arg16) : (vector<4xi1>) -> vector<4xi1>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1, i1) -> (), sym_name = "logical_and_scalar"}> ({
  ^bb0(%arg14: i1, %arg15: i1):
    %7 = "spirv.LogicalAnd"(%arg14, %arg15) : (i1, i1) -> i1
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi1>, vector<4xi1>) -> (), sym_name = "logical_and_vector"}> ({
  ^bb0(%arg12: vector<4xi1>, %arg13: vector<4xi1>):
    %6 = "spirv.LogicalAnd"(%arg12, %arg13) : (vector<4xi1>, vector<4xi1>) -> vector<4xi1>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1, i1) -> (), sym_name = "logical_or_scalar"}> ({
  ^bb0(%arg10: i1, %arg11: i1):
    %5 = "spirv.LogicalOr"(%arg10, %arg11) : (i1, i1) -> i1
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi1>, vector<4xi1>) -> (), sym_name = "logical_or_vector"}> ({
  ^bb0(%arg8: vector<4xi1>, %arg9: vector<4xi1>):
    %4 = "spirv.LogicalOr"(%arg8, %arg9) : (vector<4xi1>, vector<4xi1>) -> vector<4xi1>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32) -> (), sym_name = "ordered_scalar"}> ({
  ^bb0(%arg6: f32, %arg7: f32):
    %3 = "spirv.Ordered"(%arg6, %arg7) : (f32, f32) -> i1
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>, vector<4xf32>) -> (), sym_name = "ordered_vector"}> ({
  ^bb0(%arg4: vector<4xf32>, %arg5: vector<4xf32>):
    %2 = "spirv.Ordered"(%arg4, %arg5) : (vector<4xf32>, vector<4xf32>) -> vector<4xi1>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32) -> (), sym_name = "unordered_scalar"}> ({
  ^bb0(%arg2: f32, %arg3: f32):
    %1 = "spirv.Unordered"(%arg2, %arg3) : (f32, f32) -> i1
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>, vector<4xf32>) -> (), sym_name = "unordered_vector"}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: vector<4xf32>):
    %0 = "spirv.Unordered"(%arg0, %arg1) : (vector<4xf32>, vector<4xf32>) -> vector<4xi1>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_28 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  spirv.func @ret() -> () "None" {
    spirv.Return
  }

  spirv.func @ret_val() -> (i32) "None" {
    %0 = spirv.Variable : !spirv.ptr<i32, Function>
    %1 = spirv.Load "Function" %0 : i32
    spirv.ReturnValue %1 : i32
  }

  spirv.func @unreachable() "None" {
    spirv.Return
  ^bb1:
    // Unreachable blocks will be dropped during serialization.
    spirv.Unreachable
  }

  spirv.func @kill() -> () "None" {
    spirv.Kill
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.func @ret() "None" {
      spirv.Return
    }
    spirv.func @ret_val() -> i32 "None" {
      %0 = spirv.Variable : !spirv.ptr<i32, Function>
      %1 = spirv.Load "Function" %0 : i32
      spirv.ReturnValue %1 : i32
    }
    spirv.func @unreachable() "None" {
      spirv.Return
    ^bb1:  // no predecessors
      spirv.Unreachable
    }
    spirv.func @kill() "None" {
      spirv.Kill
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "ret"}> ({
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> i32, sym_name = "ret_val"}> ({
      %0 = "spirv.Variable"() <{storage_class = #spirv.storage_class<Function>}> : () -> !spirv.ptr<i32, Function>
      %1 = "spirv.Load"(%0) : (!spirv.ptr<i32, Function>) -> i32
      "spirv.ReturnValue"(%1) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "unreachable"}> ({
      "spirv.Return"() : () -> ()
    ^bb1:  // no predecessors
      "spirv.Unreachable"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "kill"}> ({
      "spirv.Kill"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_29 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.TransposeConv2D - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @transposeconv2d_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x13x33x3xi16>, UniformConstant>
  spirv.GlobalVariable @transposeconv2d_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<11x1x3x3xi8>, UniformConstant>
  spirv.GlobalVariable @transposeconv2d_int_arg_2 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<1xi64>, UniformConstant>
  spirv.GlobalVariable @transposeconv2d_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<1x13x35x11xi64>, UniformConstant>
  spirv.ARM.GraphEntryPoint @transposeconv2d_int, @transposeconv2d_int_arg_0, @transposeconv2d_int_arg_1, @transposeconv2d_int_arg_2, @transposeconv2d_int_res_0
  spirv.ARM.Graph @transposeconv2d_int(%arg0: !spirv.arm.tensor<1x13x33x3xi16>, %arg1: !spirv.arm.tensor<11x1x3x3xi8>, %arg2: !spirv.arm.tensor<1xi64>) -> (!spirv.arm.tensor<1x13x35x11xi64>) {
    %4 = spirv.Constant dense<0> : !spirv.arm.tensor<1xi16>
    %5 = spirv.Constant dense<88> : !spirv.arm.tensor<1xi8>
    %6 = spirv.Tosa.TransposeConv2D out_pad = [0, 0, 0, 0], stride = [1, 1], acc_type = <INT48>, local_bound = false, %arg0, %arg1, %arg2, %4, %5 : !spirv.arm.tensor<1x13x33x3xi16>, !spirv.arm.tensor<11x1x3x3xi8>, !spirv.arm.tensor<1xi64>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<1x13x35x11xi64>
    spirv.ARM.GraphOutputs %6 : !spirv.arm.tensor<1x13x35x11xi64>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @transposeconv2d_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x13x33x3xi16>, UniformConstant>
    spirv.GlobalVariable @transposeconv2d_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<11x1x3x3xi8>, UniformConstant>
    spirv.GlobalVariable @transposeconv2d_int_arg_2 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<1xi64>, UniformConstant>
    spirv.GlobalVariable @transposeconv2d_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<1x13x35x11xi64>, UniformConstant>
    spirv.ARM.GraphEntryPoint @transposeconv2d_int, @transposeconv2d_int_arg_0, @transposeconv2d_int_arg_1, @transposeconv2d_int_arg_2, @transposeconv2d_int_res_0
    spirv.ARM.Graph @transposeconv2d_int(%arg0: !spirv.arm.tensor<1x13x33x3xi16>, %arg1: !spirv.arm.tensor<11x1x3x3xi8>, %arg2: !spirv.arm.tensor<1xi64>) -> !spirv.arm.tensor<1x13x35x11xi64> {
      %cst = spirv.Constant dense<0> : !spirv.arm.tensor<1xi16>
      %cst_0 = spirv.Constant dense<88> : !spirv.arm.tensor<1xi8>
      %0 = spirv.Tosa.TransposeConv2D out_pad = [0, 0, 0, 0], stride = [1, 1], acc_type = <INT48>, local_bound = false, %arg0, %arg1, %arg2, %cst, %cst_0 : !spirv.arm.tensor<1x13x33x3xi16>, !spirv.arm.tensor<11x1x3x3xi8>, !spirv.arm.tensor<1xi64>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<1x13x35x11xi64>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<1x13x35x11xi64>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "transposeconv2d_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<1x13x33x3xi16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "transposeconv2d_int_arg_1", type = !spirv.ptr<!spirv.arm.tensor<11x1x3x3xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 2 : i32, descriptor_set = 0 : i32, sym_name = "transposeconv2d_int_arg_2", type = !spirv.ptr<!spirv.arm.tensor<1xi64>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "transposeconv2d_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<1x13x35x11xi64>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @transposeconv2d_int, interface = [@transposeconv2d_int_arg_0, @transposeconv2d_int_arg_1, @transposeconv2d_int_arg_2, @transposeconv2d_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x13x33x3xi16>, !spirv.arm.tensor<11x1x3x3xi8>, !spirv.arm.tensor<1xi64>) -> !spirv.arm.tensor<1x13x35x11xi64>, sym_name = "transposeconv2d_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<1x13x33x3xi16>, %arg1: !spirv.arm.tensor<11x1x3x3xi8>, %arg2: !spirv.arm.tensor<1xi64>):
      %0 = "spirv.Constant"() <{value = dense<0> : !spirv.arm.tensor<1xi16>}> : () -> !spirv.arm.tensor<1xi16>
      %1 = "spirv.Constant"() <{value = dense<88> : !spirv.arm.tensor<1xi8>}> : () -> !spirv.arm.tensor<1xi8>
      %2 = "spirv.Tosa.TransposeConv2D"(%arg0, %arg1, %arg2, %0, %1) <{acc_type = #spirv.tosa_ext_acc_type<INT48>, local_bound = false, out_pad = dense<0> : !spirv.arm.tensor<4xi32>, stride = dense<1> : !spirv.arm.tensor<2xi32>}> : (!spirv.arm.tensor<1x13x33x3xi16>, !spirv.arm.tensor<11x1x3x3xi8>, !spirv.arm.tensor<1xi64>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<1x13x35x11xi64>
      "spirv.ARM.GraphOutputs"(%2) : (!spirv.arm.tensor<1x13x35x11xi64>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_30 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.2, [Shader], []> {
  spirv.SpecConstant @x = 3 : i32
  spirv.SpecConstant @y = 4 : i32
  spirv.SpecConstant @z = 5 : i32
  spirv.func @foo() -> () "None" {
    spirv.Return
  }
  spirv.EntryPoint "GLCompute" @foo
  spirv.ExecutionModeId @foo "LocalSizeId" @x, @y, @z
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.2, [Shader], []> {
    spirv.SpecConstant @x = 3 : i32
    spirv.SpecConstant @y = 4 : i32
    spirv.SpecConstant @z = 5 : i32
    spirv.func @foo() "None" {
      spirv.Return
    }
    spirv.EntryPoint "GLCompute" @foo
    spirv.ExecutionModeId @foo "LocalSizeId" @x, @y, @z
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.2, [Shader], []>}> ({
    "spirv.SpecConstant"() <{default_value = 3 : i32, sym_name = "x"}> : () -> ()
    "spirv.SpecConstant"() <{default_value = 4 : i32, sym_name = "y"}> : () -> ()
    "spirv.SpecConstant"() <{default_value = 5 : i32, sym_name = "z"}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "foo"}> ({
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @foo, interface = []}> : () -> ()
    "spirv.ExecutionModeId"() <{execution_mode = #spirv.execution_mode<LocalSizeId>, fn = @foo, values = [@x, @y, @z]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_31 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.LogicalNot - PRO-INT or PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @logicalnot_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<54x26x10xi1>, UniformConstant>
  spirv.GlobalVariable @logicalnot_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<54x26x10xi1>, UniformConstant>
  spirv.ARM.GraphEntryPoint @logicalnot_any, @logicalnot_any_arg_0, @logicalnot_any_res_0
  spirv.ARM.Graph @logicalnot_any(%arg0: !spirv.arm.tensor<54x26x10xi1>) -> (!spirv.arm.tensor<54x26x10xi1>) {
    %0 = spirv.Tosa.LogicalNot %arg0 : !spirv.arm.tensor<54x26x10xi1> -> !spirv.arm.tensor<54x26x10xi1>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<54x26x10xi1>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @logicalnot_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<54x26x10xi1>, UniformConstant>
    spirv.GlobalVariable @logicalnot_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<54x26x10xi1>, UniformConstant>
    spirv.ARM.GraphEntryPoint @logicalnot_any, @logicalnot_any_arg_0, @logicalnot_any_res_0
    spirv.ARM.Graph @logicalnot_any(%arg0: !spirv.arm.tensor<54x26x10xi1>) -> !spirv.arm.tensor<54x26x10xi1> {
      %0 = spirv.Tosa.LogicalNot %arg0 : !spirv.arm.tensor<54x26x10xi1> -> !spirv.arm.tensor<54x26x10xi1>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<54x26x10xi1>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "logicalnot_any_arg_0", type = !spirv.ptr<!spirv.arm.tensor<54x26x10xi1>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "logicalnot_any_res_0", type = !spirv.ptr<!spirv.arm.tensor<54x26x10xi1>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @logicalnot_any, interface = [@logicalnot_any_arg_0, @logicalnot_any_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<54x26x10xi1>) -> !spirv.arm.tensor<54x26x10xi1>, sym_name = "logicalnot_any"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<54x26x10xi1>):
      %0 = "spirv.Tosa.LogicalNot"(%arg0) : (!spirv.arm.tensor<54x26x10xi1>) -> !spirv.arm.tensor<54x26x10xi1>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<54x26x10xi1>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_32 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Tile - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @tile_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<31x19x5xf16>, UniformConstant>
  spirv.GlobalVariable @tile_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<62x57x10xf16>, UniformConstant>
  spirv.ARM.GraphEntryPoint @tile_fp, @tile_fp_arg_0, @tile_fp_res_0
  spirv.ARM.Graph @tile_fp(%arg0: !spirv.arm.tensor<31x19x5xf16>) -> (!spirv.arm.tensor<62x57x10xf16>) {
    %0 = spirv.Constant dense<[2, 3, 2]> : !spirv.arm.tensor<3xi32>
    %1 = spirv.Tosa.Tile %arg0, %0 : !spirv.arm.tensor<31x19x5xf16>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<62x57x10xf16>
    spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<62x57x10xf16>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @tile_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<31x19x5xf16>, UniformConstant>
    spirv.GlobalVariable @tile_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<62x57x10xf16>, UniformConstant>
    spirv.ARM.GraphEntryPoint @tile_fp, @tile_fp_arg_0, @tile_fp_res_0
    spirv.ARM.Graph @tile_fp(%arg0: !spirv.arm.tensor<31x19x5xf16>) -> !spirv.arm.tensor<62x57x10xf16> {
      %cst = spirv.Constant dense<[2, 3, 2]> : !spirv.arm.tensor<3xi32>
      %0 = spirv.Tosa.Tile %arg0, %cst : !spirv.arm.tensor<31x19x5xf16>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<62x57x10xf16>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<62x57x10xf16>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "tile_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<31x19x5xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "tile_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<62x57x10xf16>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @tile_fp, interface = [@tile_fp_arg_0, @tile_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<31x19x5xf16>) -> !spirv.arm.tensor<62x57x10xf16>, sym_name = "tile_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<31x19x5xf16>):
      %0 = "spirv.Constant"() <{value = dense<[2, 3, 2]> : !spirv.arm.tensor<3xi32>}> : () -> !spirv.arm.tensor<3xi32>
      %1 = "spirv.Tosa.Tile"(%arg0, %0) : (!spirv.arm.tensor<31x19x5xf16>, !spirv.arm.tensor<3xi32>) -> !spirv.arm.tensor<62x57x10xf16>
      "spirv.ARM.GraphOutputs"(%1) : (!spirv.arm.tensor<62x57x10xf16>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_33 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Reshape - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @reshape_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x2x7x2xf32>, UniformConstant>
  spirv.GlobalVariable @reshape_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<2x1x14xf32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @reshape_fp, @reshape_fp_arg_0, @reshape_fp_res_0
  spirv.ARM.Graph @reshape_fp(%arg0: !spirv.arm.tensor<1x2x7x2xf32>) -> (!spirv.arm.tensor<2x1x14xf32>) {
    %0 = spirv.Constant dense<[2, 1, 14]> : !spirv.arm.tensor<3xi32>
    %1 = spirv.Tosa.Reshape %arg0, %0 : !spirv.arm.tensor<1x2x7x2xf32>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<2x1x14xf32>
    spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<2x1x14xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @reshape_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x2x7x2xf32>, UniformConstant>
    spirv.GlobalVariable @reshape_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<2x1x14xf32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @reshape_fp, @reshape_fp_arg_0, @reshape_fp_res_0
    spirv.ARM.Graph @reshape_fp(%arg0: !spirv.arm.tensor<1x2x7x2xf32>) -> !spirv.arm.tensor<2x1x14xf32> {
      %cst = spirv.Constant dense<[2, 1, 14]> : !spirv.arm.tensor<3xi32>
      %0 = spirv.Tosa.Reshape %arg0, %cst : !spirv.arm.tensor<1x2x7x2xf32>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<2x1x14xf32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<2x1x14xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "reshape_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<1x2x7x2xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "reshape_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<2x1x14xf32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @reshape_fp, interface = [@reshape_fp_arg_0, @reshape_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x2x7x2xf32>) -> !spirv.arm.tensor<2x1x14xf32>, sym_name = "reshape_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<1x2x7x2xf32>):
      %0 = "spirv.Constant"() <{value = dense<[2, 1, 14]> : !spirv.arm.tensor<3xi32>}> : () -> !spirv.arm.tensor<3xi32>
      %1 = "spirv.Tosa.Reshape"(%arg0, %0) : (!spirv.arm.tensor<1x2x7x2xf32>, !spirv.arm.tensor<3xi32>) -> !spirv.arm.tensor<2x1x14xf32>
      "spirv.ARM.GraphOutputs"(%1) : (!spirv.arm.tensor<2x1x14xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_34 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Table - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @table_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<3x2x15x7xi8>, UniformConstant>
  spirv.GlobalVariable @table_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<3x2x15x7xi8>, UniformConstant>
  spirv.ARM.GraphEntryPoint @table_int, @table_int_arg_0, @table_int_res_0
  spirv.ARM.Graph @table_int(%arg0: !spirv.arm.tensor<3x2x15x7xi8>) -> (!spirv.arm.tensor<3x2x15x7xi8>) {
    %0 = spirv.ARM.GraphConstant {graph_constant_id = 0 : i32} : !spirv.arm.tensor<256xi8>
    %1 = spirv.Tosa.Table %arg0, %0 : !spirv.arm.tensor<3x2x15x7xi8>, !spirv.arm.tensor<256xi8> -> !spirv.arm.tensor<3x2x15x7xi8>
    spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<3x2x15x7xi8>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @table_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<3x2x15x7xi8>, UniformConstant>
    spirv.GlobalVariable @table_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<3x2x15x7xi8>, UniformConstant>
    spirv.ARM.GraphEntryPoint @table_int, @table_int_arg_0, @table_int_res_0
    spirv.ARM.Graph @table_int(%arg0: !spirv.arm.tensor<3x2x15x7xi8>) -> !spirv.arm.tensor<3x2x15x7xi8> {
      %0 = spirv.ARM.GraphConstant {graph_constant_id = 0 : i32} : !spirv.arm.tensor<256xi8>
      %1 = spirv.Tosa.Table %arg0, %0 : !spirv.arm.tensor<3x2x15x7xi8>, !spirv.arm.tensor<256xi8> -> !spirv.arm.tensor<3x2x15x7xi8>
      spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<3x2x15x7xi8>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "table_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<3x2x15x7xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "table_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<3x2x15x7xi8>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @table_int, interface = [@table_int_arg_0, @table_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<3x2x15x7xi8>) -> !spirv.arm.tensor<3x2x15x7xi8>, sym_name = "table_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<3x2x15x7xi8>):
      %0 = "spirv.ARM.GraphConstant"() <{graph_constant_id = 0 : i32}> : () -> !spirv.arm.tensor<256xi8>
      %1 = "spirv.Tosa.Table"(%arg0, %0) : (!spirv.arm.tensor<3x2x15x7xi8>, !spirv.arm.tensor<256xi8>) -> !spirv.arm.tensor<3x2x15x7xi8>
      "spirv.ARM.GraphOutputs"(%1) : (!spirv.arm.tensor<3x2x15x7xi8>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_35 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Pad - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @pad_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<4x7xi8>, UniformConstant>
  spirv.GlobalVariable @pad_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<21x19xi8>, UniformConstant>
  spirv.ARM.GraphEntryPoint @pad_int, @pad_int_arg_0, @pad_int_res_0
  spirv.ARM.Graph @pad_int(%arg0: !spirv.arm.tensor<4x7xi8>) -> (!spirv.arm.tensor<21x19xi8>) {
    %0 = spirv.Constant dense<[10, 7, 6, 6]> : !spirv.arm.tensor<4xi32>
    %1 = spirv.Constant dense<-76> : !spirv.arm.tensor<1xi8>
    %2 = spirv.Tosa.Pad %arg0, %0, %1 : !spirv.arm.tensor<4x7xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<21x19xi8>
    spirv.ARM.GraphOutputs %2 : !spirv.arm.tensor<21x19xi8>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @pad_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<4x7xi8>, UniformConstant>
    spirv.GlobalVariable @pad_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<21x19xi8>, UniformConstant>
    spirv.ARM.GraphEntryPoint @pad_int, @pad_int_arg_0, @pad_int_res_0
    spirv.ARM.Graph @pad_int(%arg0: !spirv.arm.tensor<4x7xi8>) -> !spirv.arm.tensor<21x19xi8> {
      %cst = spirv.Constant dense<[10, 7, 6, 6]> : !spirv.arm.tensor<4xi32>
      %cst_0 = spirv.Constant dense<-76> : !spirv.arm.tensor<1xi8>
      %0 = spirv.Tosa.Pad %arg0, %cst, %cst_0 : !spirv.arm.tensor<4x7xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<21x19xi8>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<21x19xi8>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "pad_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<4x7xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "pad_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<21x19xi8>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @pad_int, interface = [@pad_int_arg_0, @pad_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<4x7xi8>) -> !spirv.arm.tensor<21x19xi8>, sym_name = "pad_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<4x7xi8>):
      %0 = "spirv.Constant"() <{value = dense<[10, 7, 6, 6]> : !spirv.arm.tensor<4xi32>}> : () -> !spirv.arm.tensor<4xi32>
      %1 = "spirv.Constant"() <{value = dense<-76> : !spirv.arm.tensor<1xi8>}> : () -> !spirv.arm.tensor<1xi8>
      %2 = "spirv.Tosa.Pad"(%arg0, %0, %1) : (!spirv.arm.tensor<4x7xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<21x19xi8>
      "spirv.ARM.GraphOutputs"(%2) : (!spirv.arm.tensor<21x19xi8>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_36 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Slice - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @slice_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<32x19x41xi8>, UniformConstant>
  spirv.GlobalVariable @slice_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<21x5x2xi8>, UniformConstant>
  spirv.ARM.GraphEntryPoint @slice_int, @slice_int_arg_0, @slice_int_res_0
  spirv.ARM.Graph @slice_int(%arg0: !spirv.arm.tensor<32x19x41xi8>) -> (!spirv.arm.tensor<21x5x2xi8>) {
    %0 = spirv.Constant dense<[8, 11, 39]> : !spirv.arm.tensor<3xi32>
    %1 = spirv.Constant dense<[21, 5, 2]> : !spirv.arm.tensor<3xi32>
    %2 = spirv.Tosa.Slice %arg0, %0, %1 : !spirv.arm.tensor<32x19x41xi8>, !spirv.arm.tensor<3xi32>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<21x5x2xi8>
    spirv.ARM.GraphOutputs %2 : !spirv.arm.tensor<21x5x2xi8>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @slice_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<32x19x41xi8>, UniformConstant>
    spirv.GlobalVariable @slice_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<21x5x2xi8>, UniformConstant>
    spirv.ARM.GraphEntryPoint @slice_int, @slice_int_arg_0, @slice_int_res_0
    spirv.ARM.Graph @slice_int(%arg0: !spirv.arm.tensor<32x19x41xi8>) -> !spirv.arm.tensor<21x5x2xi8> {
      %cst = spirv.Constant dense<[8, 11, 39]> : !spirv.arm.tensor<3xi32>
      %cst_0 = spirv.Constant dense<[21, 5, 2]> : !spirv.arm.tensor<3xi32>
      %0 = spirv.Tosa.Slice %arg0, %cst, %cst_0 : !spirv.arm.tensor<32x19x41xi8>, !spirv.arm.tensor<3xi32>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<21x5x2xi8>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<21x5x2xi8>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "slice_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<32x19x41xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "slice_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<21x5x2xi8>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @slice_int, interface = [@slice_int_arg_0, @slice_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<32x19x41xi8>) -> !spirv.arm.tensor<21x5x2xi8>, sym_name = "slice_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<32x19x41xi8>):
      %0 = "spirv.Constant"() <{value = dense<[8, 11, 39]> : !spirv.arm.tensor<3xi32>}> : () -> !spirv.arm.tensor<3xi32>
      %1 = "spirv.Constant"() <{value = dense<[21, 5, 2]> : !spirv.arm.tensor<3xi32>}> : () -> !spirv.arm.tensor<3xi32>
      %2 = "spirv.Tosa.Slice"(%arg0, %0, %1) : (!spirv.arm.tensor<32x19x41xi8>, !spirv.arm.tensor<3xi32>, !spirv.arm.tensor<3xi32>) -> !spirv.arm.tensor<21x5x2xi8>
      "spirv.ARM.GraphOutputs"(%2) : (!spirv.arm.tensor<21x5x2xi8>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_37 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Negate - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @negate_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<3x1x65540x1xi8>, UniformConstant>
  spirv.GlobalVariable @negate_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<3x1x65540x1xi8>, UniformConstant>
  spirv.ARM.GraphEntryPoint @negate_int, @negate_int_arg_0, @negate_int_res_0
  spirv.ARM.Graph @negate_int(%arg0: !spirv.arm.tensor<3x1x65540x1xi8>) -> (!spirv.arm.tensor<3x1x65540x1xi8>) {
    %0 = spirv.Constant dense<111> : !spirv.arm.tensor<1xi8>
    %1 = spirv.Constant dense<-32> : !spirv.arm.tensor<1xi8>
    %2 = spirv.Tosa.Negate %arg0, %0, %1 : !spirv.arm.tensor<3x1x65540x1xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<3x1x65540x1xi8>
    spirv.ARM.GraphOutputs %2 : !spirv.arm.tensor<3x1x65540x1xi8>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @negate_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<3x1x65540x1xi8>, UniformConstant>
    spirv.GlobalVariable @negate_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<3x1x65540x1xi8>, UniformConstant>
    spirv.ARM.GraphEntryPoint @negate_int, @negate_int_arg_0, @negate_int_res_0
    spirv.ARM.Graph @negate_int(%arg0: !spirv.arm.tensor<3x1x65540x1xi8>) -> !spirv.arm.tensor<3x1x65540x1xi8> {
      %cst = spirv.Constant dense<111> : !spirv.arm.tensor<1xi8>
      %cst_0 = spirv.Constant dense<-32> : !spirv.arm.tensor<1xi8>
      %0 = spirv.Tosa.Negate %arg0, %cst, %cst_0 : !spirv.arm.tensor<3x1x65540x1xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<3x1x65540x1xi8>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<3x1x65540x1xi8>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "negate_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<3x1x65540x1xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "negate_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<3x1x65540x1xi8>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @negate_int, interface = [@negate_int_arg_0, @negate_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<3x1x65540x1xi8>) -> !spirv.arm.tensor<3x1x65540x1xi8>, sym_name = "negate_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<3x1x65540x1xi8>):
      %0 = "spirv.Constant"() <{value = dense<111> : !spirv.arm.tensor<1xi8>}> : () -> !spirv.arm.tensor<1xi8>
      %1 = "spirv.Constant"() <{value = dense<-32> : !spirv.arm.tensor<1xi8>}> : () -> !spirv.arm.tensor<1xi8>
      %2 = "spirv.Tosa.Negate"(%arg0, %0, %1) : (!spirv.arm.tensor<3x1x65540x1xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<3x1x65540x1xi8>
      "spirv.ARM.GraphOutputs"(%2) : (!spirv.arm.tensor<3x1x65540x1xi8>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_38 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.LogicalOr - PRO-INT or PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @logicalor_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<3x6x12x5xi1>, UniformConstant>
  spirv.GlobalVariable @logicalor_any_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<3x6x1x5xi1>, UniformConstant>
  spirv.GlobalVariable @logicalor_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<3x6x12x5xi1>, UniformConstant>
  spirv.ARM.GraphEntryPoint @logicalor_any, @logicalor_any_arg_0, @logicalor_any_arg_1, @logicalor_any_res_0
  spirv.ARM.Graph @logicalor_any(%arg0: !spirv.arm.tensor<3x6x12x5xi1>, %arg1: !spirv.arm.tensor<3x6x1x5xi1>) -> (!spirv.arm.tensor<3x6x12x5xi1>) {
    %0 = spirv.Tosa.LogicalOr %arg0, %arg1 : !spirv.arm.tensor<3x6x12x5xi1>, !spirv.arm.tensor<3x6x1x5xi1> -> !spirv.arm.tensor<3x6x12x5xi1>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<3x6x12x5xi1>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @logicalor_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<3x6x12x5xi1>, UniformConstant>
    spirv.GlobalVariable @logicalor_any_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<3x6x1x5xi1>, UniformConstant>
    spirv.GlobalVariable @logicalor_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<3x6x12x5xi1>, UniformConstant>
    spirv.ARM.GraphEntryPoint @logicalor_any, @logicalor_any_arg_0, @logicalor_any_arg_1, @logicalor_any_res_0
    spirv.ARM.Graph @logicalor_any(%arg0: !spirv.arm.tensor<3x6x12x5xi1>, %arg1: !spirv.arm.tensor<3x6x1x5xi1>) -> !spirv.arm.tensor<3x6x12x5xi1> {
      %0 = spirv.Tosa.LogicalOr %arg0, %arg1 : !spirv.arm.tensor<3x6x12x5xi1>, !spirv.arm.tensor<3x6x1x5xi1> -> !spirv.arm.tensor<3x6x12x5xi1>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<3x6x12x5xi1>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "logicalor_any_arg_0", type = !spirv.ptr<!spirv.arm.tensor<3x6x12x5xi1>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "logicalor_any_arg_1", type = !spirv.ptr<!spirv.arm.tensor<3x6x1x5xi1>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "logicalor_any_res_0", type = !spirv.ptr<!spirv.arm.tensor<3x6x12x5xi1>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @logicalor_any, interface = [@logicalor_any_arg_0, @logicalor_any_arg_1, @logicalor_any_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<3x6x12x5xi1>, !spirv.arm.tensor<3x6x1x5xi1>) -> !spirv.arm.tensor<3x6x12x5xi1>, sym_name = "logicalor_any"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<3x6x12x5xi1>, %arg1: !spirv.arm.tensor<3x6x1x5xi1>):
      %0 = "spirv.Tosa.LogicalOr"(%arg0, %arg1) : (!spirv.arm.tensor<3x6x12x5xi1>, !spirv.arm.tensor<3x6x1x5xi1>) -> !spirv.arm.tensor<3x6x12x5xi1>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<3x6x12x5xi1>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_39 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.LogicalAnd - PRO-INT or PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @logicaland_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<2x1x7x11xi1>, UniformConstant>
  spirv.GlobalVariable @logicaland_any_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<2x4x7x11xi1>, UniformConstant>
  spirv.GlobalVariable @logicaland_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<2x4x7x11xi1>, UniformConstant>
  spirv.ARM.GraphEntryPoint @logicaland_any, @logicaland_any_arg_0, @logicaland_any_arg_1, @logicaland_any_res_0
  spirv.ARM.Graph @logicaland_any(%arg0: !spirv.arm.tensor<2x1x7x11xi1>, %arg1: !spirv.arm.tensor<2x4x7x11xi1>) -> (!spirv.arm.tensor<2x4x7x11xi1>) {
    %0 = spirv.Tosa.LogicalAnd %arg0, %arg1 : !spirv.arm.tensor<2x1x7x11xi1>, !spirv.arm.tensor<2x4x7x11xi1> -> !spirv.arm.tensor<2x4x7x11xi1>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<2x4x7x11xi1>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @logicaland_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<2x1x7x11xi1>, UniformConstant>
    spirv.GlobalVariable @logicaland_any_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<2x4x7x11xi1>, UniformConstant>
    spirv.GlobalVariable @logicaland_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<2x4x7x11xi1>, UniformConstant>
    spirv.ARM.GraphEntryPoint @logicaland_any, @logicaland_any_arg_0, @logicaland_any_arg_1, @logicaland_any_res_0
    spirv.ARM.Graph @logicaland_any(%arg0: !spirv.arm.tensor<2x1x7x11xi1>, %arg1: !spirv.arm.tensor<2x4x7x11xi1>) -> !spirv.arm.tensor<2x4x7x11xi1> {
      %0 = spirv.Tosa.LogicalAnd %arg0, %arg1 : !spirv.arm.tensor<2x1x7x11xi1>, !spirv.arm.tensor<2x4x7x11xi1> -> !spirv.arm.tensor<2x4x7x11xi1>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<2x4x7x11xi1>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "logicaland_any_arg_0", type = !spirv.ptr<!spirv.arm.tensor<2x1x7x11xi1>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "logicaland_any_arg_1", type = !spirv.ptr<!spirv.arm.tensor<2x4x7x11xi1>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "logicaland_any_res_0", type = !spirv.ptr<!spirv.arm.tensor<2x4x7x11xi1>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @logicaland_any, interface = [@logicaland_any_arg_0, @logicaland_any_arg_1, @logicaland_any_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<2x1x7x11xi1>, !spirv.arm.tensor<2x4x7x11xi1>) -> !spirv.arm.tensor<2x4x7x11xi1>, sym_name = "logicaland_any"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<2x1x7x11xi1>, %arg1: !spirv.arm.tensor<2x4x7x11xi1>):
      %0 = "spirv.Tosa.LogicalAnd"(%arg0, %arg1) : (!spirv.arm.tensor<2x1x7x11xi1>, !spirv.arm.tensor<2x4x7x11xi1>) -> !spirv.arm.tensor<2x4x7x11xi1>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<2x4x7x11xi1>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_40 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Mul - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @mul_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<57x1x55xf16>, UniformConstant>
  spirv.GlobalVariable @mul_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<57x37x55xf16>, UniformConstant>
  spirv.GlobalVariable @mul_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<57x37x55xf16>, UniformConstant>
  spirv.ARM.GraphEntryPoint @mul_fp, @mul_fp_arg_0, @mul_fp_arg_1, @mul_fp_res_0
  spirv.ARM.Graph @mul_fp(%arg0: !spirv.arm.tensor<57x1x55xf16>, %arg1: !spirv.arm.tensor<57x37x55xf16>) -> (!spirv.arm.tensor<57x37x55xf16>) {
    %0 = spirv.Constant dense<0> : !spirv.arm.tensor<1xi8>
    %1 = spirv.Tosa.Mul %arg0, %arg1, %0 : !spirv.arm.tensor<57x1x55xf16>, !spirv.arm.tensor<57x37x55xf16>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<57x37x55xf16>
    spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<57x37x55xf16>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @mul_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<57x1x55xf16>, UniformConstant>
    spirv.GlobalVariable @mul_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<57x37x55xf16>, UniformConstant>
    spirv.GlobalVariable @mul_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<57x37x55xf16>, UniformConstant>
    spirv.ARM.GraphEntryPoint @mul_fp, @mul_fp_arg_0, @mul_fp_arg_1, @mul_fp_res_0
    spirv.ARM.Graph @mul_fp(%arg0: !spirv.arm.tensor<57x1x55xf16>, %arg1: !spirv.arm.tensor<57x37x55xf16>) -> !spirv.arm.tensor<57x37x55xf16> {
      %cst = spirv.Constant dense<0> : !spirv.arm.tensor<1xi8>
      %0 = spirv.Tosa.Mul %arg0, %arg1, %cst : !spirv.arm.tensor<57x1x55xf16>, !spirv.arm.tensor<57x37x55xf16>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<57x37x55xf16>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<57x37x55xf16>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "mul_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<57x1x55xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "mul_fp_arg_1", type = !spirv.ptr<!spirv.arm.tensor<57x37x55xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "mul_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<57x37x55xf16>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @mul_fp, interface = [@mul_fp_arg_0, @mul_fp_arg_1, @mul_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<57x1x55xf16>, !spirv.arm.tensor<57x37x55xf16>) -> !spirv.arm.tensor<57x37x55xf16>, sym_name = "mul_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<57x1x55xf16>, %arg1: !spirv.arm.tensor<57x37x55xf16>):
      %0 = "spirv.Constant"() <{value = dense<0> : !spirv.arm.tensor<1xi8>}> : () -> !spirv.arm.tensor<1xi8>
      %1 = "spirv.Tosa.Mul"(%arg0, %arg1, %0) : (!spirv.arm.tensor<57x1x55xf16>, !spirv.arm.tensor<57x37x55xf16>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<57x37x55xf16>
      "spirv.ARM.GraphOutputs"(%1) : (!spirv.arm.tensor<57x37x55xf16>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_41 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.LogicalXor - PRO-INT or PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @logicalxor_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<11x4x9x12xi1>, UniformConstant>
  spirv.GlobalVariable @logicalxor_any_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<11x4x9x1xi1>, UniformConstant>
  spirv.GlobalVariable @logicalxor_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<11x4x9x12xi1>, UniformConstant>
  spirv.ARM.GraphEntryPoint @logicalxor_any, @logicalxor_any_arg_0, @logicalxor_any_arg_1, @logicalxor_any_res_0
  spirv.ARM.Graph @logicalxor_any(%arg0: !spirv.arm.tensor<11x4x9x12xi1>, %arg1: !spirv.arm.tensor<11x4x9x1xi1>) -> (!spirv.arm.tensor<11x4x9x12xi1>) {
    %0 = spirv.Tosa.LogicalXor %arg0, %arg1 : !spirv.arm.tensor<11x4x9x12xi1>, !spirv.arm.tensor<11x4x9x1xi1> -> !spirv.arm.tensor<11x4x9x12xi1>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<11x4x9x12xi1>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @logicalxor_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<11x4x9x12xi1>, UniformConstant>
    spirv.GlobalVariable @logicalxor_any_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<11x4x9x1xi1>, UniformConstant>
    spirv.GlobalVariable @logicalxor_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<11x4x9x12xi1>, UniformConstant>
    spirv.ARM.GraphEntryPoint @logicalxor_any, @logicalxor_any_arg_0, @logicalxor_any_arg_1, @logicalxor_any_res_0
    spirv.ARM.Graph @logicalxor_any(%arg0: !spirv.arm.tensor<11x4x9x12xi1>, %arg1: !spirv.arm.tensor<11x4x9x1xi1>) -> !spirv.arm.tensor<11x4x9x12xi1> {
      %0 = spirv.Tosa.LogicalXor %arg0, %arg1 : !spirv.arm.tensor<11x4x9x12xi1>, !spirv.arm.tensor<11x4x9x1xi1> -> !spirv.arm.tensor<11x4x9x12xi1>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<11x4x9x12xi1>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "logicalxor_any_arg_0", type = !spirv.ptr<!spirv.arm.tensor<11x4x9x12xi1>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "logicalxor_any_arg_1", type = !spirv.ptr<!spirv.arm.tensor<11x4x9x1xi1>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "logicalxor_any_res_0", type = !spirv.ptr<!spirv.arm.tensor<11x4x9x12xi1>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @logicalxor_any, interface = [@logicalxor_any_arg_0, @logicalxor_any_arg_1, @logicalxor_any_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<11x4x9x12xi1>, !spirv.arm.tensor<11x4x9x1xi1>) -> !spirv.arm.tensor<11x4x9x12xi1>, sym_name = "logicalxor_any"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<11x4x9x12xi1>, %arg1: !spirv.arm.tensor<11x4x9x1xi1>):
      %0 = "spirv.Tosa.LogicalXor"(%arg0, %arg1) : (!spirv.arm.tensor<11x4x9x12xi1>, !spirv.arm.tensor<11x4x9x1xi1>) -> !spirv.arm.tensor<11x4x9x12xi1>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<11x4x9x12xi1>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_42 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.GreaterEqual - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @greaterequal_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<3x17x6x3xf32>, UniformConstant>
  spirv.GlobalVariable @greaterequal_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x17x6x3xf32>, UniformConstant>
  spirv.GlobalVariable @greaterequal_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<3x17x6x3xi1>, UniformConstant>
  spirv.ARM.GraphEntryPoint @greaterequal_fp, @greaterequal_fp_arg_0, @greaterequal_fp_arg_1, @greaterequal_fp_res_0
  spirv.ARM.Graph @greaterequal_fp(%arg0: !spirv.arm.tensor<3x17x6x3xf32>, %arg1: !spirv.arm.tensor<1x17x6x3xf32>) -> (!spirv.arm.tensor<3x17x6x3xi1>) {
    %0 = spirv.Tosa.GreaterEqual %arg0, %arg1 : !spirv.arm.tensor<3x17x6x3xf32>, !spirv.arm.tensor<1x17x6x3xf32> -> !spirv.arm.tensor<3x17x6x3xi1>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<3x17x6x3xi1>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @greaterequal_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<3x17x6x3xf32>, UniformConstant>
    spirv.GlobalVariable @greaterequal_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x17x6x3xf32>, UniformConstant>
    spirv.GlobalVariable @greaterequal_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<3x17x6x3xi1>, UniformConstant>
    spirv.ARM.GraphEntryPoint @greaterequal_fp, @greaterequal_fp_arg_0, @greaterequal_fp_arg_1, @greaterequal_fp_res_0
    spirv.ARM.Graph @greaterequal_fp(%arg0: !spirv.arm.tensor<3x17x6x3xf32>, %arg1: !spirv.arm.tensor<1x17x6x3xf32>) -> !spirv.arm.tensor<3x17x6x3xi1> {
      %0 = spirv.Tosa.GreaterEqual %arg0, %arg1 : !spirv.arm.tensor<3x17x6x3xf32>, !spirv.arm.tensor<1x17x6x3xf32> -> !spirv.arm.tensor<3x17x6x3xi1>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<3x17x6x3xi1>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "greaterequal_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<3x17x6x3xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "greaterequal_fp_arg_1", type = !spirv.ptr<!spirv.arm.tensor<1x17x6x3xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "greaterequal_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<3x17x6x3xi1>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @greaterequal_fp, interface = [@greaterequal_fp_arg_0, @greaterequal_fp_arg_1, @greaterequal_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<3x17x6x3xf32>, !spirv.arm.tensor<1x17x6x3xf32>) -> !spirv.arm.tensor<3x17x6x3xi1>, sym_name = "greaterequal_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<3x17x6x3xf32>, %arg1: !spirv.arm.tensor<1x17x6x3xf32>):
      %0 = "spirv.Tosa.GreaterEqual"(%arg0, %arg1) : (!spirv.arm.tensor<3x17x6x3xf32>, !spirv.arm.tensor<1x17x6x3xf32>) -> !spirv.arm.tensor<3x17x6x3xi1>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<3x17x6x3xi1>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_43 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.AvgPool2D - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @avgpool2d_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x3x65537x1xi8>, UniformConstant>
  spirv.GlobalVariable @avgpool2d_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<1x2x32768x1xi8>, UniformConstant>
  spirv.ARM.GraphEntryPoint @avgpool2d_int, @avgpool2d_int_arg_0, @avgpool2d_int_res_0
  spirv.ARM.Graph @avgpool2d_int(%arg0: !spirv.arm.tensor<1x3x65537x1xi8>) -> (!spirv.arm.tensor<1x2x32768x1xi8>) {
    %4 = spirv.Constant dense<125> : !spirv.arm.tensor<1xi8>
    %5 = spirv.Constant dense<-90> : !spirv.arm.tensor<1xi8>
    %6 = spirv.Tosa.AvgPool2D kernel = [3, 3], stride = [1, 2], pad = [0, 1, 0, 0], acc_type = <INT32>, %arg0, %4, %5 : !spirv.arm.tensor<1x3x65537x1xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<1x2x32768x1xi8>
    spirv.ARM.GraphOutputs %6 : !spirv.arm.tensor<1x2x32768x1xi8>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @avgpool2d_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x3x65537x1xi8>, UniformConstant>
    spirv.GlobalVariable @avgpool2d_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<1x2x32768x1xi8>, UniformConstant>
    spirv.ARM.GraphEntryPoint @avgpool2d_int, @avgpool2d_int_arg_0, @avgpool2d_int_res_0
    spirv.ARM.Graph @avgpool2d_int(%arg0: !spirv.arm.tensor<1x3x65537x1xi8>) -> !spirv.arm.tensor<1x2x32768x1xi8> {
      %cst = spirv.Constant dense<125> : !spirv.arm.tensor<1xi8>
      %cst_0 = spirv.Constant dense<-90> : !spirv.arm.tensor<1xi8>
      %0 = spirv.Tosa.AvgPool2D kernel = [3, 3], stride = [1, 2], pad = [0, 1, 0, 0], acc_type = <INT32>, %arg0, %cst, %cst_0 : !spirv.arm.tensor<1x3x65537x1xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<1x2x32768x1xi8>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<1x2x32768x1xi8>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "avgpool2d_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<1x3x65537x1xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "avgpool2d_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<1x2x32768x1xi8>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @avgpool2d_int, interface = [@avgpool2d_int_arg_0, @avgpool2d_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x3x65537x1xi8>) -> !spirv.arm.tensor<1x2x32768x1xi8>, sym_name = "avgpool2d_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<1x3x65537x1xi8>):
      %0 = "spirv.Constant"() <{value = dense<125> : !spirv.arm.tensor<1xi8>}> : () -> !spirv.arm.tensor<1xi8>
      %1 = "spirv.Constant"() <{value = dense<-90> : !spirv.arm.tensor<1xi8>}> : () -> !spirv.arm.tensor<1xi8>
      %2 = "spirv.Tosa.AvgPool2D"(%arg0, %0, %1) <{acc_type = #spirv.tosa_ext_acc_type<INT32>, kernel = dense<3> : !spirv.arm.tensor<2xi32>, pad = dense<[0, 1, 0, 0]> : !spirv.arm.tensor<4xi32>, stride = dense<[1, 2]> : !spirv.arm.tensor<2xi32>}> : (!spirv.arm.tensor<1x3x65537x1xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<1x2x32768x1xi8>
      "spirv.ARM.GraphOutputs"(%2) : (!spirv.arm.tensor<1x2x32768x1xi8>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_44 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.LogicalLeftShift - PRO-INT or PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @logicalleftshift_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<7x1x11x4xi8>, UniformConstant>
  spirv.GlobalVariable @logicalleftshift_any_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<7x8x11x4xi8>, UniformConstant>
  spirv.GlobalVariable @logicalleftshift_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<7x8x11x4xi8>, UniformConstant>
  spirv.ARM.GraphEntryPoint @logicalleftshift_any, @logicalleftshift_any_arg_0, @logicalleftshift_any_arg_1, @logicalleftshift_any_res_0
  spirv.ARM.Graph @logicalleftshift_any(%arg0: !spirv.arm.tensor<7x1x11x4xi8>, %arg1: !spirv.arm.tensor<7x8x11x4xi8>) -> (!spirv.arm.tensor<7x8x11x4xi8>) {
    %0 = spirv.Tosa.LogicalLeftShift %arg0, %arg1 : !spirv.arm.tensor<7x1x11x4xi8>, !spirv.arm.tensor<7x8x11x4xi8> -> !spirv.arm.tensor<7x8x11x4xi8>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<7x8x11x4xi8>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @logicalleftshift_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<7x1x11x4xi8>, UniformConstant>
    spirv.GlobalVariable @logicalleftshift_any_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<7x8x11x4xi8>, UniformConstant>
    spirv.GlobalVariable @logicalleftshift_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<7x8x11x4xi8>, UniformConstant>
    spirv.ARM.GraphEntryPoint @logicalleftshift_any, @logicalleftshift_any_arg_0, @logicalleftshift_any_arg_1, @logicalleftshift_any_res_0
    spirv.ARM.Graph @logicalleftshift_any(%arg0: !spirv.arm.tensor<7x1x11x4xi8>, %arg1: !spirv.arm.tensor<7x8x11x4xi8>) -> !spirv.arm.tensor<7x8x11x4xi8> {
      %0 = spirv.Tosa.LogicalLeftShift %arg0, %arg1 : !spirv.arm.tensor<7x1x11x4xi8>, !spirv.arm.tensor<7x8x11x4xi8> -> !spirv.arm.tensor<7x8x11x4xi8>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<7x8x11x4xi8>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "logicalleftshift_any_arg_0", type = !spirv.ptr<!spirv.arm.tensor<7x1x11x4xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "logicalleftshift_any_arg_1", type = !spirv.ptr<!spirv.arm.tensor<7x8x11x4xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "logicalleftshift_any_res_0", type = !spirv.ptr<!spirv.arm.tensor<7x8x11x4xi8>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @logicalleftshift_any, interface = [@logicalleftshift_any_arg_0, @logicalleftshift_any_arg_1, @logicalleftshift_any_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<7x1x11x4xi8>, !spirv.arm.tensor<7x8x11x4xi8>) -> !spirv.arm.tensor<7x8x11x4xi8>, sym_name = "logicalleftshift_any"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<7x1x11x4xi8>, %arg1: !spirv.arm.tensor<7x8x11x4xi8>):
      %0 = "spirv.Tosa.LogicalLeftShift"(%arg0, %arg1) : (!spirv.arm.tensor<7x1x11x4xi8>, !spirv.arm.tensor<7x8x11x4xi8>) -> !spirv.arm.tensor<7x8x11x4xi8>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<7x8x11x4xi8>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_45 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Resize - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @resize_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x1x31x55xi8>, UniformConstant>
  spirv.GlobalVariable @resize_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<1x1x278x55xi8>, UniformConstant>
  spirv.ARM.GraphEntryPoint @resize_int, @resize_int_arg_0, @resize_int_res_0
  spirv.ARM.Graph @resize_int(%arg0: !spirv.arm.tensor<1x1x31x55xi8>) -> (!spirv.arm.tensor<1x1x278x55xi8>) {
    %1 = spirv.Constant dense<[16, 1, 9, 1]> : !spirv.arm.tensor<4xi32>
    %2 = spirv.Constant dense<0> : !spirv.arm.tensor<2xi32>
    %3 = spirv.Constant dense<[0, 7]> : !spirv.arm.tensor<2xi32>
    %4 = spirv.Tosa.Resize mode = <NearestNeighbor>, %arg0, %1, %2, %3 : !spirv.arm.tensor<1x1x31x55xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<2xi32>, !spirv.arm.tensor<2xi32> -> !spirv.arm.tensor<1x1x278x55xi8>
    spirv.ARM.GraphOutputs %4 : !spirv.arm.tensor<1x1x278x55xi8>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @resize_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x1x31x55xi8>, UniformConstant>
    spirv.GlobalVariable @resize_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<1x1x278x55xi8>, UniformConstant>
    spirv.ARM.GraphEntryPoint @resize_int, @resize_int_arg_0, @resize_int_res_0
    spirv.ARM.Graph @resize_int(%arg0: !spirv.arm.tensor<1x1x31x55xi8>) -> !spirv.arm.tensor<1x1x278x55xi8> {
      %cst = spirv.Constant dense<[16, 1, 9, 1]> : !spirv.arm.tensor<4xi32>
      %cst_0 = spirv.Constant dense<0> : !spirv.arm.tensor<2xi32>
      %cst_1 = spirv.Constant dense<[0, 7]> : !spirv.arm.tensor<2xi32>
      %0 = spirv.Tosa.Resize mode = <NearestNeighbor>, %arg0, %cst, %cst_0, %cst_1 : !spirv.arm.tensor<1x1x31x55xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<2xi32>, !spirv.arm.tensor<2xi32> -> !spirv.arm.tensor<1x1x278x55xi8>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<1x1x278x55xi8>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "resize_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<1x1x31x55xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "resize_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<1x1x278x55xi8>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @resize_int, interface = [@resize_int_arg_0, @resize_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x1x31x55xi8>) -> !spirv.arm.tensor<1x1x278x55xi8>, sym_name = "resize_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<1x1x31x55xi8>):
      %0 = "spirv.Constant"() <{value = dense<[16, 1, 9, 1]> : !spirv.arm.tensor<4xi32>}> : () -> !spirv.arm.tensor<4xi32>
      %1 = "spirv.Constant"() <{value = dense<0> : !spirv.arm.tensor<2xi32>}> : () -> !spirv.arm.tensor<2xi32>
      %2 = "spirv.Constant"() <{value = dense<[0, 7]> : !spirv.arm.tensor<2xi32>}> : () -> !spirv.arm.tensor<2xi32>
      %3 = "spirv.Tosa.Resize"(%arg0, %0, %1, %2) <{mode = #spirv.tosa_ext_resize_mode_type<NearestNeighbor>}> : (!spirv.arm.tensor<1x1x31x55xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<2xi32>, !spirv.arm.tensor<2xi32>) -> !spirv.arm.tensor<1x1x278x55xi8>
      "spirv.ARM.GraphOutputs"(%3) : (!spirv.arm.tensor<1x1x278x55xi8>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_46 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.LogicalRightShift - PRO-INT or PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @logicalrightshift_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<6x13x1x19xi8>, UniformConstant>
  spirv.GlobalVariable @logicalrightshift_any_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<6x13x6x19xi8>, UniformConstant>
  spirv.GlobalVariable @logicalrightshift_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<6x13x6x19xi8>, UniformConstant>
  spirv.ARM.GraphEntryPoint @logicalrightshift_any, @logicalrightshift_any_arg_0, @logicalrightshift_any_arg_1, @logicalrightshift_any_res_0
  spirv.ARM.Graph @logicalrightshift_any(%arg0: !spirv.arm.tensor<6x13x1x19xi8>, %arg1: !spirv.arm.tensor<6x13x6x19xi8>) -> (!spirv.arm.tensor<6x13x6x19xi8>) {
    %0 = spirv.Tosa.LogicalRightShift %arg0, %arg1 : !spirv.arm.tensor<6x13x1x19xi8>, !spirv.arm.tensor<6x13x6x19xi8> -> !spirv.arm.tensor<6x13x6x19xi8>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<6x13x6x19xi8>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @logicalrightshift_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<6x13x1x19xi8>, UniformConstant>
    spirv.GlobalVariable @logicalrightshift_any_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<6x13x6x19xi8>, UniformConstant>
    spirv.GlobalVariable @logicalrightshift_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<6x13x6x19xi8>, UniformConstant>
    spirv.ARM.GraphEntryPoint @logicalrightshift_any, @logicalrightshift_any_arg_0, @logicalrightshift_any_arg_1, @logicalrightshift_any_res_0
    spirv.ARM.Graph @logicalrightshift_any(%arg0: !spirv.arm.tensor<6x13x1x19xi8>, %arg1: !spirv.arm.tensor<6x13x6x19xi8>) -> !spirv.arm.tensor<6x13x6x19xi8> {
      %0 = spirv.Tosa.LogicalRightShift %arg0, %arg1 : !spirv.arm.tensor<6x13x1x19xi8>, !spirv.arm.tensor<6x13x6x19xi8> -> !spirv.arm.tensor<6x13x6x19xi8>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<6x13x6x19xi8>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "logicalrightshift_any_arg_0", type = !spirv.ptr<!spirv.arm.tensor<6x13x1x19xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "logicalrightshift_any_arg_1", type = !spirv.ptr<!spirv.arm.tensor<6x13x6x19xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "logicalrightshift_any_res_0", type = !spirv.ptr<!spirv.arm.tensor<6x13x6x19xi8>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @logicalrightshift_any, interface = [@logicalrightshift_any_arg_0, @logicalrightshift_any_arg_1, @logicalrightshift_any_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<6x13x1x19xi8>, !spirv.arm.tensor<6x13x6x19xi8>) -> !spirv.arm.tensor<6x13x6x19xi8>, sym_name = "logicalrightshift_any"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<6x13x1x19xi8>, %arg1: !spirv.arm.tensor<6x13x6x19xi8>):
      %0 = "spirv.Tosa.LogicalRightShift"(%arg0, %arg1) : (!spirv.arm.tensor<6x13x1x19xi8>, !spirv.arm.tensor<6x13x6x19xi8>) -> !spirv.arm.tensor<6x13x6x19xi8>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<6x13x6x19xi8>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_47 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.MatMul - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @matmul_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<8x2x3xi8>, UniformConstant>
  spirv.GlobalVariable @matmul_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<8x3x8xi8>, UniformConstant>
  spirv.GlobalVariable @matmul_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<8x2x8xi32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @matmul_int, @matmul_int_arg_0, @matmul_int_arg_1, @matmul_int_res_0
  spirv.ARM.Graph @matmul_int(%arg0: !spirv.arm.tensor<8x2x3xi8>, %arg1: !spirv.arm.tensor<8x3x8xi8>) -> (!spirv.arm.tensor<8x2x8xi32>) {
    %0 = spirv.Constant dense<0> : !spirv.arm.tensor<1xi8>
    %1 = spirv.Constant dense<0> : !spirv.arm.tensor<1xi8>
    %2 = spirv.Tosa.MatMul %arg0, %arg1, %0, %1 : !spirv.arm.tensor<8x2x3xi8>, !spirv.arm.tensor<8x3x8xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<8x2x8xi32>
    spirv.ARM.GraphOutputs %2 : !spirv.arm.tensor<8x2x8xi32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @matmul_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<8x2x3xi8>, UniformConstant>
    spirv.GlobalVariable @matmul_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<8x3x8xi8>, UniformConstant>
    spirv.GlobalVariable @matmul_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<8x2x8xi32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @matmul_int, @matmul_int_arg_0, @matmul_int_arg_1, @matmul_int_res_0
    spirv.ARM.Graph @matmul_int(%arg0: !spirv.arm.tensor<8x2x3xi8>, %arg1: !spirv.arm.tensor<8x3x8xi8>) -> !spirv.arm.tensor<8x2x8xi32> {
      %cst = spirv.Constant dense<0> : !spirv.arm.tensor<1xi8>
      %cst_0 = spirv.Constant dense<0> : !spirv.arm.tensor<1xi8>
      %0 = spirv.Tosa.MatMul %arg0, %arg1, %cst, %cst_0 : !spirv.arm.tensor<8x2x3xi8>, !spirv.arm.tensor<8x3x8xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<8x2x8xi32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<8x2x8xi32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "matmul_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<8x2x3xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "matmul_int_arg_1", type = !spirv.ptr<!spirv.arm.tensor<8x3x8xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "matmul_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<8x2x8xi32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @matmul_int, interface = [@matmul_int_arg_0, @matmul_int_arg_1, @matmul_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<8x2x3xi8>, !spirv.arm.tensor<8x3x8xi8>) -> !spirv.arm.tensor<8x2x8xi32>, sym_name = "matmul_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<8x2x3xi8>, %arg1: !spirv.arm.tensor<8x3x8xi8>):
      %0 = "spirv.Constant"() <{value = dense<0> : !spirv.arm.tensor<1xi8>}> : () -> !spirv.arm.tensor<1xi8>
      %1 = "spirv.Constant"() <{value = dense<0> : !spirv.arm.tensor<1xi8>}> : () -> !spirv.arm.tensor<1xi8>
      %2 = "spirv.Tosa.MatMul"(%arg0, %arg1, %0, %1) : (!spirv.arm.tensor<8x2x3xi8>, !spirv.arm.tensor<8x3x8xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<8x2x8xi32>
      "spirv.ARM.GraphOutputs"(%2) : (!spirv.arm.tensor<8x2x8xi32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_48 {
            input: r#"spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @main_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x16xf32>, UniformConstant>
  spirv.GlobalVariable @main_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x16xf32>, UniformConstant>
  spirv.GlobalVariable @main_res_0 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<1x16xf32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @main, @main_arg_0, @main_arg_1, @main_res_0
  spirv.ARM.Graph @main(%arg0: !spirv.arm.tensor<1x16xf32>, %arg1: !spirv.arm.tensor<1x16xf32>) -> !spirv.arm.tensor<1x16xf32> {
    %name = spirv.Constant dense<[83, 101, 108, 102, 65, 116, 116, 101, 110, 116, 105, 111, 110, 79, 112]> : tensor<15xi8> : !spirv.array<15 x i8>
    %attrs = spirv.Constant dense<[123, 34, 111, 112, 101, 114, 97, 116, 111, 114, 95, 110, 97, 109, 101, 34, 58, 34, 83, 101, 108, 102, 65, 116, 116, 101, 110, 116, 105, 111, 110, 79, 112, 34, 125]> : tensor<35xi8> : !spirv.array<35 x i8>
    %0 = spirv.ExperimentalML.Call opcode = 0, %name, %attrs, %arg0, %arg1 : (!spirv.array<15 x i8>, !spirv.array<35 x i8>, !spirv.arm.tensor<1x16xf32>, !spirv.arm.tensor<1x16xf32>) -> !spirv.arm.tensor<1x16xf32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<1x16xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @main_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x16xf32>, UniformConstant>
    spirv.GlobalVariable @main_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x16xf32>, UniformConstant>
    spirv.GlobalVariable @main_res_0 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<1x16xf32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @main, @main_arg_0, @main_arg_1, @main_res_0
    spirv.ARM.Graph @main(%arg0: !spirv.arm.tensor<1x16xf32>, %arg1: !spirv.arm.tensor<1x16xf32>) -> !spirv.arm.tensor<1x16xf32> {
      %cst = spirv.Constant dense<[83, 101, 108, 102, 65, 116, 116, 101, 110, 116, 105, 111, 110, 79, 112]> : tensor<15xi8> : !spirv.array<15 x i8>
      %cst_0 = spirv.Constant dense<[123, 34, 111, 112, 101, 114, 97, 116, 111, 114, 95, 110, 97, 109, 101, 34, 58, 34, 83, 101, 108, 102, 65, 116, 116, 101, 110, 116, 105, 111, 110, 79, 112, 34, 125]> : tensor<35xi8> : !spirv.array<35 x i8>
      %0 = spirv.ExperimentalML.Call opcode = 0, %cst, %cst_0, %arg0, %arg1 : (!spirv.array<15 x i8>, !spirv.array<35 x i8>, !spirv.arm.tensor<1x16xf32>, !spirv.arm.tensor<1x16xf32>) -> !spirv.arm.tensor<1x16xf32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<1x16xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "main_arg_0", type = !spirv.ptr<!spirv.arm.tensor<1x16xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "main_arg_1", type = !spirv.ptr<!spirv.arm.tensor<1x16xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 2 : i32, descriptor_set = 0 : i32, sym_name = "main_res_0", type = !spirv.ptr<!spirv.arm.tensor<1x16xf32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @main, interface = [@main_arg_0, @main_arg_1, @main_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x16xf32>, !spirv.arm.tensor<1x16xf32>) -> !spirv.arm.tensor<1x16xf32>, sym_name = "main"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<1x16xf32>, %arg1: !spirv.arm.tensor<1x16xf32>):
      %0 = "spirv.Constant"() <{value = dense<[83, 101, 108, 102, 65, 116, 116, 101, 110, 116, 105, 111, 110, 79, 112]> : tensor<15xi8>}> : () -> !spirv.array<15 x i8>
      %1 = "spirv.Constant"() <{value = dense<[123, 34, 111, 112, 101, 114, 97, 116, 111, 114, 95, 110, 97, 109, 101, 34, 58, 34, 83, 101, 108, 102, 65, 116, 116, 101, 110, 116, 105, 111, 110, 79, 112, 34, 125]> : tensor<35xi8>}> : () -> !spirv.array<35 x i8>
      %2 = "spirv.ExperimentalML.Call"(%0, %1, %arg0, %arg1) <{opcode = 0 : i32}> : (!spirv.array<15 x i8>, !spirv.array<35 x i8>, !spirv.arm.tensor<1x16xf32>, !spirv.arm.tensor<1x16xf32>) -> !spirv.arm.tensor<1x16xf32>
      "spirv.ARM.GraphOutputs"(%2) : (!spirv.arm.tensor<1x16xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_49 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.RFFT2D - EXT-FFT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @rfft2d_fft_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x32x32xf32>, UniformConstant>
  spirv.GlobalVariable @rfft2d_fft_res_0 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x32x17xf32>, UniformConstant>
  spirv.GlobalVariable @rfft2d_fft_res_1 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<1x32x17xf32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @rfft2d_fft, @rfft2d_fft_arg_0, @rfft2d_fft_res_0, @rfft2d_fft_res_1
  spirv.ARM.Graph @rfft2d_fft(%arg0: !spirv.arm.tensor<1x32x32xf32>) -> (!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>) {
    %out = spirv.Tosa.RFFT2D local_bound = false, %arg0 : !spirv.arm.tensor<1x32x32xf32> -> !spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>
    %out0 = spirv.CompositeExtract %out[0 : i32] : !spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>
    %out1 = spirv.CompositeExtract %out[1 : i32] : !spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>
    spirv.ARM.GraphOutputs %out0, %out1 : !spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @rfft2d_fft_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x32x32xf32>, UniformConstant>
    spirv.GlobalVariable @rfft2d_fft_res_0 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x32x17xf32>, UniformConstant>
    spirv.GlobalVariable @rfft2d_fft_res_1 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<1x32x17xf32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @rfft2d_fft, @rfft2d_fft_arg_0, @rfft2d_fft_res_0, @rfft2d_fft_res_1
    spirv.ARM.Graph @rfft2d_fft(%arg0: !spirv.arm.tensor<1x32x32xf32>) -> (!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>) {
      %0 = spirv.Tosa.RFFT2D local_bound = false, %arg0 : !spirv.arm.tensor<1x32x32xf32> -> !spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>
      %1 = spirv.CompositeExtract %0[0 : i32] : !spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>
      %2 = spirv.CompositeExtract %0[1 : i32] : !spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>
      spirv.ARM.GraphOutputs %1, %2 : !spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "rfft2d_fft_arg_0", type = !spirv.ptr<!spirv.arm.tensor<1x32x32xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "rfft2d_fft_res_0", type = !spirv.ptr<!spirv.arm.tensor<1x32x17xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 2 : i32, descriptor_set = 0 : i32, sym_name = "rfft2d_fft_res_1", type = !spirv.ptr<!spirv.arm.tensor<1x32x17xf32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @rfft2d_fft, interface = [@rfft2d_fft_arg_0, @rfft2d_fft_res_0, @rfft2d_fft_res_1]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x32x32xf32>) -> (!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>), sym_name = "rfft2d_fft"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<1x32x32xf32>):
      %0 = "spirv.Tosa.RFFT2D"(%arg0) <{local_bound = false}> : (!spirv.arm.tensor<1x32x32xf32>) -> !spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>
      %1 = "spirv.CompositeExtract"(%0) <{indices = [0 : i32]}> : (!spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>) -> !spirv.arm.tensor<1x32x17xf32>
      %2 = "spirv.CompositeExtract"(%0) <{indices = [1 : i32]}> : (!spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>) -> !spirv.arm.tensor<1x32x17xf32>
      "spirv.ARM.GraphOutputs"(%1, %2) : (!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_50 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Conv3D - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @conv3d_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x9x21x14x1xi8>, UniformConstant>
  spirv.GlobalVariable @conv3d_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<2x1x2x1x1xi8>, UniformConstant>
  spirv.GlobalVariable @conv3d_int_arg_2 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<1xi32>, UniformConstant>
  spirv.GlobalVariable @conv3d_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<1x9x20x14x2xi32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @conv3d_int, @conv3d_int_arg_0, @conv3d_int_arg_1, @conv3d_int_arg_2, @conv3d_int_res_0
  spirv.ARM.Graph @conv3d_int(%arg0: !spirv.arm.tensor<1x9x21x14x1xi8>, %arg1: !spirv.arm.tensor<2x1x2x1x1xi8>, %arg2: !spirv.arm.tensor<1xi32>) -> (!spirv.arm.tensor<1x9x20x14x2xi32>) {
    %5 = spirv.Constant dense<123> : !spirv.arm.tensor<1xi8>
    %6 = spirv.Constant dense<121> : !spirv.arm.tensor<1xi8>
    %7 = spirv.Tosa.Conv3D pad = [0, 0, 0, 0, 0, 0], stride = [1, 1, 1], dilation = [1, 1, 1], acc_type = <INT32>, local_bound = false, %arg0, %arg1, %arg2, %5, %6 : !spirv.arm.tensor<1x9x21x14x1xi8>, !spirv.arm.tensor<2x1x2x1x1xi8>, !spirv.arm.tensor<1xi32>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<1x9x20x14x2xi32>
    spirv.ARM.GraphOutputs %7 : !spirv.arm.tensor<1x9x20x14x2xi32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @conv3d_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x9x21x14x1xi8>, UniformConstant>
    spirv.GlobalVariable @conv3d_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<2x1x2x1x1xi8>, UniformConstant>
    spirv.GlobalVariable @conv3d_int_arg_2 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<1xi32>, UniformConstant>
    spirv.GlobalVariable @conv3d_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<1x9x20x14x2xi32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @conv3d_int, @conv3d_int_arg_0, @conv3d_int_arg_1, @conv3d_int_arg_2, @conv3d_int_res_0
    spirv.ARM.Graph @conv3d_int(%arg0: !spirv.arm.tensor<1x9x21x14x1xi8>, %arg1: !spirv.arm.tensor<2x1x2x1x1xi8>, %arg2: !spirv.arm.tensor<1xi32>) -> !spirv.arm.tensor<1x9x20x14x2xi32> {
      %cst = spirv.Constant dense<123> : !spirv.arm.tensor<1xi8>
      %cst_0 = spirv.Constant dense<121> : !spirv.arm.tensor<1xi8>
      %0 = spirv.Tosa.Conv3D pad = [0, 0, 0, 0, 0, 0], stride = [1, 1, 1], dilation = [1, 1, 1], acc_type = <INT32>, local_bound = false, %arg0, %arg1, %arg2, %cst, %cst_0 : !spirv.arm.tensor<1x9x21x14x1xi8>, !spirv.arm.tensor<2x1x2x1x1xi8>, !spirv.arm.tensor<1xi32>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<1x9x20x14x2xi32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<1x9x20x14x2xi32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "conv3d_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<1x9x21x14x1xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "conv3d_int_arg_1", type = !spirv.ptr<!spirv.arm.tensor<2x1x2x1x1xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 2 : i32, descriptor_set = 0 : i32, sym_name = "conv3d_int_arg_2", type = !spirv.ptr<!spirv.arm.tensor<1xi32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "conv3d_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<1x9x20x14x2xi32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @conv3d_int, interface = [@conv3d_int_arg_0, @conv3d_int_arg_1, @conv3d_int_arg_2, @conv3d_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x9x21x14x1xi8>, !spirv.arm.tensor<2x1x2x1x1xi8>, !spirv.arm.tensor<1xi32>) -> !spirv.arm.tensor<1x9x20x14x2xi32>, sym_name = "conv3d_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<1x9x21x14x1xi8>, %arg1: !spirv.arm.tensor<2x1x2x1x1xi8>, %arg2: !spirv.arm.tensor<1xi32>):
      %0 = "spirv.Constant"() <{value = dense<123> : !spirv.arm.tensor<1xi8>}> : () -> !spirv.arm.tensor<1xi8>
      %1 = "spirv.Constant"() <{value = dense<121> : !spirv.arm.tensor<1xi8>}> : () -> !spirv.arm.tensor<1xi8>
      %2 = "spirv.Tosa.Conv3D"(%arg0, %arg1, %arg2, %0, %1) <{acc_type = #spirv.tosa_ext_acc_type<INT32>, dilation = dense<1> : !spirv.arm.tensor<3xi32>, local_bound = false, pad = dense<0> : !spirv.arm.tensor<6xi32>, stride = dense<1> : !spirv.arm.tensor<3xi32>}> : (!spirv.arm.tensor<1x9x21x14x1xi8>, !spirv.arm.tensor<2x1x2x1x1xi8>, !spirv.arm.tensor<1xi32>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<1x9x20x14x2xi32>
      "spirv.ARM.GraphOutputs"(%2) : (!spirv.arm.tensor<1x9x20x14x2xi32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_51 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.FFT2D - EXT-FFT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @fft2d_fft_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x32x32xf32>, UniformConstant>
  spirv.GlobalVariable @fft2d_fft_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x32x32xf32>, UniformConstant>
  spirv.GlobalVariable @fft2d_fft_res_0 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<1x32x32xf32>, UniformConstant>
  spirv.GlobalVariable @fft2d_fft_res_1 bind(0, 3) : !spirv.ptr<!spirv.arm.tensor<1x32x32xf32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @fft2d_fft, @fft2d_fft_arg_0, @fft2d_fft_arg_1, @fft2d_fft_res_0, @fft2d_fft_res_1
  spirv.ARM.Graph @fft2d_fft(%arg0: !spirv.arm.tensor<1x32x32xf32>, %arg1: !spirv.arm.tensor<1x32x32xf32>) -> (!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>) {
    %out = spirv.Tosa.FFT2D inverse = true, local_bound = false, %arg0, %arg1 : !spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32> -> !spirv.struct<(!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>)>
    %out0 = spirv.CompositeExtract %out[0 : i32] : !spirv.struct<(!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>)>
    %out1 = spirv.CompositeExtract %out[1 : i32] : !spirv.struct<(!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>)>
    spirv.ARM.GraphOutputs  %out0, %out1 : !spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @fft2d_fft_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x32x32xf32>, UniformConstant>
    spirv.GlobalVariable @fft2d_fft_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x32x32xf32>, UniformConstant>
    spirv.GlobalVariable @fft2d_fft_res_0 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<1x32x32xf32>, UniformConstant>
    spirv.GlobalVariable @fft2d_fft_res_1 bind(0, 3) : !spirv.ptr<!spirv.arm.tensor<1x32x32xf32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @fft2d_fft, @fft2d_fft_arg_0, @fft2d_fft_arg_1, @fft2d_fft_res_0, @fft2d_fft_res_1
    spirv.ARM.Graph @fft2d_fft(%arg0: !spirv.arm.tensor<1x32x32xf32>, %arg1: !spirv.arm.tensor<1x32x32xf32>) -> (!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>) {
      %0 = spirv.Tosa.FFT2D inverse = true, local_bound = false, %arg0, %arg1 : !spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32> -> !spirv.struct<(!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>)>
      %1 = spirv.CompositeExtract %0[0 : i32] : !spirv.struct<(!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>)>
      %2 = spirv.CompositeExtract %0[1 : i32] : !spirv.struct<(!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>)>
      spirv.ARM.GraphOutputs %1, %2 : !spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "fft2d_fft_arg_0", type = !spirv.ptr<!spirv.arm.tensor<1x32x32xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "fft2d_fft_arg_1", type = !spirv.ptr<!spirv.arm.tensor<1x32x32xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 2 : i32, descriptor_set = 0 : i32, sym_name = "fft2d_fft_res_0", type = !spirv.ptr<!spirv.arm.tensor<1x32x32xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 3 : i32, descriptor_set = 0 : i32, sym_name = "fft2d_fft_res_1", type = !spirv.ptr<!spirv.arm.tensor<1x32x32xf32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @fft2d_fft, interface = [@fft2d_fft_arg_0, @fft2d_fft_arg_1, @fft2d_fft_res_0, @fft2d_fft_res_1]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>) -> (!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>), sym_name = "fft2d_fft"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<1x32x32xf32>, %arg1: !spirv.arm.tensor<1x32x32xf32>):
      %0 = "spirv.Tosa.FFT2D"(%arg0, %arg1) <{inverse = true, local_bound = false}> : (!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>) -> !spirv.struct<(!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>)>
      %1 = "spirv.CompositeExtract"(%0) <{indices = [0 : i32]}> : (!spirv.struct<(!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>)>) -> !spirv.arm.tensor<1x32x32xf32>
      %2 = "spirv.CompositeExtract"(%0) <{indices = [1 : i32]}> : (!spirv.struct<(!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>)>) -> !spirv.arm.tensor<1x32x32xf32>
      "spirv.ARM.GraphOutputs"(%1, %2) : (!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_52 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.DepthwiseConv2D - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @depthwiseconv2d_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x4x65537x1xi8>, UniformConstant>
  spirv.GlobalVariable @depthwiseconv2d_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x3x1x4xi8>, UniformConstant>
  spirv.GlobalVariable @depthwiseconv2d_int_arg_2 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<4xi32>, UniformConstant>
  spirv.GlobalVariable @depthwiseconv2d_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<1x4x32762x4xi32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @depthwiseconv2d_int, @depthwiseconv2d_int_arg_0, @depthwiseconv2d_int_arg_1, @depthwiseconv2d_int_arg_2, @depthwiseconv2d_int_res_0
  spirv.ARM.Graph @depthwiseconv2d_int(%arg0: !spirv.arm.tensor<1x4x65537x1xi8>, %arg1: !spirv.arm.tensor<1x3x1x4xi8>, %arg2: !spirv.arm.tensor<4xi32>) -> (!spirv.arm.tensor<1x4x32762x4xi32>) {
    %5 = spirv.Constant dense<58> : !spirv.arm.tensor<1xi8>
    %6 = spirv.Constant dense<-106> : !spirv.arm.tensor<1xi8>
    %7 = spirv.Tosa.DepthwiseConv2D pad = [0, 0, 0, 0], stride = [1, 2], dilation = [7, 7], acc_type = <INT32>, local_bound = false, %arg0, %arg1, %arg2, %5, %6 : !spirv.arm.tensor<1x4x65537x1xi8>, !spirv.arm.tensor<1x3x1x4xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<1x4x32762x4xi32>
    spirv.ARM.GraphOutputs %7 : !spirv.arm.tensor<1x4x32762x4xi32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @depthwiseconv2d_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x4x65537x1xi8>, UniformConstant>
    spirv.GlobalVariable @depthwiseconv2d_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x3x1x4xi8>, UniformConstant>
    spirv.GlobalVariable @depthwiseconv2d_int_arg_2 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<4xi32>, UniformConstant>
    spirv.GlobalVariable @depthwiseconv2d_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<1x4x32762x4xi32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @depthwiseconv2d_int, @depthwiseconv2d_int_arg_0, @depthwiseconv2d_int_arg_1, @depthwiseconv2d_int_arg_2, @depthwiseconv2d_int_res_0
    spirv.ARM.Graph @depthwiseconv2d_int(%arg0: !spirv.arm.tensor<1x4x65537x1xi8>, %arg1: !spirv.arm.tensor<1x3x1x4xi8>, %arg2: !spirv.arm.tensor<4xi32>) -> !spirv.arm.tensor<1x4x32762x4xi32> {
      %cst = spirv.Constant dense<58> : !spirv.arm.tensor<1xi8>
      %cst_0 = spirv.Constant dense<-106> : !spirv.arm.tensor<1xi8>
      %0 = spirv.Tosa.DepthwiseConv2D pad = [0, 0, 0, 0], stride = [1, 2], dilation = [7, 7], acc_type = <INT32>, local_bound = false, %arg0, %arg1, %arg2, %cst, %cst_0 : !spirv.arm.tensor<1x4x65537x1xi8>, !spirv.arm.tensor<1x3x1x4xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<1x4x32762x4xi32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<1x4x32762x4xi32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "depthwiseconv2d_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<1x4x65537x1xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "depthwiseconv2d_int_arg_1", type = !spirv.ptr<!spirv.arm.tensor<1x3x1x4xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 2 : i32, descriptor_set = 0 : i32, sym_name = "depthwiseconv2d_int_arg_2", type = !spirv.ptr<!spirv.arm.tensor<4xi32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "depthwiseconv2d_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<1x4x32762x4xi32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @depthwiseconv2d_int, interface = [@depthwiseconv2d_int_arg_0, @depthwiseconv2d_int_arg_1, @depthwiseconv2d_int_arg_2, @depthwiseconv2d_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x4x65537x1xi8>, !spirv.arm.tensor<1x3x1x4xi8>, !spirv.arm.tensor<4xi32>) -> !spirv.arm.tensor<1x4x32762x4xi32>, sym_name = "depthwiseconv2d_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<1x4x65537x1xi8>, %arg1: !spirv.arm.tensor<1x3x1x4xi8>, %arg2: !spirv.arm.tensor<4xi32>):
      %0 = "spirv.Constant"() <{value = dense<58> : !spirv.arm.tensor<1xi8>}> : () -> !spirv.arm.tensor<1xi8>
      %1 = "spirv.Constant"() <{value = dense<-106> : !spirv.arm.tensor<1xi8>}> : () -> !spirv.arm.tensor<1xi8>
      %2 = "spirv.Tosa.DepthwiseConv2D"(%arg0, %arg1, %arg2, %0, %1) <{acc_type = #spirv.tosa_ext_acc_type<INT32>, dilation = dense<7> : !spirv.arm.tensor<2xi32>, local_bound = false, pad = dense<0> : !spirv.arm.tensor<4xi32>, stride = dense<[1, 2]> : !spirv.arm.tensor<2xi32>}> : (!spirv.arm.tensor<1x4x65537x1xi8>, !spirv.arm.tensor<1x3x1x4xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<1x4x32762x4xi32>
      "spirv.ARM.GraphOutputs"(%2) : (!spirv.arm.tensor<1x4x32762x4xi32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_53 {
            input: r#"spirv.module Logical Vulkan requires
  #spirv.vce<v1.5, [Shader, Int8, Int16, Int64, Linkage, CooperativeMatrixKHR, VulkanMemoryModel],
                   [SPV_KHR_storage_buffer_storage_class, SPV_KHR_cooperative_matrix]> {

  spirv.func @cooperative_matrix_length() "None" {
    %0 = spirv.KHR.CooperativeMatrixLength : !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>
    spirv.Return
  }

  spirv.func @cooperative_matrix_load_1(%ptr : !spirv.ptr<i32, StorageBuffer>, %stride : i32) "None" {
    %0 = spirv.KHR.CooperativeMatrixLoad %ptr, %stride, <RowMajor> :
      !spirv.ptr<i32, StorageBuffer>, i32 -> !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>
    spirv.Return
  }

  spirv.func @cooperative_matrix_load_2(%ptr : !spirv.ptr<f32, StorageBuffer>, %stride : i64) "None" {
    %0 = spirv.KHR.CooperativeMatrixLoad %ptr, %stride, <ColumnMajor>, <Volatile> :
      !spirv.ptr<f32, StorageBuffer>, i64 -> !spirv.coopmatrix<8x16xf32, Subgroup, MatrixAcc>
    spirv.Return
  }

  spirv.func @cooperative_matrix_load_3(%ptr : !spirv.ptr<i32, StorageBuffer>, %stride : i32) "None" {
    %0 = spirv.KHR.CooperativeMatrixLoad %ptr, %stride, <RowMajor>, <Aligned>, 16 :
      !spirv.ptr<i32, StorageBuffer>, i32 -> !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>
    spirv.Return
  }

  spirv.func @cooperative_matrix_store_1(%ptr : !spirv.ptr<i32, StorageBuffer>, %stride : i32,
                                         %m : !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>) "None" {
    spirv.KHR.CooperativeMatrixStore %ptr, %m, %stride, <RowMajor> :
      !spirv.ptr<i32, StorageBuffer>, !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>, i32

    spirv.KHR.CooperativeMatrixStore %ptr, %m, %stride, <RowMajor>, <Aligned>, 16 :
      !spirv.ptr<i32, StorageBuffer>, !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>, i32

    spirv.KHR.CooperativeMatrixStore %ptr, %m, %stride, <RowMajor>, <Volatile|Nontemporal> :
      !spirv.ptr<i32, StorageBuffer>, !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>, i32
    spirv.Return
  }

  spirv.func @cooperative_matrix_store_2(%ptr : !spirv.ptr<f32, Workgroup>, %stride : i64,
                                         %m : !spirv.coopmatrix<4x8xf32, Subgroup, MatrixB>) "None" {
    spirv.KHR.CooperativeMatrixStore %ptr, %m, %stride, <ColumnMajor>, <Nontemporal> :
      !spirv.ptr<f32, Workgroup>, !spirv.coopmatrix<4x8xf32, Subgroup, MatrixB>, i64
    spirv.Return
  }

  spirv.func @cooperative_matrix_muladd_1(%a : !spirv.coopmatrix<8x16xi8, Subgroup, MatrixA>,
                                          %b : !spirv.coopmatrix<16x8xi16, Subgroup, MatrixB>,
                                          %c : !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>) "None" {
    %p = spirv.KHR.CooperativeMatrixMulAdd %a, %b, %c : !spirv.coopmatrix<8x16xi8, Subgroup, MatrixA>,
                                                        !spirv.coopmatrix<16x8xi16, Subgroup, MatrixB>
                                                        -> !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>

    %q = spirv.KHR.CooperativeMatrixMulAdd %a, %b, %c,
                                           <ASigned> : !spirv.coopmatrix<8x16xi8, Subgroup, MatrixA>,
                                                       !spirv.coopmatrix<16x8xi16, Subgroup, MatrixB>
                                                       -> !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>

    %r = spirv.KHR.CooperativeMatrixMulAdd %a, %b, %c,
                                           <BSigned> : !spirv.coopmatrix<8x16xi8, Subgroup, MatrixA>,
                                                       !spirv.coopmatrix<16x8xi16, Subgroup, MatrixB>
                                                       -> !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>

    %s = spirv.KHR.CooperativeMatrixMulAdd %a, %b, %c,
                                           <ASigned|BSigned|ResultSigned|AccSat> :
                                           !spirv.coopmatrix<8x16xi8, Subgroup, MatrixA>,
                                           !spirv.coopmatrix<16x8xi16, Subgroup, MatrixB>
                                           -> !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>

    spirv.Return
  }

  spirv.func @cooperative_matrix_muladd_2(%a : !spirv.coopmatrix<8x8xf32, Workgroup, MatrixA>,
                                          %b : !spirv.coopmatrix<8x8xf32, Workgroup, MatrixB>,
                                          %c : !spirv.coopmatrix<8x8xf32, Workgroup, MatrixAcc>) "None" {
    %r = spirv.KHR.CooperativeMatrixMulAdd %a, %b, %c : !spirv.coopmatrix<8x8xf32, Workgroup, MatrixA>,
                                                        !spirv.coopmatrix<8x8xf32, Workgroup, MatrixB>
                                                        -> !spirv.coopmatrix<8x8xf32, Workgroup, MatrixAcc>

    spirv.Return
  }

}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.5, [Shader, Int8, Int16, Int64, Linkage, CooperativeMatrixKHR, VulkanMemoryModel], [SPV_KHR_storage_buffer_storage_class, SPV_KHR_cooperative_matrix]> {
    spirv.func @cooperative_matrix_length() "None" {
      %0 = spirv.KHR.CooperativeMatrixLength : !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>
      spirv.Return
    }
    spirv.func @cooperative_matrix_load_1(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32) "None" {
      %0 = spirv.KHR.CooperativeMatrixLoad %arg0, %arg1, <RowMajor> : !spirv.ptr<i32, StorageBuffer>, i32 -> !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>
      spirv.Return
    }
    spirv.func @cooperative_matrix_load_2(%arg0: !spirv.ptr<f32, StorageBuffer>, %arg1: i64) "None" {
      %0 = spirv.KHR.CooperativeMatrixLoad %arg0, %arg1, <ColumnMajor>, <Volatile> : !spirv.ptr<f32, StorageBuffer>, i64 -> !spirv.coopmatrix<8x16xf32, Subgroup, MatrixAcc>
      spirv.Return
    }
    spirv.func @cooperative_matrix_load_3(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32) "None" {
      %0 = spirv.KHR.CooperativeMatrixLoad %arg0, %arg1, <RowMajor>, <Aligned>, 16 : !spirv.ptr<i32, StorageBuffer>, i32 -> !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>
      spirv.Return
    }
    spirv.func @cooperative_matrix_store_1(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32, %arg2: !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>) "None" {
      spirv.KHR.CooperativeMatrixStore %arg0, %arg2, %arg1, <RowMajor> : !spirv.ptr<i32, StorageBuffer>, !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>, i32
      spirv.KHR.CooperativeMatrixStore %arg0, %arg2, %arg1, <RowMajor>, <Aligned>, 16 : !spirv.ptr<i32, StorageBuffer>, !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>, i32
      spirv.KHR.CooperativeMatrixStore %arg0, %arg2, %arg1, <RowMajor>, <Volatile|Nontemporal> : !spirv.ptr<i32, StorageBuffer>, !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>, i32
      spirv.Return
    }
    spirv.func @cooperative_matrix_store_2(%arg0: !spirv.ptr<f32, Workgroup>, %arg1: i64, %arg2: !spirv.coopmatrix<4x8xf32, Subgroup, MatrixB>) "None" {
      spirv.KHR.CooperativeMatrixStore %arg0, %arg2, %arg1, <ColumnMajor>, <Nontemporal> : !spirv.ptr<f32, Workgroup>, !spirv.coopmatrix<4x8xf32, Subgroup, MatrixB>, i64
      spirv.Return
    }
    spirv.func @cooperative_matrix_muladd_1(%arg0: !spirv.coopmatrix<8x16xi8, Subgroup, MatrixA>, %arg1: !spirv.coopmatrix<16x8xi16, Subgroup, MatrixB>, %arg2: !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>) "None" {
      %0 = spirv.KHR.CooperativeMatrixMulAdd %arg0, %arg1, %arg2 : !spirv.coopmatrix<8x16xi8, Subgroup, MatrixA>, !spirv.coopmatrix<16x8xi16, Subgroup, MatrixB> -> !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>
      %1 = spirv.KHR.CooperativeMatrixMulAdd %arg0, %arg1, %arg2, <ASigned> : !spirv.coopmatrix<8x16xi8, Subgroup, MatrixA>, !spirv.coopmatrix<16x8xi16, Subgroup, MatrixB> -> !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>
      %2 = spirv.KHR.CooperativeMatrixMulAdd %arg0, %arg1, %arg2, <BSigned> : !spirv.coopmatrix<8x16xi8, Subgroup, MatrixA>, !spirv.coopmatrix<16x8xi16, Subgroup, MatrixB> -> !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>
      %3 = spirv.KHR.CooperativeMatrixMulAdd %arg0, %arg1, %arg2, <ASigned|BSigned|ResultSigned|AccSat> : !spirv.coopmatrix<8x16xi8, Subgroup, MatrixA>, !spirv.coopmatrix<16x8xi16, Subgroup, MatrixB> -> !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>
      spirv.Return
    }
    spirv.func @cooperative_matrix_muladd_2(%arg0: !spirv.coopmatrix<8x8xf32, Workgroup, MatrixA>, %arg1: !spirv.coopmatrix<8x8xf32, Workgroup, MatrixB>, %arg2: !spirv.coopmatrix<8x8xf32, Workgroup, MatrixAcc>) "None" {
      %0 = spirv.KHR.CooperativeMatrixMulAdd %arg0, %arg1, %arg2 : !spirv.coopmatrix<8x8xf32, Workgroup, MatrixA>, !spirv.coopmatrix<8x8xf32, Workgroup, MatrixB> -> !spirv.coopmatrix<8x8xf32, Workgroup, MatrixAcc>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.5, [Shader, Int8, Int16, Int64, Linkage, CooperativeMatrixKHR, VulkanMemoryModel], [SPV_KHR_storage_buffer_storage_class, SPV_KHR_cooperative_matrix]>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "cooperative_matrix_length"}> ({
      %8 = "spirv.KHR.CooperativeMatrixLength"() <{cooperative_matrix_type = !spirv.coopmatrix<2x2xi32, Subgroup, MatrixB>}> : () -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<i32, StorageBuffer>, i32) -> (), sym_name = "cooperative_matrix_load_1"}> ({
    ^bb0(%arg16: !spirv.ptr<i32, StorageBuffer>, %arg17: i32):
      %7 = "spirv.KHR.CooperativeMatrixLoad"(%arg16, %arg17) <{matrix_layout = #spirv.coop_matrix_layout_khr<RowMajor>}> : (!spirv.ptr<i32, StorageBuffer>, i32) -> !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<f32, StorageBuffer>, i64) -> (), sym_name = "cooperative_matrix_load_2"}> ({
    ^bb0(%arg14: !spirv.ptr<f32, StorageBuffer>, %arg15: i64):
      %6 = "spirv.KHR.CooperativeMatrixLoad"(%arg14, %arg15) <{matrix_layout = #spirv.coop_matrix_layout_khr<ColumnMajor>, memory_operand = #spirv.memory_access<Volatile>}> : (!spirv.ptr<f32, StorageBuffer>, i64) -> !spirv.coopmatrix<8x16xf32, Subgroup, MatrixAcc>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<i32, StorageBuffer>, i32) -> (), sym_name = "cooperative_matrix_load_3"}> ({
    ^bb0(%arg12: !spirv.ptr<i32, StorageBuffer>, %arg13: i32):
      %5 = "spirv.KHR.CooperativeMatrixLoad"(%arg12, %arg13) <{alignment = 16 : i32, matrix_layout = #spirv.coop_matrix_layout_khr<RowMajor>, memory_operand = #spirv.memory_access<Aligned>}> : (!spirv.ptr<i32, StorageBuffer>, i32) -> !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<i32, StorageBuffer>, i32, !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>) -> (), sym_name = "cooperative_matrix_store_1"}> ({
    ^bb0(%arg9: !spirv.ptr<i32, StorageBuffer>, %arg10: i32, %arg11: !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>):
      "spirv.KHR.CooperativeMatrixStore"(%arg9, %arg11, %arg10) <{matrix_layout = #spirv.coop_matrix_layout_khr<RowMajor>}> : (!spirv.ptr<i32, StorageBuffer>, !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>, i32) -> ()
      "spirv.KHR.CooperativeMatrixStore"(%arg9, %arg11, %arg10) <{alignment = 16 : i32, matrix_layout = #spirv.coop_matrix_layout_khr<RowMajor>, memory_operand = #spirv.memory_access<Aligned>}> : (!spirv.ptr<i32, StorageBuffer>, !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>, i32) -> ()
      "spirv.KHR.CooperativeMatrixStore"(%arg9, %arg11, %arg10) <{matrix_layout = #spirv.coop_matrix_layout_khr<RowMajor>, memory_operand = #spirv.memory_access<Volatile|Nontemporal>}> : (!spirv.ptr<i32, StorageBuffer>, !spirv.coopmatrix<16x8xi32, Workgroup, MatrixA>, i32) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<f32, Workgroup>, i64, !spirv.coopmatrix<4x8xf32, Subgroup, MatrixB>) -> (), sym_name = "cooperative_matrix_store_2"}> ({
    ^bb0(%arg6: !spirv.ptr<f32, Workgroup>, %arg7: i64, %arg8: !spirv.coopmatrix<4x8xf32, Subgroup, MatrixB>):
      "spirv.KHR.CooperativeMatrixStore"(%arg6, %arg8, %arg7) <{matrix_layout = #spirv.coop_matrix_layout_khr<ColumnMajor>, memory_operand = #spirv.memory_access<Nontemporal>}> : (!spirv.ptr<f32, Workgroup>, !spirv.coopmatrix<4x8xf32, Subgroup, MatrixB>, i64) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<8x16xi8, Subgroup, MatrixA>, !spirv.coopmatrix<16x8xi16, Subgroup, MatrixB>, !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>) -> (), sym_name = "cooperative_matrix_muladd_1"}> ({
    ^bb0(%arg3: !spirv.coopmatrix<8x16xi8, Subgroup, MatrixA>, %arg4: !spirv.coopmatrix<16x8xi16, Subgroup, MatrixB>, %arg5: !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>):
      %1 = "spirv.KHR.CooperativeMatrixMulAdd"(%arg3, %arg4, %arg5) : (!spirv.coopmatrix<8x16xi8, Subgroup, MatrixA>, !spirv.coopmatrix<16x8xi16, Subgroup, MatrixB>, !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>) -> !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>
      %2 = "spirv.KHR.CooperativeMatrixMulAdd"(%arg3, %arg4, %arg5) <{matrix_operands = #spirv.cooperative_matrix_operands_khr<ASigned>}> : (!spirv.coopmatrix<8x16xi8, Subgroup, MatrixA>, !spirv.coopmatrix<16x8xi16, Subgroup, MatrixB>, !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>) -> !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>
      %3 = "spirv.KHR.CooperativeMatrixMulAdd"(%arg3, %arg4, %arg5) <{matrix_operands = #spirv.cooperative_matrix_operands_khr<BSigned>}> : (!spirv.coopmatrix<8x16xi8, Subgroup, MatrixA>, !spirv.coopmatrix<16x8xi16, Subgroup, MatrixB>, !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>) -> !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>
      %4 = "spirv.KHR.CooperativeMatrixMulAdd"(%arg3, %arg4, %arg5) <{matrix_operands = #spirv.cooperative_matrix_operands_khr<ASigned|BSigned|ResultSigned|AccSat>}> : (!spirv.coopmatrix<8x16xi8, Subgroup, MatrixA>, !spirv.coopmatrix<16x8xi16, Subgroup, MatrixB>, !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>) -> !spirv.coopmatrix<8x8xi32, Subgroup, MatrixAcc>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<8x8xf32, Workgroup, MatrixA>, !spirv.coopmatrix<8x8xf32, Workgroup, MatrixB>, !spirv.coopmatrix<8x8xf32, Workgroup, MatrixAcc>) -> (), sym_name = "cooperative_matrix_muladd_2"}> ({
    ^bb0(%arg0: !spirv.coopmatrix<8x8xf32, Workgroup, MatrixA>, %arg1: !spirv.coopmatrix<8x8xf32, Workgroup, MatrixB>, %arg2: !spirv.coopmatrix<8x8xf32, Workgroup, MatrixAcc>):
      %0 = "spirv.KHR.CooperativeMatrixMulAdd"(%arg0, %arg1, %arg2) : (!spirv.coopmatrix<8x8xf32, Workgroup, MatrixA>, !spirv.coopmatrix<8x8xf32, Workgroup, MatrixB>, !spirv.coopmatrix<8x8xf32, Workgroup, MatrixAcc>) -> !spirv.coopmatrix<8x8xf32, Workgroup, MatrixAcc>
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_54 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.3, [Shader, GroupNonUniformBallot, Linkage], []> {
  spirv.func @group_non_uniform_ballot_bit_count(%value: vector<4xi32>) -> i32 "None" {
    %0 = spirv.GroupNonUniformBallotBitCount <Subgroup> <Reduce> %value : vector<4xi32> -> i32
    spirv.ReturnValue %0 : i32
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.3, [Shader, GroupNonUniformBallot, Linkage], []> {
    spirv.func @group_non_uniform_ballot_bit_count(%arg0: vector<4xi32>) -> i32 "None" {
      %0 = spirv.GroupNonUniformBallotBitCount <Subgroup> <Reduce> %arg0 : vector<4xi32> -> i32
      spirv.ReturnValue %0 : i32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.3, [Shader, GroupNonUniformBallot, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>) -> i32, sym_name = "group_non_uniform_ballot_bit_count"}> ({
    ^bb0(%arg0: vector<4xi32>):
      %0 = "spirv.GroupNonUniformBallotBitCount"(%arg0) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (vector<4xi32>) -> i32
      "spirv.ReturnValue"(%0) : (i32) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_55 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Erf - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @erf_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<47x38x51xf32>, UniformConstant>
  spirv.GlobalVariable @erf_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<47x38x51xf32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @erf_fp, @erf_fp_arg_0, @erf_fp_res_0
  spirv.ARM.Graph @erf_fp(%arg0: !spirv.arm.tensor<47x38x51xf32>) -> (!spirv.arm.tensor<47x38x51xf32>) {
    %0 = spirv.Tosa.Erf %arg0 : !spirv.arm.tensor<47x38x51xf32> -> !spirv.arm.tensor<47x38x51xf32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<47x38x51xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @erf_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<47x38x51xf32>, UniformConstant>
    spirv.GlobalVariable @erf_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<47x38x51xf32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @erf_fp, @erf_fp_arg_0, @erf_fp_res_0
    spirv.ARM.Graph @erf_fp(%arg0: !spirv.arm.tensor<47x38x51xf32>) -> !spirv.arm.tensor<47x38x51xf32> {
      %0 = spirv.Tosa.Erf %arg0 : !spirv.arm.tensor<47x38x51xf32> -> !spirv.arm.tensor<47x38x51xf32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<47x38x51xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "erf_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<47x38x51xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "erf_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<47x38x51xf32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @erf_fp, interface = [@erf_fp_arg_0, @erf_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<47x38x51xf32>) -> !spirv.arm.tensor<47x38x51xf32>, sym_name = "erf_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<47x38x51xf32>):
      %0 = "spirv.Tosa.Erf"(%arg0) : (!spirv.arm.tensor<47x38x51xf32>) -> !spirv.arm.tensor<47x38x51xf32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<47x38x51xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_56 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Abs - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @abs_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<5x1x4x4xi32>, UniformConstant>
  spirv.GlobalVariable @abs_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<5x1x4x4xi32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @abs_int, @abs_int_arg_0, @abs_int_res_0
  spirv.ARM.Graph @abs_int(%arg0: !spirv.arm.tensor<5x1x4x4xi32>) -> (!spirv.arm.tensor<5x1x4x4xi32>) {
    %0 = spirv.Tosa.Abs %arg0 : !spirv.arm.tensor<5x1x4x4xi32> -> !spirv.arm.tensor<5x1x4x4xi32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<5x1x4x4xi32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @abs_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<5x1x4x4xi32>, UniformConstant>
    spirv.GlobalVariable @abs_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<5x1x4x4xi32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @abs_int, @abs_int_arg_0, @abs_int_res_0
    spirv.ARM.Graph @abs_int(%arg0: !spirv.arm.tensor<5x1x4x4xi32>) -> !spirv.arm.tensor<5x1x4x4xi32> {
      %0 = spirv.Tosa.Abs %arg0 : !spirv.arm.tensor<5x1x4x4xi32> -> !spirv.arm.tensor<5x1x4x4xi32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<5x1x4x4xi32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "abs_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<5x1x4x4xi32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "abs_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<5x1x4x4xi32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @abs_int, interface = [@abs_int_arg_0, @abs_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<5x1x4x4xi32>) -> !spirv.arm.tensor<5x1x4x4xi32>, sym_name = "abs_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<5x1x4x4xi32>):
      %0 = "spirv.Tosa.Abs"(%arg0) : (!spirv.arm.tensor<5x1x4x4xi32>) -> !spirv.arm.tensor<5x1x4x4xi32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<5x1x4x4xi32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_57 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Cos - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @cos_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<44x49x51xf32>, UniformConstant>
  spirv.GlobalVariable @cos_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<44x49x51xf32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @cos_fp, @cos_fp_arg_0, @cos_fp_res_0
  spirv.ARM.Graph @cos_fp(%arg0: !spirv.arm.tensor<44x49x51xf32>) -> (!spirv.arm.tensor<44x49x51xf32>) {
    %0 = spirv.Tosa.Cos %arg0 : !spirv.arm.tensor<44x49x51xf32> -> !spirv.arm.tensor<44x49x51xf32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<44x49x51xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @cos_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<44x49x51xf32>, UniformConstant>
    spirv.GlobalVariable @cos_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<44x49x51xf32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @cos_fp, @cos_fp_arg_0, @cos_fp_res_0
    spirv.ARM.Graph @cos_fp(%arg0: !spirv.arm.tensor<44x49x51xf32>) -> !spirv.arm.tensor<44x49x51xf32> {
      %0 = spirv.Tosa.Cos %arg0 : !spirv.arm.tensor<44x49x51xf32> -> !spirv.arm.tensor<44x49x51xf32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<44x49x51xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "cos_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<44x49x51xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "cos_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<44x49x51xf32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @cos_fp, interface = [@cos_fp_arg_0, @cos_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<44x49x51xf32>) -> !spirv.arm.tensor<44x49x51xf32>, sym_name = "cos_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<44x49x51xf32>):
      %0 = "spirv.Tosa.Cos"(%arg0) : (!spirv.arm.tensor<44x49x51xf32>) -> !spirv.arm.tensor<44x49x51xf32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<44x49x51xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_58 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Exp - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @exp_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<37x53x47xf32>, UniformConstant>
  spirv.GlobalVariable @exp_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<37x53x47xf32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @exp_fp, @exp_fp_arg_0, @exp_fp_res_0
  spirv.ARM.Graph @exp_fp(%arg0: !spirv.arm.tensor<37x53x47xf32>) -> (!spirv.arm.tensor<37x53x47xf32>) {
    %0 = spirv.Tosa.Exp %arg0 : !spirv.arm.tensor<37x53x47xf32> -> !spirv.arm.tensor<37x53x47xf32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<37x53x47xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @exp_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<37x53x47xf32>, UniformConstant>
    spirv.GlobalVariable @exp_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<37x53x47xf32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @exp_fp, @exp_fp_arg_0, @exp_fp_res_0
    spirv.ARM.Graph @exp_fp(%arg0: !spirv.arm.tensor<37x53x47xf32>) -> !spirv.arm.tensor<37x53x47xf32> {
      %0 = spirv.Tosa.Exp %arg0 : !spirv.arm.tensor<37x53x47xf32> -> !spirv.arm.tensor<37x53x47xf32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<37x53x47xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "exp_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<37x53x47xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "exp_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<37x53x47xf32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @exp_fp, interface = [@exp_fp_arg_0, @exp_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<37x53x47xf32>) -> !spirv.arm.tensor<37x53x47xf32>, sym_name = "exp_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<37x53x47xf32>):
      %0 = "spirv.Tosa.Exp"(%arg0) : (!spirv.arm.tensor<37x53x47xf32>) -> !spirv.arm.tensor<37x53x47xf32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<37x53x47xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_59 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Log - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @log_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<45x43x36xf16>, UniformConstant>
  spirv.GlobalVariable @log_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<45x43x36xf16>, UniformConstant>
  spirv.ARM.GraphEntryPoint @log_fp, @log_fp_arg_0, @log_fp_res_0
  spirv.ARM.Graph @log_fp(%arg0: !spirv.arm.tensor<45x43x36xf16>) -> (!spirv.arm.tensor<45x43x36xf16>) {
    %0 = spirv.Tosa.Log %arg0 : !spirv.arm.tensor<45x43x36xf16> -> !spirv.arm.tensor<45x43x36xf16>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<45x43x36xf16>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @log_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<45x43x36xf16>, UniformConstant>
    spirv.GlobalVariable @log_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<45x43x36xf16>, UniformConstant>
    spirv.ARM.GraphEntryPoint @log_fp, @log_fp_arg_0, @log_fp_res_0
    spirv.ARM.Graph @log_fp(%arg0: !spirv.arm.tensor<45x43x36xf16>) -> !spirv.arm.tensor<45x43x36xf16> {
      %0 = spirv.Tosa.Log %arg0 : !spirv.arm.tensor<45x43x36xf16> -> !spirv.arm.tensor<45x43x36xf16>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<45x43x36xf16>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "log_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<45x43x36xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "log_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<45x43x36xf16>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @log_fp, interface = [@log_fp_arg_0, @log_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<45x43x36xf16>) -> !spirv.arm.tensor<45x43x36xf16>, sym_name = "log_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<45x43x36xf16>):
      %0 = "spirv.Tosa.Log"(%arg0) : (!spirv.arm.tensor<45x43x36xf16>) -> !spirv.arm.tensor<45x43x36xf16>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<45x43x36xf16>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_60 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Sin - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @sin_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<49x38x58xf16>, UniformConstant>
  spirv.GlobalVariable @sin_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<49x38x58xf16>, UniformConstant>
  spirv.ARM.GraphEntryPoint @sin_fp, @sin_fp_arg_0, @sin_fp_res_0
  spirv.ARM.Graph @sin_fp(%arg0: !spirv.arm.tensor<49x38x58xf16>) -> (!spirv.arm.tensor<49x38x58xf16>) {
    %0 = spirv.Tosa.Sin %arg0 : !spirv.arm.tensor<49x38x58xf16> -> !spirv.arm.tensor<49x38x58xf16>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<49x38x58xf16>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @sin_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<49x38x58xf16>, UniformConstant>
    spirv.GlobalVariable @sin_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<49x38x58xf16>, UniformConstant>
    spirv.ARM.GraphEntryPoint @sin_fp, @sin_fp_arg_0, @sin_fp_res_0
    spirv.ARM.Graph @sin_fp(%arg0: !spirv.arm.tensor<49x38x58xf16>) -> !spirv.arm.tensor<49x38x58xf16> {
      %0 = spirv.Tosa.Sin %arg0 : !spirv.arm.tensor<49x38x58xf16> -> !spirv.arm.tensor<49x38x58xf16>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<49x38x58xf16>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "sin_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<49x38x58xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "sin_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<49x38x58xf16>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @sin_fp, interface = [@sin_fp_arg_0, @sin_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<49x38x58xf16>) -> !spirv.arm.tensor<49x38x58xf16>, sym_name = "sin_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<49x38x58xf16>):
      %0 = "spirv.Tosa.Sin"(%arg0) : (!spirv.arm.tensor<49x38x58xf16>) -> !spirv.arm.tensor<49x38x58xf16>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<49x38x58xf16>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_61 {
            input: r#"spirv.module Logical GLSL450 requires
  #spirv.vce<v1.0, [Shader, Linkage, ExpectAssumeKHR], [SPV_KHR_expect_assume]> {

  spirv.func @assume_true(%arg : i1) "None" {
    spirv.KHR.AssumeTrue %arg
    spirv.Return
  }

  spirv.func @expect_scalar_int(%val : i32, %expected : i32) -> i32 "None" {
    %0 = spirv.KHR.Expect %val, %expected : i32
    spirv.ReturnValue %0 : i32
  }

  spirv.func @expect_scalar_bool(%val : i1, %expected : i1) -> i1 "None" {
    %0 = spirv.KHR.Expect %val, %expected : i1
    spirv.ReturnValue %0 : i1
  }

  spirv.func @expect_vector_int(%val : vector<4xi32>, %expected : vector<4xi32>) -> vector<4xi32> "None" {
    %0 = spirv.KHR.Expect %val, %expected : vector<4xi32>
    spirv.ReturnValue %0 : vector<4xi32>
  }

  spirv.func @expect_vector_bool(%val : vector<4xi1>, %expected : vector<4xi1>) -> vector<4xi1> "None" {
    %0 = spirv.KHR.Expect %val, %expected : vector<4xi1>
    spirv.ReturnValue %0 : vector<4xi1>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, ExpectAssumeKHR], [SPV_KHR_expect_assume]> {
    spirv.func @assume_true(%arg0: i1) "None" {
      spirv.KHR.AssumeTrue %arg0
      spirv.Return
    }
    spirv.func @expect_scalar_int(%arg0: i32, %arg1: i32) -> i32 "None" {
      %0 = spirv.KHR.Expect %arg0, %arg1 : i32
      spirv.ReturnValue %0 : i32
    }
    spirv.func @expect_scalar_bool(%arg0: i1, %arg1: i1) -> i1 "None" {
      %0 = spirv.KHR.Expect %arg0, %arg1 : i1
      spirv.ReturnValue %0 : i1
    }
    spirv.func @expect_vector_int(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<4xi32> "None" {
      %0 = spirv.KHR.Expect %arg0, %arg1 : vector<4xi32>
      spirv.ReturnValue %0 : vector<4xi32>
    }
    spirv.func @expect_vector_bool(%arg0: vector<4xi1>, %arg1: vector<4xi1>) -> vector<4xi1> "None" {
      %0 = spirv.KHR.Expect %arg0, %arg1 : vector<4xi1>
      spirv.ReturnValue %0 : vector<4xi1>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage, ExpectAssumeKHR], [SPV_KHR_expect_assume]>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> (), sym_name = "assume_true"}> ({
    ^bb0(%arg8: i1):
      "spirv.KHR.AssumeTrue"(%arg8) : (i1) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, i32) -> i32, sym_name = "expect_scalar_int"}> ({
    ^bb0(%arg6: i32, %arg7: i32):
      %3 = "spirv.KHR.Expect"(%arg6, %arg7) : (i32, i32) -> i32
      "spirv.ReturnValue"(%3) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1, i1) -> i1, sym_name = "expect_scalar_bool"}> ({
    ^bb0(%arg4: i1, %arg5: i1):
      %2 = "spirv.KHR.Expect"(%arg4, %arg5) : (i1, i1) -> i1
      "spirv.ReturnValue"(%2) : (i1) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> vector<4xi32>, sym_name = "expect_vector_int"}> ({
    ^bb0(%arg2: vector<4xi32>, %arg3: vector<4xi32>):
      %1 = "spirv.KHR.Expect"(%arg2, %arg3) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
      "spirv.ReturnValue"(%1) : (vector<4xi32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi1>, vector<4xi1>) -> vector<4xi1>, sym_name = "expect_vector_bool"}> ({
    ^bb0(%arg0: vector<4xi1>, %arg1: vector<4xi1>):
      %0 = "spirv.KHR.Expect"(%arg0, %arg1) : (vector<4xi1>, vector<4xi1>) -> vector<4xi1>
      "spirv.ReturnValue"(%0) : (vector<4xi1>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_62 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Tanh - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @tanh_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<46x50x36xf16>, UniformConstant>
  spirv.GlobalVariable @tanh_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<46x50x36xf16>, UniformConstant>
  spirv.ARM.GraphEntryPoint @tanh_fp, @tanh_fp_arg_0, @tanh_fp_res_0
  spirv.ARM.Graph @tanh_fp(%arg0: !spirv.arm.tensor<46x50x36xf16>) -> (!spirv.arm.tensor<46x50x36xf16>) {
    %0 = spirv.Tosa.Tanh %arg0 : !spirv.arm.tensor<46x50x36xf16> -> !spirv.arm.tensor<46x50x36xf16>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<46x50x36xf16>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @tanh_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<46x50x36xf16>, UniformConstant>
    spirv.GlobalVariable @tanh_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<46x50x36xf16>, UniformConstant>
    spirv.ARM.GraphEntryPoint @tanh_fp, @tanh_fp_arg_0, @tanh_fp_res_0
    spirv.ARM.Graph @tanh_fp(%arg0: !spirv.arm.tensor<46x50x36xf16>) -> !spirv.arm.tensor<46x50x36xf16> {
      %0 = spirv.Tosa.Tanh %arg0 : !spirv.arm.tensor<46x50x36xf16> -> !spirv.arm.tensor<46x50x36xf16>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<46x50x36xf16>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "tanh_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<46x50x36xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "tanh_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<46x50x36xf16>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @tanh_fp, interface = [@tanh_fp_arg_0, @tanh_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<46x50x36xf16>) -> !spirv.arm.tensor<46x50x36xf16>, sym_name = "tanh_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<46x50x36xf16>):
      %0 = "spirv.Tosa.Tanh"(%arg0) : (!spirv.arm.tensor<46x50x36xf16>) -> !spirv.arm.tensor<46x50x36xf16>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<46x50x36xf16>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_63 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Ceil - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @ceil_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<46x55x53xf16>, UniformConstant>
  spirv.GlobalVariable @ceil_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<46x55x53xf16>, UniformConstant>
  spirv.ARM.GraphEntryPoint @ceil_fp, @ceil_fp_arg_0, @ceil_fp_res_0
  spirv.ARM.Graph @ceil_fp(%arg0: !spirv.arm.tensor<46x55x53xf16>) -> (!spirv.arm.tensor<46x55x53xf16>) {
    %0 = spirv.Tosa.Ceil %arg0 : !spirv.arm.tensor<46x55x53xf16> -> !spirv.arm.tensor<46x55x53xf16>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<46x55x53xf16>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @ceil_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<46x55x53xf16>, UniformConstant>
    spirv.GlobalVariable @ceil_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<46x55x53xf16>, UniformConstant>
    spirv.ARM.GraphEntryPoint @ceil_fp, @ceil_fp_arg_0, @ceil_fp_res_0
    spirv.ARM.Graph @ceil_fp(%arg0: !spirv.arm.tensor<46x55x53xf16>) -> !spirv.arm.tensor<46x55x53xf16> {
      %0 = spirv.Tosa.Ceil %arg0 : !spirv.arm.tensor<46x55x53xf16> -> !spirv.arm.tensor<46x55x53xf16>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<46x55x53xf16>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "ceil_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<46x55x53xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "ceil_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<46x55x53xf16>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @ceil_fp, interface = [@ceil_fp_arg_0, @ceil_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<46x55x53xf16>) -> !spirv.arm.tensor<46x55x53xf16>, sym_name = "ceil_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<46x55x53xf16>):
      %0 = "spirv.Tosa.Ceil"(%arg0) : (!spirv.arm.tensor<46x55x53xf16>) -> !spirv.arm.tensor<46x55x53xf16>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<46x55x53xf16>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_64 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Clz - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @clz_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<14x10x7x5xi32>, UniformConstant>
  spirv.GlobalVariable @clz_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<14x10x7x5xi32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @clz_int, @clz_int_arg_0, @clz_int_res_0
  spirv.ARM.Graph @clz_int(%arg0: !spirv.arm.tensor<14x10x7x5xi32>) -> (!spirv.arm.tensor<14x10x7x5xi32>) {
    %0 = spirv.Tosa.Clz %arg0 : !spirv.arm.tensor<14x10x7x5xi32> -> !spirv.arm.tensor<14x10x7x5xi32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<14x10x7x5xi32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @clz_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<14x10x7x5xi32>, UniformConstant>
    spirv.GlobalVariable @clz_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<14x10x7x5xi32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @clz_int, @clz_int_arg_0, @clz_int_res_0
    spirv.ARM.Graph @clz_int(%arg0: !spirv.arm.tensor<14x10x7x5xi32>) -> !spirv.arm.tensor<14x10x7x5xi32> {
      %0 = spirv.Tosa.Clz %arg0 : !spirv.arm.tensor<14x10x7x5xi32> -> !spirv.arm.tensor<14x10x7x5xi32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<14x10x7x5xi32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "clz_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<14x10x7x5xi32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "clz_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<14x10x7x5xi32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @clz_int, interface = [@clz_int_arg_0, @clz_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<14x10x7x5xi32>) -> !spirv.arm.tensor<14x10x7x5xi32>, sym_name = "clz_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<14x10x7x5xi32>):
      %0 = "spirv.Tosa.Clz"(%arg0) : (!spirv.arm.tensor<14x10x7x5xi32>) -> !spirv.arm.tensor<14x10x7x5xi32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<14x10x7x5xi32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_65 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Cast - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @cast_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<11x5x14x4xf32>, UniformConstant>
  spirv.GlobalVariable @cast_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<11x5x14x4xf16>, UniformConstant>
  spirv.ARM.GraphEntryPoint @cast_fp, @cast_fp_arg_0, @cast_fp_res_0
  spirv.ARM.Graph @cast_fp(%arg0: !spirv.arm.tensor<11x5x14x4xf32>) -> (!spirv.arm.tensor<11x5x14x4xf16>) {
    %0 = spirv.Tosa.Cast %arg0 : !spirv.arm.tensor<11x5x14x4xf32> -> !spirv.arm.tensor<11x5x14x4xf16>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<11x5x14x4xf16>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @cast_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<11x5x14x4xf32>, UniformConstant>
    spirv.GlobalVariable @cast_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<11x5x14x4xf16>, UniformConstant>
    spirv.ARM.GraphEntryPoint @cast_fp, @cast_fp_arg_0, @cast_fp_res_0
    spirv.ARM.Graph @cast_fp(%arg0: !spirv.arm.tensor<11x5x14x4xf32>) -> !spirv.arm.tensor<11x5x14x4xf16> {
      %0 = spirv.Tosa.Cast %arg0 : !spirv.arm.tensor<11x5x14x4xf32> -> !spirv.arm.tensor<11x5x14x4xf16>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<11x5x14x4xf16>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "cast_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<11x5x14x4xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "cast_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<11x5x14x4xf16>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @cast_fp, interface = [@cast_fp_arg_0, @cast_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<11x5x14x4xf32>) -> !spirv.arm.tensor<11x5x14x4xf16>, sym_name = "cast_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<11x5x14x4xf32>):
      %0 = "spirv.Tosa.Cast"(%arg0) : (!spirv.arm.tensor<11x5x14x4xf32>) -> !spirv.arm.tensor<11x5x14x4xf16>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<11x5x14x4xf16>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_66 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Floor - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @floor_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<40x52x42xf32>, UniformConstant>
  spirv.GlobalVariable @floor_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<40x52x42xf32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @floor_fp, @floor_fp_arg_0, @floor_fp_res_0
  spirv.ARM.Graph @floor_fp(%arg0: !spirv.arm.tensor<40x52x42xf32>) -> (!spirv.arm.tensor<40x52x42xf32>) {
    %0 = spirv.Tosa.Floor %arg0 : !spirv.arm.tensor<40x52x42xf32> -> !spirv.arm.tensor<40x52x42xf32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<40x52x42xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @floor_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<40x52x42xf32>, UniformConstant>
    spirv.GlobalVariable @floor_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<40x52x42xf32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @floor_fp, @floor_fp_arg_0, @floor_fp_res_0
    spirv.ARM.Graph @floor_fp(%arg0: !spirv.arm.tensor<40x52x42xf32>) -> !spirv.arm.tensor<40x52x42xf32> {
      %0 = spirv.Tosa.Floor %arg0 : !spirv.arm.tensor<40x52x42xf32> -> !spirv.arm.tensor<40x52x42xf32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<40x52x42xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "floor_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<40x52x42xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "floor_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<40x52x42xf32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @floor_fp, interface = [@floor_fp_arg_0, @floor_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<40x52x42xf32>) -> !spirv.arm.tensor<40x52x42xf32>, sym_name = "floor_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<40x52x42xf32>):
      %0 = "spirv.Tosa.Floor"(%arg0) : (!spirv.arm.tensor<40x52x42xf32>) -> !spirv.arm.tensor<40x52x42xf32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<40x52x42xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_67 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Rsqrt - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @rsqrt_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<40x57x56xf32>, UniformConstant>
  spirv.GlobalVariable @rsqrt_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<40x57x56xf32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @rsqrt_fp, @rsqrt_fp_arg_0, @rsqrt_fp_res_0
  spirv.ARM.Graph @rsqrt_fp(%arg0: !spirv.arm.tensor<40x57x56xf32>) -> (!spirv.arm.tensor<40x57x56xf32>) {
    %0 = spirv.Tosa.Rsqrt %arg0 : !spirv.arm.tensor<40x57x56xf32> -> !spirv.arm.tensor<40x57x56xf32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<40x57x56xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @rsqrt_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<40x57x56xf32>, UniformConstant>
    spirv.GlobalVariable @rsqrt_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<40x57x56xf32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @rsqrt_fp, @rsqrt_fp_arg_0, @rsqrt_fp_res_0
    spirv.ARM.Graph @rsqrt_fp(%arg0: !spirv.arm.tensor<40x57x56xf32>) -> !spirv.arm.tensor<40x57x56xf32> {
      %0 = spirv.Tosa.Rsqrt %arg0 : !spirv.arm.tensor<40x57x56xf32> -> !spirv.arm.tensor<40x57x56xf32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<40x57x56xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "rsqrt_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<40x57x56xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "rsqrt_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<40x57x56xf32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @rsqrt_fp, interface = [@rsqrt_fp_arg_0, @rsqrt_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<40x57x56xf32>) -> !spirv.arm.tensor<40x57x56xf32>, sym_name = "rsqrt_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<40x57x56xf32>):
      %0 = "spirv.Tosa.Rsqrt"(%arg0) : (!spirv.arm.tensor<40x57x56xf32>) -> !spirv.arm.tensor<40x57x56xf32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<40x57x56xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_68 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Sigmoid - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @sigmoid_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<28x43x45xf32>, UniformConstant>
  spirv.GlobalVariable @sigmoid_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<28x43x45xf32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @sigmoid_fp, @sigmoid_fp_arg_0, @sigmoid_fp_res_0
  spirv.ARM.Graph @sigmoid_fp(%arg0: !spirv.arm.tensor<28x43x45xf32>) -> (!spirv.arm.tensor<28x43x45xf32>) {
    %0 = spirv.Tosa.Sigmoid %arg0 : !spirv.arm.tensor<28x43x45xf32> -> !spirv.arm.tensor<28x43x45xf32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<28x43x45xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @sigmoid_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<28x43x45xf32>, UniformConstant>
    spirv.GlobalVariable @sigmoid_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<28x43x45xf32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @sigmoid_fp, @sigmoid_fp_arg_0, @sigmoid_fp_res_0
    spirv.ARM.Graph @sigmoid_fp(%arg0: !spirv.arm.tensor<28x43x45xf32>) -> !spirv.arm.tensor<28x43x45xf32> {
      %0 = spirv.Tosa.Sigmoid %arg0 : !spirv.arm.tensor<28x43x45xf32> -> !spirv.arm.tensor<28x43x45xf32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<28x43x45xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "sigmoid_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<28x43x45xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "sigmoid_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<28x43x45xf32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @sigmoid_fp, interface = [@sigmoid_fp_arg_0, @sigmoid_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<28x43x45xf32>) -> !spirv.arm.tensor<28x43x45xf32>, sym_name = "sigmoid_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<28x43x45xf32>):
      %0 = "spirv.Tosa.Sigmoid"(%arg0) : (!spirv.arm.tensor<28x43x45xf32>) -> !spirv.arm.tensor<28x43x45xf32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<28x43x45xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_69 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Reverse - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @reverse_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<21x34x47xf32>, UniformConstant>
  spirv.GlobalVariable @reverse_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<21x34x47xf32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @reverse_fp, @reverse_fp_arg_0, @reverse_fp_res_0
  spirv.ARM.Graph @reverse_fp(%arg0: !spirv.arm.tensor<21x34x47xf32>) -> (!spirv.arm.tensor<21x34x47xf32>) {
    %1 = spirv.Tosa.Reverse axis = 1, %arg0 : !spirv.arm.tensor<21x34x47xf32> -> !spirv.arm.tensor<21x34x47xf32>
    spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<21x34x47xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @reverse_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<21x34x47xf32>, UniformConstant>
    spirv.GlobalVariable @reverse_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<21x34x47xf32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @reverse_fp, @reverse_fp_arg_0, @reverse_fp_res_0
    spirv.ARM.Graph @reverse_fp(%arg0: !spirv.arm.tensor<21x34x47xf32>) -> !spirv.arm.tensor<21x34x47xf32> {
      %0 = spirv.Tosa.Reverse axis = 1, %arg0 : !spirv.arm.tensor<21x34x47xf32> -> !spirv.arm.tensor<21x34x47xf32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<21x34x47xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "reverse_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<21x34x47xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "reverse_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<21x34x47xf32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @reverse_fp, interface = [@reverse_fp_arg_0, @reverse_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<21x34x47xf32>) -> !spirv.arm.tensor<21x34x47xf32>, sym_name = "reverse_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<21x34x47xf32>):
      %0 = "spirv.Tosa.Reverse"(%arg0) <{axis = 1 : i32}> : (!spirv.arm.tensor<21x34x47xf32>) -> !spirv.arm.tensor<21x34x47xf32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<21x34x47xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_70 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.ArgMax - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @argmax_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<2x2x7x14xf32>, UniformConstant>
  spirv.GlobalVariable @argmax_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<2x2x14xi32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @argmax_fp, @argmax_fp_arg_0, @argmax_fp_res_0
  spirv.ARM.Graph @argmax_fp(%arg0: !spirv.arm.tensor<2x2x7x14xf32>) -> (!spirv.arm.tensor<2x2x14xi32>) {
    %2 = spirv.Tosa.ArgMax axis = 2, nan_mode = <Propagate>, %arg0 : !spirv.arm.tensor<2x2x7x14xf32> -> !spirv.arm.tensor<2x2x14xi32>
    spirv.ARM.GraphOutputs %2 : !spirv.arm.tensor<2x2x14xi32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @argmax_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<2x2x7x14xf32>, UniformConstant>
    spirv.GlobalVariable @argmax_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<2x2x14xi32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @argmax_fp, @argmax_fp_arg_0, @argmax_fp_res_0
    spirv.ARM.Graph @argmax_fp(%arg0: !spirv.arm.tensor<2x2x7x14xf32>) -> !spirv.arm.tensor<2x2x14xi32> {
      %0 = spirv.Tosa.ArgMax axis = 2, nan_mode = <Propagate>, %arg0 : !spirv.arm.tensor<2x2x7x14xf32> -> !spirv.arm.tensor<2x2x14xi32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<2x2x14xi32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "argmax_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<2x2x7x14xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "argmax_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<2x2x14xi32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @argmax_fp, interface = [@argmax_fp_arg_0, @argmax_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<2x2x7x14xf32>) -> !spirv.arm.tensor<2x2x14xi32>, sym_name = "argmax_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<2x2x7x14xf32>):
      %0 = "spirv.Tosa.ArgMax"(%arg0) <{axis = 2 : i32, nan_mode = #spirv.tosa_ext_nan_propagation_mode_type<Propagate>}> : (!spirv.arm.tensor<2x2x7x14xf32>) -> !spirv.arm.tensor<2x2x14xi32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<2x2x14xi32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_71 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.ReduceSum - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @reducesum_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<32x32x33xf32>, UniformConstant>
  spirv.GlobalVariable @reducesum_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<32x1x33xf32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @reducesum_fp, @reducesum_fp_arg_0, @reducesum_fp_res_0
  spirv.ARM.Graph @reducesum_fp(%arg0: !spirv.arm.tensor<32x32x33xf32>) -> (!spirv.arm.tensor<32x1x33xf32>) {
    %1 = spirv.Tosa.ReduceSum axis = 1, %arg0 : !spirv.arm.tensor<32x32x33xf32> -> !spirv.arm.tensor<32x1x33xf32>
    spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<32x1x33xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @reducesum_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<32x32x33xf32>, UniformConstant>
    spirv.GlobalVariable @reducesum_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<32x1x33xf32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @reducesum_fp, @reducesum_fp_arg_0, @reducesum_fp_res_0
    spirv.ARM.Graph @reducesum_fp(%arg0: !spirv.arm.tensor<32x32x33xf32>) -> !spirv.arm.tensor<32x1x33xf32> {
      %0 = spirv.Tosa.ReduceSum axis = 1, %arg0 : !spirv.arm.tensor<32x32x33xf32> -> !spirv.arm.tensor<32x1x33xf32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<32x1x33xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "reducesum_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<32x32x33xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "reducesum_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<32x1x33xf32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @reducesum_fp, interface = [@reducesum_fp_arg_0, @reducesum_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<32x32x33xf32>) -> !spirv.arm.tensor<32x1x33xf32>, sym_name = "reducesum_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<32x32x33xf32>):
      %0 = "spirv.Tosa.ReduceSum"(%arg0) <{axis = 1 : i32}> : (!spirv.arm.tensor<32x32x33xf32>) -> !spirv.arm.tensor<32x1x33xf32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<32x1x33xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_72 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Reciprocal - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @reciprocal_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<38x47x44xf32>, UniformConstant>
  spirv.GlobalVariable @reciprocal_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<38x47x44xf32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @reciprocal_fp, @reciprocal_fp_arg_0, @reciprocal_fp_res_0
  spirv.ARM.Graph @reciprocal_fp(%arg0: !spirv.arm.tensor<38x47x44xf32>) -> (!spirv.arm.tensor<38x47x44xf32>) {
    %0 = spirv.Tosa.Reciprocal %arg0 : !spirv.arm.tensor<38x47x44xf32> -> !spirv.arm.tensor<38x47x44xf32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<38x47x44xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @reciprocal_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<38x47x44xf32>, UniformConstant>
    spirv.GlobalVariable @reciprocal_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<38x47x44xf32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @reciprocal_fp, @reciprocal_fp_arg_0, @reciprocal_fp_res_0
    spirv.ARM.Graph @reciprocal_fp(%arg0: !spirv.arm.tensor<38x47x44xf32>) -> !spirv.arm.tensor<38x47x44xf32> {
      %0 = spirv.Tosa.Reciprocal %arg0 : !spirv.arm.tensor<38x47x44xf32> -> !spirv.arm.tensor<38x47x44xf32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<38x47x44xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "reciprocal_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<38x47x44xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "reciprocal_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<38x47x44xf32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @reciprocal_fp, interface = [@reciprocal_fp_arg_0, @reciprocal_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<38x47x44xf32>) -> !spirv.arm.tensor<38x47x44xf32>, sym_name = "reciprocal_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<38x47x44xf32>):
      %0 = "spirv.Tosa.Reciprocal"(%arg0) : (!spirv.arm.tensor<38x47x44xf32>) -> !spirv.arm.tensor<38x47x44xf32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<38x47x44xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_73 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Transpose - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @transpose_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<42x22x49xi1>, UniformConstant>
  spirv.GlobalVariable @transpose_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<49x42x22xi1>, UniformConstant>
  spirv.ARM.GraphEntryPoint @transpose_fp, @transpose_fp_arg_0, @transpose_fp_res_0
  spirv.ARM.Graph @transpose_fp(%arg0: !spirv.arm.tensor<42x22x49xi1>) -> (!spirv.arm.tensor<49x42x22xi1>) {
    %1 = spirv.Tosa.Transpose perms = [2, 0, 1], %arg0 : !spirv.arm.tensor<42x22x49xi1> -> !spirv.arm.tensor<49x42x22xi1>
    spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<49x42x22xi1>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @transpose_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<42x22x49xi1>, UniformConstant>
    spirv.GlobalVariable @transpose_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<49x42x22xi1>, UniformConstant>
    spirv.ARM.GraphEntryPoint @transpose_fp, @transpose_fp_arg_0, @transpose_fp_res_0
    spirv.ARM.Graph @transpose_fp(%arg0: !spirv.arm.tensor<42x22x49xi1>) -> !spirv.arm.tensor<49x42x22xi1> {
      %0 = spirv.Tosa.Transpose perms = [2, 0, 1], %arg0 : !spirv.arm.tensor<42x22x49xi1> -> !spirv.arm.tensor<49x42x22xi1>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<49x42x22xi1>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "transpose_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<42x22x49xi1>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "transpose_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<49x42x22xi1>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @transpose_fp, interface = [@transpose_fp_arg_0, @transpose_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<42x22x49xi1>) -> !spirv.arm.tensor<49x42x22xi1>, sym_name = "transpose_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<42x22x49xi1>):
      %0 = "spirv.Tosa.Transpose"(%arg0) <{perms = dense<[2, 0, 1]> : !spirv.arm.tensor<3xi32>}> : (!spirv.arm.tensor<42x22x49xi1>) -> !spirv.arm.tensor<49x42x22xi1>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<49x42x22xi1>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_74 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.BitwiseNot - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @bitwisenot_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<12x56x50xi32>, UniformConstant>
  spirv.GlobalVariable @bitwisenot_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<12x56x50xi32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @bitwisenot_int, @bitwisenot_int_arg_0, @bitwisenot_int_res_0
  spirv.ARM.Graph @bitwisenot_int(%arg0: !spirv.arm.tensor<12x56x50xi32>) -> (!spirv.arm.tensor<12x56x50xi32>) {
    %0 = spirv.Tosa.BitwiseNot %arg0 : !spirv.arm.tensor<12x56x50xi32> -> !spirv.arm.tensor<12x56x50xi32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<12x56x50xi32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @bitwisenot_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<12x56x50xi32>, UniformConstant>
    spirv.GlobalVariable @bitwisenot_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<12x56x50xi32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @bitwisenot_int, @bitwisenot_int_arg_0, @bitwisenot_int_res_0
    spirv.ARM.Graph @bitwisenot_int(%arg0: !spirv.arm.tensor<12x56x50xi32>) -> !spirv.arm.tensor<12x56x50xi32> {
      %0 = spirv.Tosa.BitwiseNot %arg0 : !spirv.arm.tensor<12x56x50xi32> -> !spirv.arm.tensor<12x56x50xi32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<12x56x50xi32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "bitwisenot_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<12x56x50xi32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "bitwisenot_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<12x56x50xi32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @bitwisenot_int, interface = [@bitwisenot_int_arg_0, @bitwisenot_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<12x56x50xi32>) -> !spirv.arm.tensor<12x56x50xi32>, sym_name = "bitwisenot_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<12x56x50xi32>):
      %0 = "spirv.Tosa.BitwiseNot"(%arg0) : (!spirv.arm.tensor<12x56x50xi32>) -> !spirv.arm.tensor<12x56x50xi32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<12x56x50xi32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_75 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.ReduceMin - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @reducemin_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<2x5x5x1xi8>, UniformConstant>
  spirv.GlobalVariable @reducemin_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<2x5x1x1xi8>, UniformConstant>
  spirv.ARM.GraphEntryPoint @reducemin_int, @reducemin_int_arg_0, @reducemin_int_res_0
  spirv.ARM.Graph @reducemin_int(%arg0: !spirv.arm.tensor<2x5x5x1xi8>) -> (!spirv.arm.tensor<2x5x1x1xi8>) {
    %2 = spirv.Tosa.ReduceMin axis = 2, nan_mode = <Propagate>, %arg0 : !spirv.arm.tensor<2x5x5x1xi8> -> !spirv.arm.tensor<2x5x1x1xi8>
    spirv.ARM.GraphOutputs %2 : !spirv.arm.tensor<2x5x1x1xi8>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @reducemin_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<2x5x5x1xi8>, UniformConstant>
    spirv.GlobalVariable @reducemin_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<2x5x1x1xi8>, UniformConstant>
    spirv.ARM.GraphEntryPoint @reducemin_int, @reducemin_int_arg_0, @reducemin_int_res_0
    spirv.ARM.Graph @reducemin_int(%arg0: !spirv.arm.tensor<2x5x5x1xi8>) -> !spirv.arm.tensor<2x5x1x1xi8> {
      %0 = spirv.Tosa.ReduceMin axis = 2, nan_mode = <Propagate>, %arg0 : !spirv.arm.tensor<2x5x5x1xi8> -> !spirv.arm.tensor<2x5x1x1xi8>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<2x5x1x1xi8>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "reducemin_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<2x5x5x1xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "reducemin_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<2x5x1x1xi8>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @reducemin_int, interface = [@reducemin_int_arg_0, @reducemin_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<2x5x5x1xi8>) -> !spirv.arm.tensor<2x5x1x1xi8>, sym_name = "reducemin_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<2x5x5x1xi8>):
      %0 = "spirv.Tosa.ReduceMin"(%arg0) <{axis = 2 : i32, nan_mode = #spirv.tosa_ext_nan_propagation_mode_type<Propagate>}> : (!spirv.arm.tensor<2x5x5x1xi8>) -> !spirv.arm.tensor<2x5x1x1xi8>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<2x5x1x1xi8>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_76 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.ReduceAny - PRO-INT or PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @reduceany_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<25x13x30x8xi1>, UniformConstant>
  spirv.GlobalVariable @reduceany_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<25x13x1x8xi1>, UniformConstant>
  spirv.ARM.GraphEntryPoint @reduceany_any, @reduceany_any_arg_0, @reduceany_any_res_0
  spirv.ARM.Graph @reduceany_any(%arg0: !spirv.arm.tensor<25x13x30x8xi1>) -> (!spirv.arm.tensor<25x13x1x8xi1>) {
    %1 = spirv.Tosa.ReduceAny axis = 2, %arg0 : !spirv.arm.tensor<25x13x30x8xi1> -> !spirv.arm.tensor<25x13x1x8xi1>
    spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<25x13x1x8xi1>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @reduceany_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<25x13x30x8xi1>, UniformConstant>
    spirv.GlobalVariable @reduceany_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<25x13x1x8xi1>, UniformConstant>
    spirv.ARM.GraphEntryPoint @reduceany_any, @reduceany_any_arg_0, @reduceany_any_res_0
    spirv.ARM.Graph @reduceany_any(%arg0: !spirv.arm.tensor<25x13x30x8xi1>) -> !spirv.arm.tensor<25x13x1x8xi1> {
      %0 = spirv.Tosa.ReduceAny axis = 2, %arg0 : !spirv.arm.tensor<25x13x30x8xi1> -> !spirv.arm.tensor<25x13x1x8xi1>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<25x13x1x8xi1>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "reduceany_any_arg_0", type = !spirv.ptr<!spirv.arm.tensor<25x13x30x8xi1>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "reduceany_any_res_0", type = !spirv.ptr<!spirv.arm.tensor<25x13x1x8xi1>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @reduceany_any, interface = [@reduceany_any_arg_0, @reduceany_any_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<25x13x30x8xi1>) -> !spirv.arm.tensor<25x13x1x8xi1>, sym_name = "reduceany_any"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<25x13x30x8xi1>):
      %0 = "spirv.Tosa.ReduceAny"(%arg0) <{axis = 2 : i32}> : (!spirv.arm.tensor<25x13x30x8xi1>) -> !spirv.arm.tensor<25x13x1x8xi1>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<25x13x1x8xi1>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_77 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.ReduceMax - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @reducemax_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<16x20x10xf16>, UniformConstant>
  spirv.GlobalVariable @reducemax_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<16x20x1xf16>, UniformConstant>
  spirv.ARM.GraphEntryPoint @reducemax_fp, @reducemax_fp_arg_0, @reducemax_fp_res_0
  spirv.ARM.Graph @reducemax_fp(%arg0: !spirv.arm.tensor<16x20x10xf16>) -> (!spirv.arm.tensor<16x20x1xf16>) {
    %2 = spirv.Tosa.ReduceMax axis = 2, nan_mode = <Propagate>, %arg0 : !spirv.arm.tensor<16x20x10xf16> -> !spirv.arm.tensor<16x20x1xf16>
    spirv.ARM.GraphOutputs %2 : !spirv.arm.tensor<16x20x1xf16>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @reducemax_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<16x20x10xf16>, UniformConstant>
    spirv.GlobalVariable @reducemax_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<16x20x1xf16>, UniformConstant>
    spirv.ARM.GraphEntryPoint @reducemax_fp, @reducemax_fp_arg_0, @reducemax_fp_res_0
    spirv.ARM.Graph @reducemax_fp(%arg0: !spirv.arm.tensor<16x20x10xf16>) -> !spirv.arm.tensor<16x20x1xf16> {
      %0 = spirv.Tosa.ReduceMax axis = 2, nan_mode = <Propagate>, %arg0 : !spirv.arm.tensor<16x20x10xf16> -> !spirv.arm.tensor<16x20x1xf16>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<16x20x1xf16>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "reducemax_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<16x20x10xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "reducemax_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<16x20x1xf16>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @reducemax_fp, interface = [@reducemax_fp_arg_0, @reducemax_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<16x20x10xf16>) -> !spirv.arm.tensor<16x20x1xf16>, sym_name = "reducemax_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<16x20x10xf16>):
      %0 = "spirv.Tosa.ReduceMax"(%arg0) <{axis = 2 : i32, nan_mode = #spirv.tosa_ext_nan_propagation_mode_type<Propagate>}> : (!spirv.arm.tensor<16x20x10xf16>) -> !spirv.arm.tensor<16x20x1xf16>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<16x20x1xf16>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_78 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.ReduceProduct - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @reduceproduct_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<2x16x25xf16>, UniformConstant>
  spirv.GlobalVariable @reduceproduct_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<2x16x1xf16>, UniformConstant>
  spirv.ARM.GraphEntryPoint @reduceproduct_fp, @reduceproduct_fp_arg_0, @reduceproduct_fp_res_0
  spirv.ARM.Graph @reduceproduct_fp(%arg0: !spirv.arm.tensor<2x16x25xf16>) -> (!spirv.arm.tensor<2x16x1xf16>) {
    %1 = spirv.Tosa.ReduceProduct axis = 2, %arg0 : !spirv.arm.tensor<2x16x25xf16> -> !spirv.arm.tensor<2x16x1xf16>
    spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<2x16x1xf16>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @reduceproduct_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<2x16x25xf16>, UniformConstant>
    spirv.GlobalVariable @reduceproduct_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<2x16x1xf16>, UniformConstant>
    spirv.ARM.GraphEntryPoint @reduceproduct_fp, @reduceproduct_fp_arg_0, @reduceproduct_fp_res_0
    spirv.ARM.Graph @reduceproduct_fp(%arg0: !spirv.arm.tensor<2x16x25xf16>) -> !spirv.arm.tensor<2x16x1xf16> {
      %0 = spirv.Tosa.ReduceProduct axis = 2, %arg0 : !spirv.arm.tensor<2x16x25xf16> -> !spirv.arm.tensor<2x16x1xf16>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<2x16x1xf16>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "reduceproduct_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<2x16x25xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "reduceproduct_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<2x16x1xf16>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @reduceproduct_fp, interface = [@reduceproduct_fp_arg_0, @reduceproduct_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<2x16x25xf16>) -> !spirv.arm.tensor<2x16x1xf16>, sym_name = "reduceproduct_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<2x16x25xf16>):
      %0 = "spirv.Tosa.ReduceProduct"(%arg0) <{axis = 2 : i32}> : (!spirv.arm.tensor<2x16x25xf16>) -> !spirv.arm.tensor<2x16x1xf16>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<2x16x1xf16>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_79 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Clamp - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @clamp_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<27x44x55xi8>, UniformConstant>
  spirv.GlobalVariable @clamp_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<27x44x55xi8>, UniformConstant>
  spirv.ARM.GraphEntryPoint @clamp_int, @clamp_int_arg_0, @clamp_int_res_0
  spirv.ARM.Graph @clamp_int(%arg0: !spirv.arm.tensor<27x44x55xi8>) -> (!spirv.arm.tensor<27x44x55xi8>) {
    %3 = spirv.Tosa.Clamp min_val = -102 : i8, max_val = -100 : i8, nan_mode = <Propagate>, %arg0 : !spirv.arm.tensor<27x44x55xi8> -> !spirv.arm.tensor<27x44x55xi8>
    spirv.ARM.GraphOutputs %3 : !spirv.arm.tensor<27x44x55xi8>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @clamp_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<27x44x55xi8>, UniformConstant>
    spirv.GlobalVariable @clamp_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<27x44x55xi8>, UniformConstant>
    spirv.ARM.GraphEntryPoint @clamp_int, @clamp_int_arg_0, @clamp_int_res_0
    spirv.ARM.Graph @clamp_int(%arg0: !spirv.arm.tensor<27x44x55xi8>) -> !spirv.arm.tensor<27x44x55xi8> {
      %0 = spirv.Tosa.Clamp min_val = -102 : i8, max_val = -100 : i8, nan_mode = <Propagate>, %arg0 : !spirv.arm.tensor<27x44x55xi8> -> !spirv.arm.tensor<27x44x55xi8>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<27x44x55xi8>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "clamp_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<27x44x55xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "clamp_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<27x44x55xi8>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @clamp_int, interface = [@clamp_int_arg_0, @clamp_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<27x44x55xi8>) -> !spirv.arm.tensor<27x44x55xi8>, sym_name = "clamp_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<27x44x55xi8>):
      %0 = "spirv.Tosa.Clamp"(%arg0) <{max_val = -100 : i8, min_val = -102 : i8, nan_mode = #spirv.tosa_ext_nan_propagation_mode_type<Propagate>}> : (!spirv.arm.tensor<27x44x55xi8>) -> !spirv.arm.tensor<27x44x55xi8>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<27x44x55xi8>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_80 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.ReduceAll - PRO-INT or PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @reduceall_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<18x22x23x12xi1>, UniformConstant>
  spirv.GlobalVariable @reduceall_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<18x22x1x12xi1>, UniformConstant>
  spirv.ARM.GraphEntryPoint @reduceall_any, @reduceall_any_arg_0, @reduceall_any_res_0
  spirv.ARM.Graph @reduceall_any(%arg0: !spirv.arm.tensor<18x22x23x12xi1>) -> (!spirv.arm.tensor<18x22x1x12xi1>) {
    %1 = spirv.Tosa.ReduceAll axis = 2, %arg0 : !spirv.arm.tensor<18x22x23x12xi1> -> !spirv.arm.tensor<18x22x1x12xi1>
    spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<18x22x1x12xi1>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @reduceall_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<18x22x23x12xi1>, UniformConstant>
    spirv.GlobalVariable @reduceall_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<18x22x1x12xi1>, UniformConstant>
    spirv.ARM.GraphEntryPoint @reduceall_any, @reduceall_any_arg_0, @reduceall_any_res_0
    spirv.ARM.Graph @reduceall_any(%arg0: !spirv.arm.tensor<18x22x23x12xi1>) -> !spirv.arm.tensor<18x22x1x12xi1> {
      %0 = spirv.Tosa.ReduceAll axis = 2, %arg0 : !spirv.arm.tensor<18x22x23x12xi1> -> !spirv.arm.tensor<18x22x1x12xi1>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<18x22x1x12xi1>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "reduceall_any_arg_0", type = !spirv.ptr<!spirv.arm.tensor<18x22x23x12xi1>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "reduceall_any_res_0", type = !spirv.ptr<!spirv.arm.tensor<18x22x1x12xi1>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @reduceall_any, interface = [@reduceall_any_arg_0, @reduceall_any_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<18x22x23x12xi1>) -> !spirv.arm.tensor<18x22x1x12xi1>, sym_name = "reduceall_any"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<18x22x23x12xi1>):
      %0 = "spirv.Tosa.ReduceAll"(%arg0) <{axis = 2 : i32}> : (!spirv.arm.tensor<18x22x23x12xi1>) -> !spirv.arm.tensor<18x22x1x12xi1>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<18x22x1x12xi1>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_81 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.MaxPool2D - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @maxpool2d_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x3x65537x1xi8>, UniformConstant>
  spirv.GlobalVariable @maxpool2d_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<1x2x32769x1xi8>, UniformConstant>
  spirv.ARM.GraphEntryPoint @maxpool2d_int, @maxpool2d_int_arg_0, @maxpool2d_int_res_0
  spirv.ARM.Graph @maxpool2d_int(%arg0: !spirv.arm.tensor<1x3x65537x1xi8>) -> (!spirv.arm.tensor<1x2x32769x1xi8>) {
    %4 = spirv.Tosa.MaxPool2D kernel = [3, 2], stride = [1, 2], pad = [1, 0, 0, 1], nan_mode = <Propagate>, %arg0 : !spirv.arm.tensor<1x3x65537x1xi8> -> !spirv.arm.tensor<1x2x32769x1xi8>
    spirv.ARM.GraphOutputs %4 : !spirv.arm.tensor<1x2x32769x1xi8>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @maxpool2d_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x3x65537x1xi8>, UniformConstant>
    spirv.GlobalVariable @maxpool2d_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<1x2x32769x1xi8>, UniformConstant>
    spirv.ARM.GraphEntryPoint @maxpool2d_int, @maxpool2d_int_arg_0, @maxpool2d_int_res_0
    spirv.ARM.Graph @maxpool2d_int(%arg0: !spirv.arm.tensor<1x3x65537x1xi8>) -> !spirv.arm.tensor<1x2x32769x1xi8> {
      %0 = spirv.Tosa.MaxPool2D kernel = [3, 2], stride = [1, 2], pad = [1, 0, 0, 1], nan_mode = <Propagate>, %arg0 : !spirv.arm.tensor<1x3x65537x1xi8> -> !spirv.arm.tensor<1x2x32769x1xi8>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<1x2x32769x1xi8>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "maxpool2d_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<1x3x65537x1xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "maxpool2d_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<1x2x32769x1xi8>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @maxpool2d_int, interface = [@maxpool2d_int_arg_0, @maxpool2d_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x3x65537x1xi8>) -> !spirv.arm.tensor<1x2x32769x1xi8>, sym_name = "maxpool2d_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<1x3x65537x1xi8>):
      %0 = "spirv.Tosa.MaxPool2D"(%arg0) <{kernel = dense<[3, 2]> : !spirv.arm.tensor<2xi32>, nan_mode = #spirv.tosa_ext_nan_propagation_mode_type<Propagate>, pad = dense<[1, 0, 0, 1]> : !spirv.arm.tensor<4xi32>, stride = dense<[1, 2]> : !spirv.arm.tensor<2xi32>}> : (!spirv.arm.tensor<1x3x65537x1xi8>) -> !spirv.arm.tensor<1x2x32769x1xi8>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<1x2x32769x1xi8>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_83 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Add - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @add_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<26x37x18xf16>, UniformConstant>
  spirv.GlobalVariable @add_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x37x18xf16>, UniformConstant>
  spirv.GlobalVariable @add_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<26x37x18xf16>, UniformConstant>
  spirv.ARM.GraphEntryPoint @add_fp, @add_fp_arg_0, @add_fp_arg_1, @add_fp_res_0
  spirv.ARM.Graph @add_fp(%arg0: !spirv.arm.tensor<26x37x18xf16>, %arg1: !spirv.arm.tensor<1x37x18xf16>) -> (!spirv.arm.tensor<26x37x18xf16>) {
    %0 = spirv.Tosa.Add %arg0, %arg1 : !spirv.arm.tensor<26x37x18xf16>, !spirv.arm.tensor<1x37x18xf16> -> !spirv.arm.tensor<26x37x18xf16>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<26x37x18xf16>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @add_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<26x37x18xf16>, UniformConstant>
    spirv.GlobalVariable @add_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x37x18xf16>, UniformConstant>
    spirv.GlobalVariable @add_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<26x37x18xf16>, UniformConstant>
    spirv.ARM.GraphEntryPoint @add_fp, @add_fp_arg_0, @add_fp_arg_1, @add_fp_res_0
    spirv.ARM.Graph @add_fp(%arg0: !spirv.arm.tensor<26x37x18xf16>, %arg1: !spirv.arm.tensor<1x37x18xf16>) -> !spirv.arm.tensor<26x37x18xf16> {
      %0 = spirv.Tosa.Add %arg0, %arg1 : !spirv.arm.tensor<26x37x18xf16>, !spirv.arm.tensor<1x37x18xf16> -> !spirv.arm.tensor<26x37x18xf16>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<26x37x18xf16>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "add_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<26x37x18xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "add_fp_arg_1", type = !spirv.ptr<!spirv.arm.tensor<1x37x18xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "add_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<26x37x18xf16>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @add_fp, interface = [@add_fp_arg_0, @add_fp_arg_1, @add_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<26x37x18xf16>, !spirv.arm.tensor<1x37x18xf16>) -> !spirv.arm.tensor<26x37x18xf16>, sym_name = "add_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<26x37x18xf16>, %arg1: !spirv.arm.tensor<1x37x18xf16>):
      %0 = "spirv.Tosa.Add"(%arg0, %arg1) : (!spirv.arm.tensor<26x37x18xf16>, !spirv.arm.tensor<1x37x18xf16>) -> !spirv.arm.tensor<26x37x18xf16>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<26x37x18xf16>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_84 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Pow - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @pow_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x52x53xf16>, UniformConstant>
  spirv.GlobalVariable @pow_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<44x52x53xf16>, UniformConstant>
  spirv.GlobalVariable @pow_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<44x52x53xf16>, UniformConstant>
  spirv.ARM.GraphEntryPoint @pow_fp, @pow_fp_arg_0, @pow_fp_arg_1, @pow_fp_res_0
  spirv.ARM.Graph @pow_fp(%arg0: !spirv.arm.tensor<1x52x53xf16>, %arg1: !spirv.arm.tensor<44x52x53xf16>) -> (!spirv.arm.tensor<44x52x53xf16>) {
    %0 = spirv.Tosa.Pow %arg0, %arg1 : !spirv.arm.tensor<1x52x53xf16>, !spirv.arm.tensor<44x52x53xf16> -> !spirv.arm.tensor<44x52x53xf16>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<44x52x53xf16>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @pow_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x52x53xf16>, UniformConstant>
    spirv.GlobalVariable @pow_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<44x52x53xf16>, UniformConstant>
    spirv.GlobalVariable @pow_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<44x52x53xf16>, UniformConstant>
    spirv.ARM.GraphEntryPoint @pow_fp, @pow_fp_arg_0, @pow_fp_arg_1, @pow_fp_res_0
    spirv.ARM.Graph @pow_fp(%arg0: !spirv.arm.tensor<1x52x53xf16>, %arg1: !spirv.arm.tensor<44x52x53xf16>) -> !spirv.arm.tensor<44x52x53xf16> {
      %0 = spirv.Tosa.Pow %arg0, %arg1 : !spirv.arm.tensor<1x52x53xf16>, !spirv.arm.tensor<44x52x53xf16> -> !spirv.arm.tensor<44x52x53xf16>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<44x52x53xf16>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "pow_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<1x52x53xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "pow_fp_arg_1", type = !spirv.ptr<!spirv.arm.tensor<44x52x53xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "pow_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<44x52x53xf16>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @pow_fp, interface = [@pow_fp_arg_0, @pow_fp_arg_1, @pow_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x52x53xf16>, !spirv.arm.tensor<44x52x53xf16>) -> !spirv.arm.tensor<44x52x53xf16>, sym_name = "pow_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<1x52x53xf16>, %arg1: !spirv.arm.tensor<44x52x53xf16>):
      %0 = "spirv.Tosa.Pow"(%arg0, %arg1) : (!spirv.arm.tensor<1x52x53xf16>, !spirv.arm.tensor<44x52x53xf16>) -> !spirv.arm.tensor<44x52x53xf16>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<44x52x53xf16>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_85 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Sub - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @sub_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<6x10x6x6xi32>, UniformConstant>
  spirv.GlobalVariable @sub_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x10x6x6xi32>, UniformConstant>
  spirv.GlobalVariable @sub_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<6x10x6x6xi32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @sub_int, @sub_int_arg_0, @sub_int_arg_1, @sub_int_res_0
  spirv.ARM.Graph @sub_int(%arg0: !spirv.arm.tensor<6x10x6x6xi32>, %arg1: !spirv.arm.tensor<1x10x6x6xi32>) -> (!spirv.arm.tensor<6x10x6x6xi32>) {
    %0 = spirv.Tosa.Sub %arg0, %arg1 : !spirv.arm.tensor<6x10x6x6xi32>, !spirv.arm.tensor<1x10x6x6xi32> -> !spirv.arm.tensor<6x10x6x6xi32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<6x10x6x6xi32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @sub_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<6x10x6x6xi32>, UniformConstant>
    spirv.GlobalVariable @sub_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x10x6x6xi32>, UniformConstant>
    spirv.GlobalVariable @sub_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<6x10x6x6xi32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @sub_int, @sub_int_arg_0, @sub_int_arg_1, @sub_int_res_0
    spirv.ARM.Graph @sub_int(%arg0: !spirv.arm.tensor<6x10x6x6xi32>, %arg1: !spirv.arm.tensor<1x10x6x6xi32>) -> !spirv.arm.tensor<6x10x6x6xi32> {
      %0 = spirv.Tosa.Sub %arg0, %arg1 : !spirv.arm.tensor<6x10x6x6xi32>, !spirv.arm.tensor<1x10x6x6xi32> -> !spirv.arm.tensor<6x10x6x6xi32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<6x10x6x6xi32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "sub_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<6x10x6x6xi32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "sub_int_arg_1", type = !spirv.ptr<!spirv.arm.tensor<1x10x6x6xi32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "sub_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<6x10x6x6xi32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @sub_int, interface = [@sub_int_arg_0, @sub_int_arg_1, @sub_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<6x10x6x6xi32>, !spirv.arm.tensor<1x10x6x6xi32>) -> !spirv.arm.tensor<6x10x6x6xi32>, sym_name = "sub_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<6x10x6x6xi32>, %arg1: !spirv.arm.tensor<1x10x6x6xi32>):
      %0 = "spirv.Tosa.Sub"(%arg0, %arg1) : (!spirv.arm.tensor<6x10x6x6xi32>, !spirv.arm.tensor<1x10x6x6xi32>) -> !spirv.arm.tensor<6x10x6x6xi32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<6x10x6x6xi32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_86 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Gather - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @gather_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<59x61x19xf32>, UniformConstant>
  spirv.GlobalVariable @gather_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<59x65xi32>, UniformConstant>
  spirv.GlobalVariable @gather_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<59x65x19xf32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @gather_fp, @gather_fp_arg_0, @gather_fp_arg_1, @gather_fp_res_0
  spirv.ARM.Graph @gather_fp(%arg0: !spirv.arm.tensor<59x61x19xf32>, %arg1: !spirv.arm.tensor<59x65xi32>) -> (!spirv.arm.tensor<59x65x19xf32>) {
    %0 = spirv.Tosa.Gather %arg0, %arg1 : !spirv.arm.tensor<59x61x19xf32>, !spirv.arm.tensor<59x65xi32> -> !spirv.arm.tensor<59x65x19xf32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<59x65x19xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @gather_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<59x61x19xf32>, UniformConstant>
    spirv.GlobalVariable @gather_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<59x65xi32>, UniformConstant>
    spirv.GlobalVariable @gather_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<59x65x19xf32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @gather_fp, @gather_fp_arg_0, @gather_fp_arg_1, @gather_fp_res_0
    spirv.ARM.Graph @gather_fp(%arg0: !spirv.arm.tensor<59x61x19xf32>, %arg1: !spirv.arm.tensor<59x65xi32>) -> !spirv.arm.tensor<59x65x19xf32> {
      %0 = spirv.Tosa.Gather %arg0, %arg1 : !spirv.arm.tensor<59x61x19xf32>, !spirv.arm.tensor<59x65xi32> -> !spirv.arm.tensor<59x65x19xf32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<59x65x19xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "gather_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<59x61x19xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "gather_fp_arg_1", type = !spirv.ptr<!spirv.arm.tensor<59x65xi32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "gather_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<59x65x19xf32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @gather_fp, interface = [@gather_fp_arg_0, @gather_fp_arg_1, @gather_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<59x61x19xf32>, !spirv.arm.tensor<59x65xi32>) -> !spirv.arm.tensor<59x65x19xf32>, sym_name = "gather_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<59x61x19xf32>, %arg1: !spirv.arm.tensor<59x65xi32>):
      %0 = "spirv.Tosa.Gather"(%arg0, %arg1) : (!spirv.arm.tensor<59x61x19xf32>, !spirv.arm.tensor<59x65xi32>) -> !spirv.arm.tensor<59x65x19xf32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<59x65x19xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_87 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Equal - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @equal_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<51x28x59xi32>, UniformConstant>
  spirv.GlobalVariable @equal_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<51x1x59xi32>, UniformConstant>
  spirv.GlobalVariable @equal_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<51x28x59xi1>, UniformConstant>
  spirv.ARM.GraphEntryPoint @equal_int, @equal_int_arg_0, @equal_int_arg_1, @equal_int_res_0
  spirv.ARM.Graph @equal_int(%arg0: !spirv.arm.tensor<51x28x59xi32>, %arg1: !spirv.arm.tensor<51x1x59xi32>) -> (!spirv.arm.tensor<51x28x59xi1>) {
    %0 = spirv.Tosa.Equal %arg0, %arg1 : !spirv.arm.tensor<51x28x59xi32>, !spirv.arm.tensor<51x1x59xi32> -> !spirv.arm.tensor<51x28x59xi1>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<51x28x59xi1>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @equal_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<51x28x59xi32>, UniformConstant>
    spirv.GlobalVariable @equal_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<51x1x59xi32>, UniformConstant>
    spirv.GlobalVariable @equal_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<51x28x59xi1>, UniformConstant>
    spirv.ARM.GraphEntryPoint @equal_int, @equal_int_arg_0, @equal_int_arg_1, @equal_int_res_0
    spirv.ARM.Graph @equal_int(%arg0: !spirv.arm.tensor<51x28x59xi32>, %arg1: !spirv.arm.tensor<51x1x59xi32>) -> !spirv.arm.tensor<51x28x59xi1> {
      %0 = spirv.Tosa.Equal %arg0, %arg1 : !spirv.arm.tensor<51x28x59xi32>, !spirv.arm.tensor<51x1x59xi32> -> !spirv.arm.tensor<51x28x59xi1>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<51x28x59xi1>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "equal_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<51x28x59xi32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "equal_int_arg_1", type = !spirv.ptr<!spirv.arm.tensor<51x1x59xi32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "equal_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<51x28x59xi1>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @equal_int, interface = [@equal_int_arg_0, @equal_int_arg_1, @equal_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<51x28x59xi32>, !spirv.arm.tensor<51x1x59xi32>) -> !spirv.arm.tensor<51x28x59xi1>, sym_name = "equal_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<51x28x59xi32>, %arg1: !spirv.arm.tensor<51x1x59xi32>):
      %0 = "spirv.Tosa.Equal"(%arg0, %arg1) : (!spirv.arm.tensor<51x28x59xi32>, !spirv.arm.tensor<51x1x59xi32>) -> !spirv.arm.tensor<51x28x59xi1>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<51x28x59xi1>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_88 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Greater - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @greater_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<6x3x12x4xf16>, UniformConstant>
  spirv.GlobalVariable @greater_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<6x3x1x4xf16>, UniformConstant>
  spirv.GlobalVariable @greater_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<6x3x12x4xi1>, UniformConstant>
  spirv.ARM.GraphEntryPoint @greater_fp, @greater_fp_arg_0, @greater_fp_arg_1, @greater_fp_res_0
  spirv.ARM.Graph @greater_fp(%arg0: !spirv.arm.tensor<6x3x12x4xf16>, %arg1: !spirv.arm.tensor<6x3x1x4xf16>) -> (!spirv.arm.tensor<6x3x12x4xi1>) {
    %0 = spirv.Tosa.Greater %arg0, %arg1 : !spirv.arm.tensor<6x3x12x4xf16>, !spirv.arm.tensor<6x3x1x4xf16> -> !spirv.arm.tensor<6x3x12x4xi1>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<6x3x12x4xi1>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @greater_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<6x3x12x4xf16>, UniformConstant>
    spirv.GlobalVariable @greater_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<6x3x1x4xf16>, UniformConstant>
    spirv.GlobalVariable @greater_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<6x3x12x4xi1>, UniformConstant>
    spirv.ARM.GraphEntryPoint @greater_fp, @greater_fp_arg_0, @greater_fp_arg_1, @greater_fp_res_0
    spirv.ARM.Graph @greater_fp(%arg0: !spirv.arm.tensor<6x3x12x4xf16>, %arg1: !spirv.arm.tensor<6x3x1x4xf16>) -> !spirv.arm.tensor<6x3x12x4xi1> {
      %0 = spirv.Tosa.Greater %arg0, %arg1 : !spirv.arm.tensor<6x3x12x4xf16>, !spirv.arm.tensor<6x3x1x4xf16> -> !spirv.arm.tensor<6x3x12x4xi1>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<6x3x12x4xi1>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "greater_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<6x3x12x4xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "greater_fp_arg_1", type = !spirv.ptr<!spirv.arm.tensor<6x3x1x4xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "greater_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<6x3x12x4xi1>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @greater_fp, interface = [@greater_fp_arg_0, @greater_fp_arg_1, @greater_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<6x3x12x4xf16>, !spirv.arm.tensor<6x3x1x4xf16>) -> !spirv.arm.tensor<6x3x12x4xi1>, sym_name = "greater_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<6x3x12x4xf16>, %arg1: !spirv.arm.tensor<6x3x1x4xf16>):
      %0 = "spirv.Tosa.Greater"(%arg0, %arg1) : (!spirv.arm.tensor<6x3x12x4xf16>, !spirv.arm.tensor<6x3x1x4xf16>) -> !spirv.arm.tensor<6x3x12x4xi1>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<6x3x12x4xi1>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_89 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.IntDiv - PRO-INT or PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @intdiv_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x65533x1xi32>, UniformConstant>
  spirv.GlobalVariable @intdiv_any_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<2x65533x1xi32>, UniformConstant>
  spirv.GlobalVariable @intdiv_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<2x65533x1xi32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @intdiv_any, @intdiv_any_arg_0, @intdiv_any_arg_1, @intdiv_any_res_0
  spirv.ARM.Graph @intdiv_any(%arg0: !spirv.arm.tensor<1x65533x1xi32>, %arg1: !spirv.arm.tensor<2x65533x1xi32>) -> (!spirv.arm.tensor<2x65533x1xi32>) {
    %0 = spirv.Tosa.IntDiv %arg0, %arg1 : !spirv.arm.tensor<1x65533x1xi32>, !spirv.arm.tensor<2x65533x1xi32> -> !spirv.arm.tensor<2x65533x1xi32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<2x65533x1xi32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @intdiv_any_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x65533x1xi32>, UniformConstant>
    spirv.GlobalVariable @intdiv_any_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<2x65533x1xi32>, UniformConstant>
    spirv.GlobalVariable @intdiv_any_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<2x65533x1xi32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @intdiv_any, @intdiv_any_arg_0, @intdiv_any_arg_1, @intdiv_any_res_0
    spirv.ARM.Graph @intdiv_any(%arg0: !spirv.arm.tensor<1x65533x1xi32>, %arg1: !spirv.arm.tensor<2x65533x1xi32>) -> !spirv.arm.tensor<2x65533x1xi32> {
      %0 = spirv.Tosa.IntDiv %arg0, %arg1 : !spirv.arm.tensor<1x65533x1xi32>, !spirv.arm.tensor<2x65533x1xi32> -> !spirv.arm.tensor<2x65533x1xi32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<2x65533x1xi32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "intdiv_any_arg_0", type = !spirv.ptr<!spirv.arm.tensor<1x65533x1xi32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "intdiv_any_arg_1", type = !spirv.ptr<!spirv.arm.tensor<2x65533x1xi32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "intdiv_any_res_0", type = !spirv.ptr<!spirv.arm.tensor<2x65533x1xi32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @intdiv_any, interface = [@intdiv_any_arg_0, @intdiv_any_arg_1, @intdiv_any_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x65533x1xi32>, !spirv.arm.tensor<2x65533x1xi32>) -> !spirv.arm.tensor<2x65533x1xi32>, sym_name = "intdiv_any"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<1x65533x1xi32>, %arg1: !spirv.arm.tensor<2x65533x1xi32>):
      %0 = "spirv.Tosa.IntDiv"(%arg0, %arg1) : (!spirv.arm.tensor<1x65533x1xi32>, !spirv.arm.tensor<2x65533x1xi32>) -> !spirv.arm.tensor<2x65533x1xi32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<2x65533x1xi32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_90 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.BitwiseOr - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @bitwiseor_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<11x30x23xi32>, UniformConstant>
  spirv.GlobalVariable @bitwiseor_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x30x23xi32>, UniformConstant>
  spirv.GlobalVariable @bitwiseor_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<11x30x23xi32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @bitwiseor_int, @bitwiseor_int_arg_0, @bitwiseor_int_arg_1, @bitwiseor_int_res_0
  spirv.ARM.Graph @bitwiseor_int(%arg0: !spirv.arm.tensor<11x30x23xi32>, %arg1: !spirv.arm.tensor<1x30x23xi32>) -> (!spirv.arm.tensor<11x30x23xi32>) {
    %0 = spirv.Tosa.BitwiseOr %arg0, %arg1 : !spirv.arm.tensor<11x30x23xi32>, !spirv.arm.tensor<1x30x23xi32> -> !spirv.arm.tensor<11x30x23xi32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<11x30x23xi32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @bitwiseor_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<11x30x23xi32>, UniformConstant>
    spirv.GlobalVariable @bitwiseor_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x30x23xi32>, UniformConstant>
    spirv.GlobalVariable @bitwiseor_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<11x30x23xi32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @bitwiseor_int, @bitwiseor_int_arg_0, @bitwiseor_int_arg_1, @bitwiseor_int_res_0
    spirv.ARM.Graph @bitwiseor_int(%arg0: !spirv.arm.tensor<11x30x23xi32>, %arg1: !spirv.arm.tensor<1x30x23xi32>) -> !spirv.arm.tensor<11x30x23xi32> {
      %0 = spirv.Tosa.BitwiseOr %arg0, %arg1 : !spirv.arm.tensor<11x30x23xi32>, !spirv.arm.tensor<1x30x23xi32> -> !spirv.arm.tensor<11x30x23xi32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<11x30x23xi32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "bitwiseor_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<11x30x23xi32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "bitwiseor_int_arg_1", type = !spirv.ptr<!spirv.arm.tensor<1x30x23xi32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "bitwiseor_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<11x30x23xi32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @bitwiseor_int, interface = [@bitwiseor_int_arg_0, @bitwiseor_int_arg_1, @bitwiseor_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<11x30x23xi32>, !spirv.arm.tensor<1x30x23xi32>) -> !spirv.arm.tensor<11x30x23xi32>, sym_name = "bitwiseor_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<11x30x23xi32>, %arg1: !spirv.arm.tensor<1x30x23xi32>):
      %0 = "spirv.Tosa.BitwiseOr"(%arg0, %arg1) : (!spirv.arm.tensor<11x30x23xi32>, !spirv.arm.tensor<1x30x23xi32>) -> !spirv.arm.tensor<11x30x23xi32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<11x30x23xi32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_91 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.BitwiseXor - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @bitwisexor_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<4x8x13x9xi16>, UniformConstant>
  spirv.GlobalVariable @bitwisexor_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<4x8x1x9xi16>, UniformConstant>
  spirv.GlobalVariable @bitwisexor_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<4x8x13x9xi16>, UniformConstant>
  spirv.ARM.GraphEntryPoint @bitwisexor_int, @bitwisexor_int_arg_0, @bitwisexor_int_arg_1, @bitwisexor_int_res_0
  spirv.ARM.Graph @bitwisexor_int(%arg0: !spirv.arm.tensor<4x8x13x9xi16>, %arg1: !spirv.arm.tensor<4x8x1x9xi16>) -> (!spirv.arm.tensor<4x8x13x9xi16>) {
    %0 = spirv.Tosa.BitwiseXor %arg0, %arg1 : !spirv.arm.tensor<4x8x13x9xi16>, !spirv.arm.tensor<4x8x1x9xi16> -> !spirv.arm.tensor<4x8x13x9xi16>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<4x8x13x9xi16>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @bitwisexor_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<4x8x13x9xi16>, UniformConstant>
    spirv.GlobalVariable @bitwisexor_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<4x8x1x9xi16>, UniformConstant>
    spirv.GlobalVariable @bitwisexor_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<4x8x13x9xi16>, UniformConstant>
    spirv.ARM.GraphEntryPoint @bitwisexor_int, @bitwisexor_int_arg_0, @bitwisexor_int_arg_1, @bitwisexor_int_res_0
    spirv.ARM.Graph @bitwisexor_int(%arg0: !spirv.arm.tensor<4x8x13x9xi16>, %arg1: !spirv.arm.tensor<4x8x1x9xi16>) -> !spirv.arm.tensor<4x8x13x9xi16> {
      %0 = spirv.Tosa.BitwiseXor %arg0, %arg1 : !spirv.arm.tensor<4x8x13x9xi16>, !spirv.arm.tensor<4x8x1x9xi16> -> !spirv.arm.tensor<4x8x13x9xi16>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<4x8x13x9xi16>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "bitwisexor_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<4x8x13x9xi16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "bitwisexor_int_arg_1", type = !spirv.ptr<!spirv.arm.tensor<4x8x1x9xi16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "bitwisexor_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<4x8x13x9xi16>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @bitwisexor_int, interface = [@bitwisexor_int_arg_0, @bitwisexor_int_arg_1, @bitwisexor_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<4x8x13x9xi16>, !spirv.arm.tensor<4x8x1x9xi16>) -> !spirv.arm.tensor<4x8x13x9xi16>, sym_name = "bitwisexor_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<4x8x13x9xi16>, %arg1: !spirv.arm.tensor<4x8x1x9xi16>):
      %0 = "spirv.Tosa.BitwiseXor"(%arg0, %arg1) : (!spirv.arm.tensor<4x8x13x9xi16>, !spirv.arm.tensor<4x8x1x9xi16>) -> !spirv.arm.tensor<4x8x13x9xi16>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<4x8x13x9xi16>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_92 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Maximum - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @maximum_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x12x14x7xf16>, UniformConstant>
  spirv.GlobalVariable @maximum_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<11x12x14x7xf16>, UniformConstant>
  spirv.GlobalVariable @maximum_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<11x12x14x7xf16>, UniformConstant>
  spirv.ARM.GraphEntryPoint @maximum_fp, @maximum_fp_arg_0, @maximum_fp_arg_1, @maximum_fp_res_0
  spirv.ARM.Graph @maximum_fp(%arg0: !spirv.arm.tensor<1x12x14x7xf16>, %arg1: !spirv.arm.tensor<11x12x14x7xf16>) -> (!spirv.arm.tensor<11x12x14x7xf16>) {
    %1 = spirv.Tosa.Maximum nan_mode = <Ignore>, %arg0, %arg1 : !spirv.arm.tensor<1x12x14x7xf16>, !spirv.arm.tensor<11x12x14x7xf16> -> !spirv.arm.tensor<11x12x14x7xf16>
    spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<11x12x14x7xf16>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @maximum_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x12x14x7xf16>, UniformConstant>
    spirv.GlobalVariable @maximum_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<11x12x14x7xf16>, UniformConstant>
    spirv.GlobalVariable @maximum_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<11x12x14x7xf16>, UniformConstant>
    spirv.ARM.GraphEntryPoint @maximum_fp, @maximum_fp_arg_0, @maximum_fp_arg_1, @maximum_fp_res_0
    spirv.ARM.Graph @maximum_fp(%arg0: !spirv.arm.tensor<1x12x14x7xf16>, %arg1: !spirv.arm.tensor<11x12x14x7xf16>) -> !spirv.arm.tensor<11x12x14x7xf16> {
      %0 = spirv.Tosa.Maximum nan_mode = <Ignore>, %arg0, %arg1 : !spirv.arm.tensor<1x12x14x7xf16>, !spirv.arm.tensor<11x12x14x7xf16> -> !spirv.arm.tensor<11x12x14x7xf16>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<11x12x14x7xf16>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "maximum_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<1x12x14x7xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "maximum_fp_arg_1", type = !spirv.ptr<!spirv.arm.tensor<11x12x14x7xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "maximum_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<11x12x14x7xf16>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @maximum_fp, interface = [@maximum_fp_arg_0, @maximum_fp_arg_1, @maximum_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x12x14x7xf16>, !spirv.arm.tensor<11x12x14x7xf16>) -> !spirv.arm.tensor<11x12x14x7xf16>, sym_name = "maximum_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<1x12x14x7xf16>, %arg1: !spirv.arm.tensor<11x12x14x7xf16>):
      %0 = "spirv.Tosa.Maximum"(%arg0, %arg1) <{nan_mode = #spirv.tosa_ext_nan_propagation_mode_type<Ignore>}> : (!spirv.arm.tensor<1x12x14x7xf16>, !spirv.arm.tensor<11x12x14x7xf16>) -> !spirv.arm.tensor<11x12x14x7xf16>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<11x12x14x7xf16>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_93 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Minimum - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @minimum_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x65531x2x1xf32>, UniformConstant>
  spirv.GlobalVariable @minimum_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x1x2x1xf32>, UniformConstant>
  spirv.GlobalVariable @minimum_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<1x65531x2x1xf32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @minimum_fp, @minimum_fp_arg_0, @minimum_fp_arg_1, @minimum_fp_res_0
  spirv.ARM.Graph @minimum_fp(%arg0: !spirv.arm.tensor<1x65531x2x1xf32>, %arg1: !spirv.arm.tensor<1x1x2x1xf32>) -> (!spirv.arm.tensor<1x65531x2x1xf32>) {
    %1 = spirv.Tosa.Minimum nan_mode = <Propagate>, %arg0, %arg1 : !spirv.arm.tensor<1x65531x2x1xf32>, !spirv.arm.tensor<1x1x2x1xf32> -> !spirv.arm.tensor<1x65531x2x1xf32>
    spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<1x65531x2x1xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @minimum_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x65531x2x1xf32>, UniformConstant>
    spirv.GlobalVariable @minimum_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<1x1x2x1xf32>, UniformConstant>
    spirv.GlobalVariable @minimum_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<1x65531x2x1xf32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @minimum_fp, @minimum_fp_arg_0, @minimum_fp_arg_1, @minimum_fp_res_0
    spirv.ARM.Graph @minimum_fp(%arg0: !spirv.arm.tensor<1x65531x2x1xf32>, %arg1: !spirv.arm.tensor<1x1x2x1xf32>) -> !spirv.arm.tensor<1x65531x2x1xf32> {
      %0 = spirv.Tosa.Minimum nan_mode = <Propagate>, %arg0, %arg1 : !spirv.arm.tensor<1x65531x2x1xf32>, !spirv.arm.tensor<1x1x2x1xf32> -> !spirv.arm.tensor<1x65531x2x1xf32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<1x65531x2x1xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "minimum_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<1x65531x2x1xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "minimum_fp_arg_1", type = !spirv.ptr<!spirv.arm.tensor<1x1x2x1xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "minimum_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<1x65531x2x1xf32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @minimum_fp, interface = [@minimum_fp_arg_0, @minimum_fp_arg_1, @minimum_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x65531x2x1xf32>, !spirv.arm.tensor<1x1x2x1xf32>) -> !spirv.arm.tensor<1x65531x2x1xf32>, sym_name = "minimum_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<1x65531x2x1xf32>, %arg1: !spirv.arm.tensor<1x1x2x1xf32>):
      %0 = "spirv.Tosa.Minimum"(%arg0, %arg1) <{nan_mode = #spirv.tosa_ext_nan_propagation_mode_type<Propagate>}> : (!spirv.arm.tensor<1x65531x2x1xf32>, !spirv.arm.tensor<1x1x2x1xf32>) -> !spirv.arm.tensor<1x65531x2x1xf32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<1x65531x2x1xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_94 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.BitwiseAnd - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @bitwiseand_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<4x1x7x12xi16>, UniformConstant>
  spirv.GlobalVariable @bitwiseand_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<4x13x7x12xi16>, UniformConstant>
  spirv.GlobalVariable @bitwiseand_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<4x13x7x12xi16>, UniformConstant>
  spirv.ARM.GraphEntryPoint @bitwiseand_int, @bitwiseand_int_arg_0, @bitwiseand_int_arg_1, @bitwiseand_int_res_0
  spirv.ARM.Graph @bitwiseand_int(%arg0: !spirv.arm.tensor<4x1x7x12xi16>, %arg1: !spirv.arm.tensor<4x13x7x12xi16>) -> (!spirv.arm.tensor<4x13x7x12xi16>) {
    %0 = spirv.Tosa.BitwiseAnd %arg0, %arg1 : !spirv.arm.tensor<4x1x7x12xi16>, !spirv.arm.tensor<4x13x7x12xi16> -> !spirv.arm.tensor<4x13x7x12xi16>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<4x13x7x12xi16>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @bitwiseand_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<4x1x7x12xi16>, UniformConstant>
    spirv.GlobalVariable @bitwiseand_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<4x13x7x12xi16>, UniformConstant>
    spirv.GlobalVariable @bitwiseand_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<4x13x7x12xi16>, UniformConstant>
    spirv.ARM.GraphEntryPoint @bitwiseand_int, @bitwiseand_int_arg_0, @bitwiseand_int_arg_1, @bitwiseand_int_res_0
    spirv.ARM.Graph @bitwiseand_int(%arg0: !spirv.arm.tensor<4x1x7x12xi16>, %arg1: !spirv.arm.tensor<4x13x7x12xi16>) -> !spirv.arm.tensor<4x13x7x12xi16> {
      %0 = spirv.Tosa.BitwiseAnd %arg0, %arg1 : !spirv.arm.tensor<4x1x7x12xi16>, !spirv.arm.tensor<4x13x7x12xi16> -> !spirv.arm.tensor<4x13x7x12xi16>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<4x13x7x12xi16>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "bitwiseand_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<4x1x7x12xi16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "bitwiseand_int_arg_1", type = !spirv.ptr<!spirv.arm.tensor<4x13x7x12xi16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "bitwiseand_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<4x13x7x12xi16>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @bitwiseand_int, interface = [@bitwiseand_int_arg_0, @bitwiseand_int_arg_1, @bitwiseand_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<4x1x7x12xi16>, !spirv.arm.tensor<4x13x7x12xi16>) -> !spirv.arm.tensor<4x13x7x12xi16>, sym_name = "bitwiseand_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<4x1x7x12xi16>, %arg1: !spirv.arm.tensor<4x13x7x12xi16>):
      %0 = "spirv.Tosa.BitwiseAnd"(%arg0, %arg1) : (!spirv.arm.tensor<4x1x7x12xi16>, !spirv.arm.tensor<4x13x7x12xi16>) -> !spirv.arm.tensor<4x13x7x12xi16>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<4x13x7x12xi16>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_95 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.ArithmeticRightShift - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @arithmeticrightshift_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x47x22xi16>, UniformConstant>
  spirv.GlobalVariable @arithmeticrightshift_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<49x47x22xi16>, UniformConstant>
  spirv.GlobalVariable @arithmeticrightshift_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<49x47x22xi16>, UniformConstant>
  spirv.ARM.GraphEntryPoint @arithmeticrightshift_int, @arithmeticrightshift_int_arg_0, @arithmeticrightshift_int_arg_1, @arithmeticrightshift_int_res_0
  spirv.ARM.Graph @arithmeticrightshift_int(%arg0: !spirv.arm.tensor<1x47x22xi16>, %arg1: !spirv.arm.tensor<49x47x22xi16>) -> (!spirv.arm.tensor<49x47x22xi16>) {
    %1 = spirv.Tosa.ArithmeticRightShift round = true, %arg0, %arg1 : !spirv.arm.tensor<1x47x22xi16>, !spirv.arm.tensor<49x47x22xi16> -> !spirv.arm.tensor<49x47x22xi16>
    spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<49x47x22xi16>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @arithmeticrightshift_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<1x47x22xi16>, UniformConstant>
    spirv.GlobalVariable @arithmeticrightshift_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<49x47x22xi16>, UniformConstant>
    spirv.GlobalVariable @arithmeticrightshift_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<49x47x22xi16>, UniformConstant>
    spirv.ARM.GraphEntryPoint @arithmeticrightshift_int, @arithmeticrightshift_int_arg_0, @arithmeticrightshift_int_arg_1, @arithmeticrightshift_int_res_0
    spirv.ARM.Graph @arithmeticrightshift_int(%arg0: !spirv.arm.tensor<1x47x22xi16>, %arg1: !spirv.arm.tensor<49x47x22xi16>) -> !spirv.arm.tensor<49x47x22xi16> {
      %0 = spirv.Tosa.ArithmeticRightShift round = true, %arg0, %arg1 : !spirv.arm.tensor<1x47x22xi16>, !spirv.arm.tensor<49x47x22xi16> -> !spirv.arm.tensor<49x47x22xi16>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<49x47x22xi16>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "arithmeticrightshift_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<1x47x22xi16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "arithmeticrightshift_int_arg_1", type = !spirv.ptr<!spirv.arm.tensor<49x47x22xi16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "arithmeticrightshift_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<49x47x22xi16>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @arithmeticrightshift_int, interface = [@arithmeticrightshift_int_arg_0, @arithmeticrightshift_int_arg_1, @arithmeticrightshift_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x47x22xi16>, !spirv.arm.tensor<49x47x22xi16>) -> !spirv.arm.tensor<49x47x22xi16>, sym_name = "arithmeticrightshift_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<1x47x22xi16>, %arg1: !spirv.arm.tensor<49x47x22xi16>):
      %0 = "spirv.Tosa.ArithmeticRightShift"(%arg0, %arg1) <{round = true}> : (!spirv.arm.tensor<1x47x22xi16>, !spirv.arm.tensor<49x47x22xi16>) -> !spirv.arm.tensor<49x47x22xi16>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<49x47x22xi16>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_96 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Select - PRO-INT
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @select_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<4x1x4x5xi1>, UniformConstant>
  spirv.GlobalVariable @select_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<4x6x4x5xi8>, UniformConstant>
  spirv.GlobalVariable @select_int_arg_2 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<4x6x4x5xi8>, UniformConstant>
  spirv.GlobalVariable @select_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<4x6x4x5xi8>, UniformConstant>
  spirv.ARM.GraphEntryPoint @select_int, @select_int_arg_0, @select_int_arg_1, @select_int_arg_2, @select_int_res_0
  spirv.ARM.Graph @select_int(%arg0: !spirv.arm.tensor<4x1x4x5xi1>, %arg1: !spirv.arm.tensor<4x6x4x5xi8>, %arg2: !spirv.arm.tensor<4x6x4x5xi8>) -> (!spirv.arm.tensor<4x6x4x5xi8>) {
    %0 = spirv.Tosa.Select %arg0, %arg1, %arg2 : !spirv.arm.tensor<4x1x4x5xi1>, !spirv.arm.tensor<4x6x4x5xi8>, !spirv.arm.tensor<4x6x4x5xi8> -> !spirv.arm.tensor<4x6x4x5xi8>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<4x6x4x5xi8>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @select_int_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<4x1x4x5xi1>, UniformConstant>
    spirv.GlobalVariable @select_int_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<4x6x4x5xi8>, UniformConstant>
    spirv.GlobalVariable @select_int_arg_2 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<4x6x4x5xi8>, UniformConstant>
    spirv.GlobalVariable @select_int_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<4x6x4x5xi8>, UniformConstant>
    spirv.ARM.GraphEntryPoint @select_int, @select_int_arg_0, @select_int_arg_1, @select_int_arg_2, @select_int_res_0
    spirv.ARM.Graph @select_int(%arg0: !spirv.arm.tensor<4x1x4x5xi1>, %arg1: !spirv.arm.tensor<4x6x4x5xi8>, %arg2: !spirv.arm.tensor<4x6x4x5xi8>) -> !spirv.arm.tensor<4x6x4x5xi8> {
      %0 = spirv.Tosa.Select %arg0, %arg1, %arg2 : !spirv.arm.tensor<4x1x4x5xi1>, !spirv.arm.tensor<4x6x4x5xi8>, !spirv.arm.tensor<4x6x4x5xi8> -> !spirv.arm.tensor<4x6x4x5xi8>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<4x6x4x5xi8>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "select_int_arg_0", type = !spirv.ptr<!spirv.arm.tensor<4x1x4x5xi1>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "select_int_arg_1", type = !spirv.ptr<!spirv.arm.tensor<4x6x4x5xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 2 : i32, descriptor_set = 0 : i32, sym_name = "select_int_arg_2", type = !spirv.ptr<!spirv.arm.tensor<4x6x4x5xi8>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "select_int_res_0", type = !spirv.ptr<!spirv.arm.tensor<4x6x4x5xi8>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @select_int, interface = [@select_int_arg_0, @select_int_arg_1, @select_int_arg_2, @select_int_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<4x1x4x5xi1>, !spirv.arm.tensor<4x6x4x5xi8>, !spirv.arm.tensor<4x6x4x5xi8>) -> !spirv.arm.tensor<4x6x4x5xi8>, sym_name = "select_int"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<4x1x4x5xi1>, %arg1: !spirv.arm.tensor<4x6x4x5xi8>, %arg2: !spirv.arm.tensor<4x6x4x5xi8>):
      %0 = "spirv.Tosa.Select"(%arg0, %arg1, %arg2) : (!spirv.arm.tensor<4x1x4x5xi1>, !spirv.arm.tensor<4x6x4x5xi8>, !spirv.arm.tensor<4x6x4x5xi8>) -> !spirv.arm.tensor<4x6x4x5xi8>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<4x6x4x5xi8>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_97 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Scatter - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @scatter_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<18x34x25xf16>, UniformConstant>
  spirv.GlobalVariable @scatter_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<18x20xi32>, UniformConstant>
  spirv.GlobalVariable @scatter_fp_arg_2 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<18x20x25xf16>, UniformConstant>
  spirv.GlobalVariable @scatter_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<18x34x25xf16>, UniformConstant>
  spirv.ARM.GraphEntryPoint @scatter_fp, @scatter_fp_arg_0, @scatter_fp_arg_1, @scatter_fp_arg_2, @scatter_fp_res_0
  spirv.ARM.Graph @scatter_fp(%arg0: !spirv.arm.tensor<18x34x25xf16>, %arg1: !spirv.arm.tensor<18x20xi32>, %arg2: !spirv.arm.tensor<18x20x25xf16>) -> (!spirv.arm.tensor<18x34x25xf16>) {
    %0 = spirv.Tosa.Scatter %arg0, %arg1, %arg2 : !spirv.arm.tensor<18x34x25xf16>, !spirv.arm.tensor<18x20xi32>, !spirv.arm.tensor<18x20x25xf16> -> !spirv.arm.tensor<18x34x25xf16>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<18x34x25xf16>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @scatter_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<18x34x25xf16>, UniformConstant>
    spirv.GlobalVariable @scatter_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<18x20xi32>, UniformConstant>
    spirv.GlobalVariable @scatter_fp_arg_2 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<18x20x25xf16>, UniformConstant>
    spirv.GlobalVariable @scatter_fp_res_0 bind(1, 0) : !spirv.ptr<!spirv.arm.tensor<18x34x25xf16>, UniformConstant>
    spirv.ARM.GraphEntryPoint @scatter_fp, @scatter_fp_arg_0, @scatter_fp_arg_1, @scatter_fp_arg_2, @scatter_fp_res_0
    spirv.ARM.Graph @scatter_fp(%arg0: !spirv.arm.tensor<18x34x25xf16>, %arg1: !spirv.arm.tensor<18x20xi32>, %arg2: !spirv.arm.tensor<18x20x25xf16>) -> !spirv.arm.tensor<18x34x25xf16> {
      %0 = spirv.Tosa.Scatter %arg0, %arg1, %arg2 : !spirv.arm.tensor<18x34x25xf16>, !spirv.arm.tensor<18x20xi32>, !spirv.arm.tensor<18x20x25xf16> -> !spirv.arm.tensor<18x34x25xf16>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<18x34x25xf16>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "scatter_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<18x34x25xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "scatter_fp_arg_1", type = !spirv.ptr<!spirv.arm.tensor<18x20xi32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 2 : i32, descriptor_set = 0 : i32, sym_name = "scatter_fp_arg_2", type = !spirv.ptr<!spirv.arm.tensor<18x20x25xf16>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 1 : i32, sym_name = "scatter_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<18x34x25xf16>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @scatter_fp, interface = [@scatter_fp_arg_0, @scatter_fp_arg_1, @scatter_fp_arg_2, @scatter_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<18x34x25xf16>, !spirv.arm.tensor<18x20xi32>, !spirv.arm.tensor<18x20x25xf16>) -> !spirv.arm.tensor<18x34x25xf16>, sym_name = "scatter_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<18x34x25xf16>, %arg1: !spirv.arm.tensor<18x20xi32>, %arg2: !spirv.arm.tensor<18x20x25xf16>):
      %0 = "spirv.Tosa.Scatter"(%arg0, %arg1, %arg2) : (!spirv.arm.tensor<18x34x25xf16>, !spirv.arm.tensor<18x20xi32>, !spirv.arm.tensor<18x20x25xf16>) -> !spirv.arm.tensor<18x34x25xf16>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<18x34x25xf16>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_98 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.TOSA.Concat - PRO-FP
//===----------------------------------------------------------------------===//

spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
  spirv.GlobalVariable @concat_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<40x31x19xf32>, UniformConstant>
  spirv.GlobalVariable @concat_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<40x15x19xf32>, UniformConstant>
  spirv.GlobalVariable @concat_fp_arg_2 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<40x16x19xf32>, UniformConstant>
  spirv.GlobalVariable @concat_fp_res_0 bind(0, 3) : !spirv.ptr<!spirv.arm.tensor<40x62x19xf32>, UniformConstant>
  spirv.ARM.GraphEntryPoint @concat_fp, @concat_fp_arg_0, @concat_fp_arg_1, @concat_fp_arg_2, @concat_fp_res_0
  spirv.ARM.Graph @concat_fp(%arg0: !spirv.arm.tensor<40x31x19xf32>, %arg1: !spirv.arm.tensor<40x15x19xf32>, %arg2: !spirv.arm.tensor<40x16x19xf32>) -> (!spirv.arm.tensor<40x62x19xf32>) {
    %1 = spirv.Tosa.Concat axis = 1, %arg0, %arg1, %arg2 : !spirv.arm.tensor<40x31x19xf32>, !spirv.arm.tensor<40x15x19xf32>, !spirv.arm.tensor<40x16x19xf32> -> !spirv.arm.tensor<40x62x19xf32>
    spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<40x62x19xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]> {
    spirv.GlobalVariable @concat_fp_arg_0 bind(0, 0) : !spirv.ptr<!spirv.arm.tensor<40x31x19xf32>, UniformConstant>
    spirv.GlobalVariable @concat_fp_arg_1 bind(0, 1) : !spirv.ptr<!spirv.arm.tensor<40x15x19xf32>, UniformConstant>
    spirv.GlobalVariable @concat_fp_arg_2 bind(0, 2) : !spirv.ptr<!spirv.arm.tensor<40x16x19xf32>, UniformConstant>
    spirv.GlobalVariable @concat_fp_res_0 bind(0, 3) : !spirv.ptr<!spirv.arm.tensor<40x62x19xf32>, UniformConstant>
    spirv.ARM.GraphEntryPoint @concat_fp, @concat_fp_arg_0, @concat_fp_arg_1, @concat_fp_arg_2, @concat_fp_res_0
    spirv.ARM.Graph @concat_fp(%arg0: !spirv.arm.tensor<40x31x19xf32>, %arg1: !spirv.arm.tensor<40x15x19xf32>, %arg2: !spirv.arm.tensor<40x16x19xf32>) -> !spirv.arm.tensor<40x62x19xf32> {
      %0 = spirv.Tosa.Concat axis = 1, %arg0, %arg1, %arg2 : !spirv.arm.tensor<40x31x19xf32>, !spirv.arm.tensor<40x15x19xf32>, !spirv.arm.tensor<40x16x19xf32> -> !spirv.arm.tensor<40x62x19xf32>
      spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<40x62x19xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.3, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model]>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "concat_fp_arg_0", type = !spirv.ptr<!spirv.arm.tensor<40x31x19xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "concat_fp_arg_1", type = !spirv.ptr<!spirv.arm.tensor<40x15x19xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 2 : i32, descriptor_set = 0 : i32, sym_name = "concat_fp_arg_2", type = !spirv.ptr<!spirv.arm.tensor<40x16x19xf32>, UniformConstant>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 3 : i32, descriptor_set = 0 : i32, sym_name = "concat_fp_res_0", type = !spirv.ptr<!spirv.arm.tensor<40x62x19xf32>, UniformConstant>}> : () -> ()
    "spirv.ARM.GraphEntryPoint"() <{fn = @concat_fp, interface = [@concat_fp_arg_0, @concat_fp_arg_1, @concat_fp_arg_2, @concat_fp_res_0]}> : () -> ()
    "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<40x31x19xf32>, !spirv.arm.tensor<40x15x19xf32>, !spirv.arm.tensor<40x16x19xf32>) -> !spirv.arm.tensor<40x62x19xf32>, sym_name = "concat_fp"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<40x31x19xf32>, %arg1: !spirv.arm.tensor<40x15x19xf32>, %arg2: !spirv.arm.tensor<40x16x19xf32>):
      %0 = "spirv.Tosa.Concat"(%arg0, %arg1, %arg2) <{axis = 1 : i32}> : (!spirv.arm.tensor<40x31x19xf32>, !spirv.arm.tensor<40x15x19xf32>, !spirv.arm.tensor<40x16x19xf32>) -> !spirv.arm.tensor<40x62x19xf32>
      "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<40x62x19xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_99 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  spirv.func @copy_memory_simple() "None" {
    %0 = spirv.Variable : !spirv.ptr<f32, Function>
    %1 = spirv.Variable : !spirv.ptr<f32, Function>
    spirv.CopyMemory "Function" %0, "Function" %1 : f32
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.func @copy_memory_simple() "None" {
      %0 = spirv.Variable : !spirv.ptr<f32, Function>
      %1 = spirv.Variable : !spirv.ptr<f32, Function>
      spirv.CopyMemory  "Function" %0,  "Function" %1,  : f32
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "copy_memory_simple"}> ({
      %0 = "spirv.Variable"() <{storage_class = #spirv.storage_class<Function>}> : () -> !spirv.ptr<f32, Function>
      %1 = "spirv.Variable"() <{storage_class = #spirv.storage_class<Function>}> : () -> !spirv.ptr<f32, Function>
      "spirv.CopyMemory"(%0, %1) : (!spirv.ptr<f32, Function>, !spirv.ptr<f32, Function>) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_100 {
            input: r#"spirv.module Physical64 OpenCL requires #spirv.vce<v1.1, [Kernel, Addresses, NamedBarrier, Linkage], []> {
  spirv.func @named_barrier(%subgroup_count : i32) -> () "None" {
    %nb = spirv.NamedBarrierInitialize %subgroup_count : i32 -> !spirv.named_barrier
    spirv.MemoryNamedBarrier %nb, <Workgroup>, <AcquireRelease|WorkgroupMemory> : !spirv.named_barrier
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Physical64 OpenCL requires #spirv.vce<v1.1, [Kernel, Addresses, NamedBarrier, Linkage], []> {
    spirv.func @named_barrier(%arg0: i32) "None" {
      %0 = spirv.NamedBarrierInitialize %arg0 : i32 -> !spirv.named_barrier
      spirv.MemoryNamedBarrier %0, <Workgroup>, <AcquireRelease|WorkgroupMemory> : !spirv.named_barrier
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Physical64>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.1, [Kernel, Addresses, NamedBarrier, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "named_barrier"}> ({
    ^bb0(%arg0: i32):
      %0 = "spirv.NamedBarrierInitialize"(%arg0) : (i32) -> !spirv.named_barrier
      "spirv.MemoryNamedBarrier"(%0) <{memory_scope = #spirv.scope<Workgroup>, memory_semantics = #spirv.memory_semantics<AcquireRelease|WorkgroupMemory>}> : (!spirv.named_barrier) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_101 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.INTEL.SplitBarrier
//===----------------------------------------------------------------------===//

spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, SplitBarrierINTEL], [SPV_INTEL_split_barrier]> {
  spirv.func @split_barrier() "None" {
    spirv.INTEL.ControlBarrierArrive <Workgroup> <Device> <Acquire|UniformMemory>
    spirv.INTEL.ControlBarrierWait <Workgroup> <Device> <Acquire|UniformMemory>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, SplitBarrierINTEL], [SPV_INTEL_split_barrier]> {
    spirv.func @split_barrier() "None" {
      spirv.INTEL.ControlBarrierArrive <Workgroup> <Device> <Acquire|UniformMemory>
      spirv.INTEL.ControlBarrierWait <Workgroup> <Device> <Acquire|UniformMemory>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage, SplitBarrierINTEL], [SPV_INTEL_split_barrier]>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "split_barrier"}> ({
      "spirv.INTEL.ControlBarrierArrive"() <{execution_scope = #spirv.scope<Workgroup>, memory_scope = #spirv.scope<Device>, memory_semantics = #spirv.memory_semantics<Acquire|UniformMemory>}> : () -> ()
      "spirv.INTEL.ControlBarrierWait"() <{execution_scope = #spirv.scope<Workgroup>, memory_scope = #spirv.scope<Device>, memory_semantics = #spirv.memory_semantics<Acquire|UniformMemory>}> : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_102 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  spirv.func @memory_barrier_0() -> () "None" {
    spirv.MemoryBarrier <Device>, <Release|UniformMemory>
    spirv.Return
  }
  spirv.func @memory_barrier_1() -> () "None" {
    spirv.MemoryBarrier <Subgroup>, <AcquireRelease|SubgroupMemory>
    spirv.Return
  }
  spirv.func @control_barrier_0() -> () "None" {
    spirv.ControlBarrier <Device>, <Workgroup>, <Release|UniformMemory>
    spirv.Return
  }
  spirv.func @control_barrier_1() -> () "None" {
    spirv.ControlBarrier <Workgroup>, <Invocation>, <AcquireRelease|UniformMemory>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.func @memory_barrier_0() "None" {
      spirv.MemoryBarrier <Device>, <Release|UniformMemory>
      spirv.Return
    }
    spirv.func @memory_barrier_1() "None" {
      spirv.MemoryBarrier <Subgroup>, <AcquireRelease|SubgroupMemory>
      spirv.Return
    }
    spirv.func @control_barrier_0() "None" {
      spirv.ControlBarrier <Device>, <Workgroup>, <Release|UniformMemory>
      spirv.Return
    }
    spirv.func @control_barrier_1() "None" {
      spirv.ControlBarrier <Workgroup>, <Invocation>, <AcquireRelease|UniformMemory>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "memory_barrier_0"}> ({
      "spirv.MemoryBarrier"() <{memory_scope = #spirv.scope<Device>, memory_semantics = #spirv.memory_semantics<Release|UniformMemory>}> : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "memory_barrier_1"}> ({
      "spirv.MemoryBarrier"() <{memory_scope = #spirv.scope<Subgroup>, memory_semantics = #spirv.memory_semantics<AcquireRelease|SubgroupMemory>}> : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "control_barrier_0"}> ({
      "spirv.ControlBarrier"() <{execution_scope = #spirv.scope<Device>, memory_scope = #spirv.scope<Workgroup>, memory_semantics = #spirv.memory_semantics<Release|UniformMemory>}> : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "control_barrier_1"}> ({
      "spirv.ControlBarrier"() <{execution_scope = #spirv.scope<Workgroup>, memory_scope = #spirv.scope<Invocation>, memory_semantics = #spirv.memory_semantics<AcquireRelease|UniformMemory>}> : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_103 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, Bfloat16ConversionINTEL, Int16], [SPV_INTEL_bfloat16_conversion]> {
  spirv.func @f32_to_bf16(%arg0 : f32) "None" {
    %0 = spirv.INTEL.ConvertFToBF16 %arg0 : f32 to i16
    spirv.Return
  }

  spirv.func @f32_to_bf16_vec(%arg0 : vector<2xf32>) "None" {
    %0 = spirv.INTEL.ConvertFToBF16 %arg0 : vector<2xf32> to vector<2xi16>
    spirv.Return
  }

  spirv.func @bf16_to_f32(%arg0 : i16) "None" {
    %0 = spirv.INTEL.ConvertBF16ToF %arg0 : i16 to f32
    spirv.Return
  }

  spirv.func @bf16_to_f32_vec(%arg0 : vector<2xi16>) "None" {
    %0 = spirv.INTEL.ConvertBF16ToF %arg0 : vector<2xi16> to vector<2xf32>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, Bfloat16ConversionINTEL, Int16], [SPV_INTEL_bfloat16_conversion]> {
    spirv.func @f32_to_bf16(%arg0: f32) "None" {
      %0 = spirv.INTEL.ConvertFToBF16 %arg0 : f32 to i16
      spirv.Return
    }
    spirv.func @f32_to_bf16_vec(%arg0: vector<2xf32>) "None" {
      %0 = spirv.INTEL.ConvertFToBF16 %arg0 : vector<2xf32> to vector<2xi16>
      spirv.Return
    }
    spirv.func @bf16_to_f32(%arg0: i16) "None" {
      %0 = spirv.INTEL.ConvertBF16ToF %arg0 : i16 to f32
      spirv.Return
    }
    spirv.func @bf16_to_f32_vec(%arg0: vector<2xi16>) "None" {
      %0 = spirv.INTEL.ConvertBF16ToF %arg0 : vector<2xi16> to vector<2xf32>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage, Bfloat16ConversionINTEL, Int16], [SPV_INTEL_bfloat16_conversion]>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "f32_to_bf16"}> ({
    ^bb0(%arg3: f32):
      %3 = "spirv.INTEL.ConvertFToBF16"(%arg3) : (f32) -> i16
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xf32>) -> (), sym_name = "f32_to_bf16_vec"}> ({
    ^bb0(%arg2: vector<2xf32>):
      %2 = "spirv.INTEL.ConvertFToBF16"(%arg2) : (vector<2xf32>) -> vector<2xi16>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i16) -> (), sym_name = "bf16_to_f32"}> ({
    ^bb0(%arg1: i16):
      %1 = "spirv.INTEL.ConvertBF16ToF"(%arg1) : (i16) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xi16>) -> (), sym_name = "bf16_to_f32_vec"}> ({
    ^bb0(%arg0: vector<2xi16>):
      %0 = "spirv.INTEL.ConvertBF16ToF"(%arg0) : (vector<2xi16>) -> vector<2xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_104 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.INTEL.MaskedGather / MaskedScatter
//===----------------------------------------------------------------------===//

spirv.module Physical64 OpenCL requires #spirv.vce<v1.0, [Kernel, Addresses, Linkage, MaskedGatherScatterINTEL], [SPV_INTEL_masked_gather_scatter]> {
  spirv.func @masked_gather_f32(
      %ptrs : vector<4x!spirv.ptr<f32, CrossWorkgroup>>,
      %alignment : i32,
      %mask : vector<4xi1>,
      %fill : vector<4xf32>) "None" {
    %0 = spirv.INTEL.MaskedGather %ptrs, %alignment, %mask, %fill
         : vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32,
           vector<4xi1>, vector<4xf32> -> vector<4xf32>
    spirv.Return
  }

  spirv.func @masked_gather_i32(
      %ptrs : vector<4x!spirv.ptr<i32, CrossWorkgroup>>,
      %alignment : i32,
      %mask : vector<4xi1>,
      %fill : vector<4xi32>) "None" {
    %0 = spirv.INTEL.MaskedGather %ptrs, %alignment, %mask, %fill
         : vector<4x!spirv.ptr<i32, CrossWorkgroup>>, i32,
           vector<4xi1>, vector<4xi32> -> vector<4xi32>
    spirv.Return
  }

  spirv.func @masked_scatter_f32(
      %ptrs : vector<4x!spirv.ptr<f32, CrossWorkgroup>>,
      %alignment : i32,
      %mask : vector<4xi1>,
      %values : vector<4xf32>) "None" {
    spirv.INTEL.MaskedScatter %ptrs, %alignment, %mask, %values
         : vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32,
           vector<4xi1>, vector<4xf32>
    spirv.Return
  }

  spirv.func @masked_scatter_i32(
      %ptrs : vector<4x!spirv.ptr<i32, CrossWorkgroup>>,
      %alignment : i32,
      %mask : vector<4xi1>,
      %values : vector<4xi32>) "None" {
    spirv.INTEL.MaskedScatter %ptrs, %alignment, %mask, %values
         : vector<4x!spirv.ptr<i32, CrossWorkgroup>>, i32,
           vector<4xi1>, vector<4xi32>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Physical64 OpenCL requires #spirv.vce<v1.0, [Kernel, Addresses, Linkage, MaskedGatherScatterINTEL], [SPV_INTEL_masked_gather_scatter]> {
    spirv.func @masked_gather_f32(%arg0: vector<4x!spirv.ptr<f32, CrossWorkgroup>>, %arg1: i32, %arg2: vector<4xi1>, %arg3: vector<4xf32>) "None" {
      %0 = spirv.INTEL.MaskedGather %arg0, %arg1, %arg2, %arg3 : vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xf32> -> vector<4xf32>
      spirv.Return
    }
    spirv.func @masked_gather_i32(%arg0: vector<4x!spirv.ptr<i32, CrossWorkgroup>>, %arg1: i32, %arg2: vector<4xi1>, %arg3: vector<4xi32>) "None" {
      %0 = spirv.INTEL.MaskedGather %arg0, %arg1, %arg2, %arg3 : vector<4x!spirv.ptr<i32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xi32> -> vector<4xi32>
      spirv.Return
    }
    spirv.func @masked_scatter_f32(%arg0: vector<4x!spirv.ptr<f32, CrossWorkgroup>>, %arg1: i32, %arg2: vector<4xi1>, %arg3: vector<4xf32>) "None" {
      spirv.INTEL.MaskedScatter %arg0, %arg1, %arg2, %arg3 : vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xf32>
      spirv.Return
    }
    spirv.func @masked_scatter_i32(%arg0: vector<4x!spirv.ptr<i32, CrossWorkgroup>>, %arg1: i32, %arg2: vector<4xi1>, %arg3: vector<4xi32>) "None" {
      spirv.INTEL.MaskedScatter %arg0, %arg1, %arg2, %arg3 : vector<4x!spirv.ptr<i32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xi32>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Physical64>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.0, [Kernel, Addresses, Linkage, MaskedGatherScatterINTEL], [SPV_INTEL_masked_gather_scatter]>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xf32>) -> (), sym_name = "masked_gather_f32"}> ({
    ^bb0(%arg12: vector<4x!spirv.ptr<f32, CrossWorkgroup>>, %arg13: i32, %arg14: vector<4xi1>, %arg15: vector<4xf32>):
      %1 = "spirv.INTEL.MaskedGather"(%arg12, %arg13, %arg14, %arg15) : (vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4x!spirv.ptr<i32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xi32>) -> (), sym_name = "masked_gather_i32"}> ({
    ^bb0(%arg8: vector<4x!spirv.ptr<i32, CrossWorkgroup>>, %arg9: i32, %arg10: vector<4xi1>, %arg11: vector<4xi32>):
      %0 = "spirv.INTEL.MaskedGather"(%arg8, %arg9, %arg10, %arg11) : (vector<4x!spirv.ptr<i32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xi32>) -> vector<4xi32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xf32>) -> (), sym_name = "masked_scatter_f32"}> ({
    ^bb0(%arg4: vector<4x!spirv.ptr<f32, CrossWorkgroup>>, %arg5: i32, %arg6: vector<4xi1>, %arg7: vector<4xf32>):
      "spirv.INTEL.MaskedScatter"(%arg4, %arg5, %arg6, %arg7) : (vector<4x!spirv.ptr<f32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xf32>) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4x!spirv.ptr<i32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xi32>) -> (), sym_name = "masked_scatter_i32"}> ({
    ^bb0(%arg0: vector<4x!spirv.ptr<i32, CrossWorkgroup>>, %arg1: i32, %arg2: vector<4xi1>, %arg3: vector<4xi32>):
      "spirv.INTEL.MaskedScatter"(%arg0, %arg1, %arg2, %arg3) : (vector<4x!spirv.ptr<i32, CrossWorkgroup>>, i32, vector<4xi1>, vector<4xi32>) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_105 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  spirv.func @sampled_image(%arg0 : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, %arg1 : !spirv.sampler) "None" {
    %0 = spirv.SampledImage %arg0, %arg1 : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, !spirv.sampler -> !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.func @sampled_image(%arg0: !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, %arg1: !spirv.sampler) "None" {
      %0 = spirv.SampledImage %arg0, %arg1 : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, !spirv.sampler -> !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, !spirv.sampler) -> (), sym_name = "sampled_image"}> ({
    ^bb0(%arg0: !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, %arg1: !spirv.sampler):
      %0 = "spirv.SampledImage"(%arg0, %arg1) : (!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, !spirv.sampler) -> !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>>
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_106 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.INTEL.RoundFToTF32
//===----------------------------------------------------------------------===//

spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, TensorFloat32RoundingINTEL], [SPV_INTEL_tensor_float32_conversion]> {
  spirv.func @f32_to_tf32(%arg0 : f32) "None" {
    %1 = spirv.INTEL.RoundFToTF32 %arg0 : f32 to f32
    spirv.Return
  }

  spirv.func @f32_to_tf32_vec(%arg0 : vector<2xf32>) "None" {
    %1 = spirv.INTEL.RoundFToTF32 %arg0 : vector<2xf32> to vector<2xf32>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, TensorFloat32RoundingINTEL], [SPV_INTEL_tensor_float32_conversion]> {
    spirv.func @f32_to_tf32(%arg0: f32) "None" {
      %0 = spirv.INTEL.RoundFToTF32 %arg0 : f32 to f32
      spirv.Return
    }
    spirv.func @f32_to_tf32_vec(%arg0: vector<2xf32>) "None" {
      %0 = spirv.INTEL.RoundFToTF32 %arg0 : vector<2xf32> to vector<2xf32>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage, TensorFloat32RoundingINTEL], [SPV_INTEL_tensor_float32_conversion]>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "f32_to_tf32"}> ({
    ^bb0(%arg1: f32):
      %1 = "spirv.INTEL.RoundFToTF32"(%arg1) : (f32) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xf32>) -> (), sym_name = "f32_to_tf32_vec"}> ({
    ^bb0(%arg0: vector<2xf32>):
      %0 = "spirv.INTEL.RoundFToTF32"(%arg0) : (vector<2xf32>) -> vector<2xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_107 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.GroupNonUniformBallotFindLSB
//===----------------------------------------------------------------------===//

func.func @group_non_uniform_ballot_find_msb(%value : vector<4xi32>) -> i32 {
  %0 = spirv.GroupNonUniformBallotFindMSB <Subgroup> %value : vector<4xi32>, i32
  return %0: i32
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_ballot_find_msb(%arg0: vector<4xi32>) -> i32 {
    %0 = spirv.GroupNonUniformBallotFindMSB <Subgroup> %arg0 : vector<4xi32>, i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>) -> i32, sym_name = "group_non_uniform_ballot_find_msb"}> ({
  ^bb0(%arg0: vector<4xi32>):
    %0 = "spirv.GroupNonUniformBallotFindMSB"(%arg0) <{execution_scope = #spirv.scope<Subgroup>}> : (vector<4xi32>) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_108 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, ReplicatedCompositesEXT], [SPV_EXT_replicated_composites]> {

  spirv.SpecConstant @sc_i32_1 = 1 : i32

  spirv.EXT.SpecConstantCompositeReplicate @scc_splat_array_of_i32 (@sc_i32_1) : !spirv.array<3 x i32>

  spirv.EXT.SpecConstantCompositeReplicate @scc_splat_struct_of_i32 (@sc_i32_1) : !spirv.struct<(i32, i32, i32)>

  spirv.EXT.SpecConstantCompositeReplicate @scc_splat_vector_of_i32 (@sc_i32_1) : vector<3 x i32>

  spirv.SpecConstant @sc_f32_1 = 1.0 : f32

  spirv.EXT.SpecConstantCompositeReplicate @scc_splat_array_of_f32 (@sc_f32_1) : !spirv.array<3 x f32>

  spirv.EXT.SpecConstantCompositeReplicate @scc_splat_struct_of_f32 (@sc_f32_1) : !spirv.struct<(f32, f32, f32)>

  spirv.EXT.SpecConstantCompositeReplicate @scc_splat_vector_of_f32 (@sc_f32_1) : vector<3 x f32>
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, ReplicatedCompositesEXT], [SPV_EXT_replicated_composites]> {
    spirv.SpecConstant @sc_i32_1 = 1 : i32
    spirv.EXT.SpecConstantCompositeReplicate @scc_splat_array_of_i32 (@sc_i32_1) : !spirv.array<3 x i32>
    spirv.EXT.SpecConstantCompositeReplicate @scc_splat_struct_of_i32 (@sc_i32_1) : !spirv.struct<(i32, i32, i32)>
    spirv.EXT.SpecConstantCompositeReplicate @scc_splat_vector_of_i32 (@sc_i32_1) : vector<3xi32>
    spirv.SpecConstant @sc_f32_1 = 1.000000e+00 : f32
    spirv.EXT.SpecConstantCompositeReplicate @scc_splat_array_of_f32 (@sc_f32_1) : !spirv.array<3 x f32>
    spirv.EXT.SpecConstantCompositeReplicate @scc_splat_struct_of_f32 (@sc_f32_1) : !spirv.struct<(f32, f32, f32)>
    spirv.EXT.SpecConstantCompositeReplicate @scc_splat_vector_of_f32 (@sc_f32_1) : vector<3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage, ReplicatedCompositesEXT], [SPV_EXT_replicated_composites]>}> ({
    "spirv.SpecConstant"() <{default_value = 1 : i32, sym_name = "sc_i32_1"}> : () -> ()
    "spirv.EXT.SpecConstantCompositeReplicate"() <{constituent = @sc_i32_1, sym_name = "scc_splat_array_of_i32", type = !spirv.array<3 x i32>}> : () -> ()
    "spirv.EXT.SpecConstantCompositeReplicate"() <{constituent = @sc_i32_1, sym_name = "scc_splat_struct_of_i32", type = !spirv.struct<(i32, i32, i32)>}> : () -> ()
    "spirv.EXT.SpecConstantCompositeReplicate"() <{constituent = @sc_i32_1, sym_name = "scc_splat_vector_of_i32", type = vector<3xi32>}> : () -> ()
    "spirv.SpecConstant"() <{default_value = 1.000000e+00 : f32, sym_name = "sc_f32_1"}> : () -> ()
    "spirv.EXT.SpecConstantCompositeReplicate"() <{constituent = @sc_f32_1, sym_name = "scc_splat_array_of_f32", type = !spirv.array<3 x f32>}> : () -> ()
    "spirv.EXT.SpecConstantCompositeReplicate"() <{constituent = @sc_f32_1, sym_name = "scc_splat_struct_of_f32", type = !spirv.struct<(f32, f32, f32)>}> : () -> ()
    "spirv.EXT.SpecConstantCompositeReplicate"() <{constituent = @sc_f32_1, sym_name = "scc_splat_vector_of_f32", type = vector<3xf32>}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_109 {
            input: r#"func.func @atanh(%arg0 : f32) -> () {
  %2 = spirv.CL.atanh %arg0 : f32
  return
}
"#,
            custom: r#"module {
  func.func @atanh(%arg0: f32) {
    %0 = spirv.CL.atanh %arg0 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "atanh"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.CL.atanh"(%arg0) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_110 {
            input: r#"func.func @asinh(%arg0 : f32) -> () {
  %2 = spirv.CL.asinh %arg0 : f32
  return
}
"#,
            custom: r#"module {
  func.func @asinh(%arg0: f32) {
    %0 = spirv.CL.asinh %arg0 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "asinh"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.CL.asinh"(%arg0) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_111 {
            input: r#"func.func @acosh(%arg0 : f32) -> () {
  %2 = spirv.CL.acosh %arg0 : f32
  return
}
"#,
            custom: r#"module {
  func.func @acosh(%arg0: f32) {
    %0 = spirv.CL.acosh %arg0 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "acosh"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.CL.acosh"(%arg0) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_112 {
            input: r#"func.func @group_non_uniform_rotate_khr(%val: f32, %delta: i32) -> f32 {
  %four = spirv.Constant 4 : i32
  %0 = spirv.GroupNonUniformRotateKHR <Workgroup> %val, %delta, cluster_size(%four) : f32, i32, i32 -> f32
  return %0: f32
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_rotate_khr(%arg0: f32, %arg1: i32) -> f32 {
    %cst4_i32 = spirv.Constant 4 : i32
    %0 = spirv.GroupNonUniformRotateKHR <Workgroup> %arg0, %arg1, cluster_size(%cst4_i32) : f32, i32, i32 -> f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, i32) -> f32, sym_name = "group_non_uniform_rotate_khr"}> ({
  ^bb0(%arg0: f32, %arg1: i32):
    %0 = "spirv.Constant"() <{value = 4 : i32}> : () -> i32
    %1 = "spirv.GroupNonUniformRotateKHR"(%arg0, %arg1, %0) <{execution_scope = #spirv.scope<Workgroup>}> : (f32, i32, i32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_113 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.GroupNonUniformBallotFindLSB
//===----------------------------------------------------------------------===//

func.func @group_non_uniform_ballot_find_lsb(%value : vector<4xi32>) -> i32 {
  %0 = spirv.GroupNonUniformBallotFindLSB <Subgroup> %value : vector<4xi32>, i32
  return %0: i32
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_ballot_find_lsb(%arg0: vector<4xi32>) -> i32 {
    %0 = spirv.GroupNonUniformBallotFindLSB <Subgroup> %arg0 : vector<4xi32>, i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>) -> i32, sym_name = "group_non_uniform_ballot_find_lsb"}> ({
  ^bb0(%arg0: vector<4xi32>):
    %0 = "spirv.GroupNonUniformBallotFindLSB"(%arg0) <{execution_scope = #spirv.scope<Subgroup>}> : (vector<4xi32>) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_114 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.CL.printf
//===----------------------------------------------------------------------===//
func.func @printf(%fmt : !spirv.ptr<i8, UniformConstant>, %arg1 : i32, %arg2 : i32) -> i32 {
  %0 = spirv.CL.printf %fmt %arg1, %arg2 : !spirv.ptr<i8, UniformConstant>, i32, i32 -> i32
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @printf(%arg0: !spirv.ptr<i8, UniformConstant>, %arg1: i32, %arg2: i32) -> i32 {
    %0 = spirv.CL.printf %arg0 %arg1, %arg2 : !spirv.ptr<i8, UniformConstant>, i32, i32 -> i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<i8, UniformConstant>, i32, i32) -> i32, sym_name = "printf"}> ({
  ^bb0(%arg0: !spirv.ptr<i8, UniformConstant>, %arg1: i32, %arg2: i32):
    %0 = "spirv.CL.printf"(%arg0, %arg1, %arg2) : (!spirv.ptr<i8, UniformConstant>, i32, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_115 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.PtrAccessChain
//===----------------------------------------------------------------------===//

func.func @ptr_access_chain1(%arg0: !spirv.ptr<f32, CrossWorkgroup>, %arg1 : i64) -> () {
  %0 = spirv.PtrAccessChain %arg0[%arg1] : !spirv.ptr<f32, CrossWorkgroup>, i64 -> !spirv.ptr<f32, CrossWorkgroup>
  return
}
"#,
            custom: r#"module {
  func.func @ptr_access_chain1(%arg0: !spirv.ptr<f32, CrossWorkgroup>, %arg1: i64) {
    %0 = spirv.PtrAccessChain %arg0[%arg1] : !spirv.ptr<f32, CrossWorkgroup>, i64 -> !spirv.ptr<f32, CrossWorkgroup>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<f32, CrossWorkgroup>, i64) -> (), sym_name = "ptr_access_chain1"}> ({
  ^bb0(%arg0: !spirv.ptr<f32, CrossWorkgroup>, %arg1: i64):
    %0 = "spirv.PtrAccessChain"(%arg0, %arg1) : (!spirv.ptr<f32, CrossWorkgroup>, i64) -> !spirv.ptr<f32, CrossWorkgroup>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_116 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.InBoundsPtrAccessChain
//===----------------------------------------------------------------------===//

func.func @inbounds_ptr_access_chain1(%arg0: !spirv.ptr<f32, CrossWorkgroup>, %arg1 : i64) -> () {
  %0 = spirv.InBoundsPtrAccessChain %arg0[%arg1] : !spirv.ptr<f32, CrossWorkgroup>, i64 -> !spirv.ptr<f32, CrossWorkgroup>
  return
}
"#,
            custom: r#"module {
  func.func @inbounds_ptr_access_chain1(%arg0: !spirv.ptr<f32, CrossWorkgroup>, %arg1: i64) {
    %0 = spirv.InBoundsPtrAccessChain %arg0[%arg1] : !spirv.ptr<f32, CrossWorkgroup>, i64 -> !spirv.ptr<f32, CrossWorkgroup>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<f32, CrossWorkgroup>, i64) -> (), sym_name = "inbounds_ptr_access_chain1"}> ({
  ^bb0(%arg0: !spirv.ptr<f32, CrossWorkgroup>, %arg1: i64):
    %0 = "spirv.InBoundsPtrAccessChain"(%arg0, %arg1) : (!spirv.ptr<f32, CrossWorkgroup>, i64) -> !spirv.ptr<f32, CrossWorkgroup>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_117 {
            input: r#"func.func @f(%a0: f32) {
  %r = "spirv.GL.FSign"(%a0) : (f32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32) {
    %0 = spirv.GL.FSign %arg0 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.GL.FSign"(%arg0) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_118 {
            input: r#"func.func @f(%a0: i32) {
  %r = "spirv.GL.SSign"(%a0) : (i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    %0 = spirv.GL.SSign %arg0 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.GL.SSign"(%arg0) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify spirv_rule_cover_0 {
            input: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "arg_0", type = !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "arg_1", type = !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "inline_into_selection_region"}> ({
      %1 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      %2 = "spirv.mlir.addressof"() <{variable = @arg_0}> : () -> !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %3 = "spirv.mlir.addressof"() <{variable = @arg_1}> : () -> !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %4 = "spirv.AccessChain"(%2, %1) : (!spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32) -> !spirv.ptr<i32, StorageBuffer>
      %5 = "spirv.Load"(%4) : (!spirv.ptr<i32, StorageBuffer>) -> i32
      %6 = "spirv.SGreaterThan"(%5, %1) : (i32, i32) -> i1
      "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
        "spirv.BranchConditional"(%6)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
      ^bb1:  // pred: ^bb0
        %7 = "spirv.AccessChain"(%3, %1) : (!spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32) -> !spirv.ptr<i32, StorageBuffer>
        "spirv.FunctionCall"(%5, %7) <{callee = @atomic_add}> : (i32, !spirv.ptr<i32, StorageBuffer>) -> ()
        "spirv.Branch"()[^bb2] : () -> ()
      ^bb2:  // 2 preds: ^bb0, ^bb1
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, !spirv.ptr<i32, StorageBuffer>) -> (), sym_name = "atomic_add"}> ({
    ^bb0(%arg0: i32, %arg1: !spirv.ptr<i32, StorageBuffer>):
      %0 = "spirv.AtomicIAdd"(%arg1, %arg0) <{memory_scope = #spirv.scope<Device>, semantics = #spirv.memory_semantics<AcquireRelease>}> : (!spirv.ptr<i32, StorageBuffer>, i32) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @inline_into_selection_region, interface = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<LocalSize>, fn = @inline_into_selection_region, values = [32 : i32, 1 : i32, 1 : i32]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"empty block: expect at least a terminator"#,
        }
        reject_verify spirv_rule_cover_1 {
            input: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "arg_0", type = !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "arg_1", type = !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "inline_into_selection_region"}> ({
      %1 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      %2 = "spirv.mlir.addressof"() <{variable = @arg_0}> : () -> !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %3 = "spirv.mlir.addressof"() <{variable = @arg_1}> : () -> !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %4 = "spirv.AccessChain"(%2, %1) : (!spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32) -> !spirv.ptr<i32, StorageBuffer>
      %5 = "spirv.Load"(%4) : (!spirv.ptr<i32, StorageBuffer>) -> i32
      %6 = "spirv.SGreaterThan"(%5, %1) : (i32, i32) -> i1
      "spirv.mlir.merge"() : () -> ()
      "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
        "spirv.BranchConditional"(%6)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
      ^bb1:  // pred: ^bb0
        %7 = "spirv.AccessChain"(%3, %1) : (!spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32) -> !spirv.ptr<i32, StorageBuffer>
        "spirv.FunctionCall"(%5, %7) <{callee = @atomic_add}> : (i32, !spirv.ptr<i32, StorageBuffer>) -> ()
        "spirv.Branch"()[^bb2] : () -> ()
      ^bb2:  // 2 preds: ^bb0, ^bb1
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, !spirv.ptr<i32, StorageBuffer>) -> (), sym_name = "atomic_add"}> ({
    ^bb0(%arg0: i32, %arg1: !spirv.ptr<i32, StorageBuffer>):
      %0 = "spirv.AtomicIAdd"(%arg1, %arg0) <{memory_scope = #spirv.scope<Device>, semantics = #spirv.memory_semantics<AcquireRelease>}> : (!spirv.ptr<i32, StorageBuffer>, i32) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @inline_into_selection_region, interface = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<LocalSize>, fn = @inline_into_selection_region, values = [32 : i32, 1 : i32, 1 : i32]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'spirv.mlir.merge' op expects parent op to be one of 'spirv.mlir.selection, spirv.mlir.loop'"#,
        }
        reject_verify spirv_rule_cover_2 {
            input: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "arg_0", type = !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "arg_1", type = !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "inline_into_selection_region"}> ({
      %1 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      %2 = "spirv.mlir.addressof"() <{variable = @arg_0}> : () -> !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %3 = "spirv.mlir.addressof"() <{variable = @arg_1}> : () -> !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %4 = "spirv.AccessChain"(%2, %1) : (!spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32) -> !spirv.ptr<i32, StorageBuffer>
      %5 = "spirv.Load"(%4) : (!spirv.ptr<i32, StorageBuffer>) -> i32
      %6 = "spirv.SGreaterThan"(%5, %1) : (i32, i32) -> i1
      "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
        "spirv.BranchConditional"(%6)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
      ^bb1:  // pred: ^bb0
        %7 = "spirv.AccessChain"(%3, %1) : (!spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32) -> !spirv.ptr<i32, StorageBuffer>
        "spirv.FunctionCall"(%5, %7) <{callee = @atomic_add}> : (i32, !spirv.ptr<i32, StorageBuffer>) -> ()
        "spirv.Branch"()[^bb2] : () -> ()
      ^bb2:  // 2 preds: ^bb0, ^bb1
        "spirv.mlir.merge"() : () -> ()
      }) : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, !spirv.ptr<i32, StorageBuffer>) -> (), sym_name = "atomic_add"}> ({
    ^bb0(%arg0: i32, %arg1: !spirv.ptr<i32, StorageBuffer>):
      %0 = "spirv.AtomicIAdd"(%arg1, %arg0) <{memory_scope = #spirv.scope<Device>, semantics = #spirv.memory_semantics<AcquireRelease>}> : (!spirv.ptr<i32, StorageBuffer>, i32) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @inline_into_selection_region, interface = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<LocalSize>, fn = @inline_into_selection_region, values = [32 : i32, 1 : i32, 1 : i32]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has "#,
        }
        reject_verify spirv_rule_cover_3 {
            input: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.3, [Shader, Linkage, GroupNonUniformBallot, GroupNonUniformArithmetic, GroupNonUniformClustered, GroupNonUniformShuffle, GroupNonUniformShuffleRelative, GroupNonUniformVote, GroupNonUniformQuad], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> vector<4xi32>, sym_name = "group_non_uniform_ballot"}> ({
    ^bb0(%arg26: i1):
      %25 = "spirv.GroupNonUniformBallot"(%arg26) <{execution_scope = #spirv.scope<Workgroup>}> : (i1) -> vector<4xi32>
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_non_uniform_broadcast"}> ({
    ^bb0(%arg25: f32):
      %23 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
      %24 = "spirv.GroupNonUniformBroadcast"(%arg25, %23) <{execution_scope = #spirv.scope<Subgroup>}> : (f32, i32) -> f32
      "spirv.ReturnValue"(%24) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_non_uniform_broadcast_first"}> ({
    ^bb0(%arg24: f32):
      %22 = "spirv.GroupNonUniformBroadcastFirst"(%arg24) <{execution_scope = #spirv.scope<Subgroup>}> : (f32) -> f32
      "spirv.ReturnValue"(%22) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> i1, sym_name = "group_non_uniform_elect"}> ({
      %21 = "spirv.GroupNonUniformElect"() <{execution_scope = #spirv.scope<Workgroup>}> : () -> i1
      "spirv.ReturnValue"(%21) : (i1) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_non_uniform_fadd_reduce"}> ({
    ^bb0(%arg23: f32):
      %20 = "spirv.GroupNonUniformFAdd"(%arg23) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (f32) -> f32
      "spirv.ReturnValue"(%20) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_non_uniform_fmax_reduce"}> ({
    ^bb0(%arg22: f32):
      %19 = "spirv.GroupNonUniformFMax"(%arg22) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (f32) -> f32
      "spirv.ReturnValue"(%19) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_non_uniform_fmin_reduce"}> ({
    ^bb0(%arg21: f32):
      %18 = "spirv.GroupNonUniformFMin"(%arg21) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (f32) -> f32
      "spirv.ReturnValue"(%18) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_non_uniform_fmul_reduce"}> ({
    ^bb0(%arg20: f32):
      %17 = "spirv.GroupNonUniformFMul"(%arg20) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (f32) -> f32
      "spirv.ReturnValue"(%17) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_non_uniform_iadd_reduce"}> ({
    ^bb0(%arg19: i32):
      %16 = "spirv.GroupNonUniformIAdd"(%arg19) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%16) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xi32>) -> vector<2xi32>, sym_name = "group_non_uniform_iadd_clustered_reduce"}> ({
    ^bb0(%arg18: vector<2xi32>):
      %14 = "spirv.Constant"() <{value = 4 : i32}> : () -> i32
      %15 = "spirv.GroupNonUniformIAdd"(%arg18, %14) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<ClusteredReduce>}> : (vector<2xi32>, i32) -> vector<2xi32>
      "spirv.ReturnValue"(%15) : (vector<2xi32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_non_uniform_imul_reduce"}> ({
    ^bb0(%arg17: i32):
      %13 = "spirv.GroupNonUniformIMul"(%arg17) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%13) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_non_uniform_smax_reduce"}> ({
    ^bb0(%arg16: i32):
      %12 = "spirv.GroupNonUniformSMax"(%arg16) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%12) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_non_uniform_smin_reduce"}> ({
    ^bb0(%arg15: i32):
      %11 = "spirv.GroupNonUniformSMin"(%arg15) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%11) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_non_uniform_umax_reduce"}> ({
    ^bb0(%arg14: i32):
      %10 = "spirv.GroupNonUniformUMax"(%arg14) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%10) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "group_non_uniform_umin_reduce"}> ({
    ^bb0(%arg13: i32):
      %9 = "spirv.GroupNonUniformUMin"(%arg13) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
      "spirv.ReturnValue"(%9) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, i32) -> f32, sym_name = "group_non_uniform_shuffle"}> ({
    ^bb0(%arg11: f32, %arg12: i32):
      %8 = "spirv.GroupNonUniformShuffle"(%arg11, %arg12) <{execution_scope = #spirv.scope<Subgroup>}> : (f32, i32) -> f32
      "spirv.ReturnValue"(%8) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, i32) -> f32, sym_name = "group_non_uniform_shuffle_up"}> ({
    ^bb0(%arg9: f32, %arg10: i32):
      %7 = "spirv.GroupNonUniformShuffleUp"(%arg9, %arg10) <{execution_scope = #spirv.scope<Subgroup>}> : (f32, i32) -> f32
      "spirv.ReturnValue"(%7) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, i32) -> f32, sym_name = "group_non_uniform_shuffle_down"}> ({
    ^bb0(%arg7: f32, %arg8: i32):
      %6 = "spirv.GroupNonUniformShuffleDown"(%arg7, %arg8) <{execution_scope = #spirv.scope<Subgroup>}> : (f32, i32) -> f32
      "spirv.ReturnValue"(%6) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, i32) -> f32, sym_name = "group_non_uniform_shuffle_xor"}> ({
    ^bb0(%arg5: f32, %arg6: i32):
      %5 = "spirv.GroupNonUniformShuffleXor"(%arg5, %arg6) <{execution_scope = #spirv.scope<Subgroup>}> : (f32, i32) -> f32
      "spirv.ReturnValue"(%5) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> i1, sym_name = "group_non_uniform_all"}> ({
    ^bb0(%arg4: i1):
      %4 = "spirv.GroupNonUniformAll"(%arg4) <{execution_scope = #spirv.scope<Subgroup>}> : (i1) -> i1
      "spirv.ReturnValue"(%4) : (i1) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> i1, sym_name = "group_non_uniform_any"}> ({
    ^bb0(%arg3: i1):
      %3 = "spirv.GroupNonUniformAny"(%arg3) <{execution_scope = #spirv.scope<Subgroup>}> : (i1) -> i1
      "spirv.ReturnValue"(%3) : (i1) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>) -> i1, sym_name = "group_non_uniform_all_equal"}> ({
    ^bb0(%arg2: vector<4xi32>):
      %2 = "spirv.GroupNonUniformAllEqual"(%arg2) <{execution_scope = #spirv.scope<Subgroup>}> : (vector<4xi32>) -> i1
      "spirv.ReturnValue"(%2) : (i1) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>) -> vector<4xf32>, sym_name = "group_non_uniform_quad_swap_vec"}> ({
    ^bb0(%arg1: vector<4xf32>):
      %1 = "spirv.GroupNonUniformQuadSwap"(%arg1) <{direction = #spirv.quad_swap_direction<Vertical>, execution_scope = #spirv.scope<Subgroup>}> : (vector<4xf32>) -> vector<4xf32>
      "spirv.ReturnValue"(%1) : (vector<4xf32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "group_non_uniform_quad_swap_scalar"}> ({
    ^bb0(%arg0: f32):
      %0 = "spirv.GroupNonUniformQuadSwap"(%arg0) <{direction = #spirv.quad_swap_direction<Horizontal>, execution_scope = #spirv.scope<Subgroup>}> : (f32) -> f32
      "spirv.ReturnValue"(%0) : (f32) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has %0 = "spirv.GroupNonUniformBallot"(%arg0) <{execution_scope = #spirv.scope<Workgroup>}> : (i1) -> vector<4xi32>"#,
        }
        reject_verify spirv_rule_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "iadd"}> ({
  ^bb0(%arg34: i32):
    %22 = "spirv.IAdd"(%arg34, %arg34) : (i32, i32) -> i32
    "func.return"(%22) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!spirv.ptr<i32, Workgroup>, i32, i32) -> i32, sym_name = "atomic_compare_exchange_weak"}> ({
  ^bb0(%arg31: !spirv.ptr<i32, Workgroup>, %arg32: i32, %arg33: i32):
    %21 = "spirv.AtomicCompareExchangeWeak"(%arg31, %arg32, %arg33) <{equal_semantics = #spirv.memory_semantics<Release>, memory_scope = #spirv.scope<Workgroup>, unequal_semantics = #spirv.memory_semantics<Acquire>}> : (!spirv.ptr<i32, Workgroup>, i32, i32) -> i32
    "func.return"(%21) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1) -> vector<4xi32>, sym_name = "subgroup_ballot"}> ({
  ^bb0(%arg30: i1):
    %20 = "spirv.GroupNonUniformBallot"(%arg30) <{execution_scope = #spirv.scope<Workgroup>}> : (i1) -> vector<4xi32>
    "func.return"(%20) : (vector<4xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "module_logical_glsl450"}> ({
    "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    ^bb0:
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "module_physical_storage_buffer64_vulkan"}> ({
    "spirv.module"() <{addressing_model = #spirv.addressing_model<PhysicalStorageBuffer64>, memory_model = #spirv.memory_model<Vulkan>}> ({
    ^bb0:
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "sdot_scalar_i32_i32"}> ({
  ^bb0(%arg29: i32):
    %19 = "spirv.SDot"(%arg29, %arg29) <{format = #spirv.packed_vector_format<PackedVectorFormat4x8Bit>}> : (i32, i32) -> i32
    "func.return"(%19) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>) -> i64, sym_name = "sdot_vector_4xi8_i64"}> ({
  ^bb0(%arg28: vector<4xi8>):
    %18 = "spirv.SDot"(%arg28, %arg28) : (vector<4xi8>, vector<4xi8>) -> i64
    "func.return"(%18) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi16>) -> i64, sym_name = "sdot_vector_4xi16_i64"}> ({
  ^bb0(%arg27: vector<4xi16>):
    %17 = "spirv.SDot"(%arg27, %arg27) : (vector<4xi16>, vector<4xi16>) -> i64
    "func.return"(%17) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "sudot_scalar_i32_i32"}> ({
  ^bb0(%arg26: i32):
    %16 = "spirv.SUDot"(%arg26, %arg26) <{format = #spirv.packed_vector_format<PackedVectorFormat4x8Bit>}> : (i32, i32) -> i32
    "func.return"(%16) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>) -> i64, sym_name = "sudot_vector_4xi8_i64"}> ({
  ^bb0(%arg25: vector<4xi8>):
    %15 = "spirv.SUDot"(%arg25, %arg25) : (vector<4xi8>, vector<4xi8>) -> i64
    "func.return"(%15) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi16>) -> i64, sym_name = "sudot_vector_4xi16_i64"}> ({
  ^bb0(%arg24: vector<4xi16>):
    %14 = "spirv.SUDot"(%arg24, %arg24) : (vector<4xi16>, vector<4xi16>) -> i64
    "func.return"(%14) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "udot_scalar_i32_i32"}> ({
  ^bb0(%arg23: i32):
    %13 = "spirv.UDot"(%arg23, %arg23) <{format = #spirv.packed_vector_format<PackedVectorFormat4x8Bit>}> : (i32, i32) -> i32
    "func.return"(%13) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>) -> i64, sym_name = "udot_vector_4xi8_i64"}> ({
  ^bb0(%arg22: vector<4xi8>):
    %12 = "spirv.UDot"(%arg22, %arg22) : (vector<4xi8>, vector<4xi8>) -> i64
    "func.return"(%12) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi16>) -> i64, sym_name = "udot_vector_4xi16_i64"}> ({
  ^bb0(%arg21: vector<4xi16>):
    %11 = "spirv.UDot"(%arg21, %arg21) : (vector<4xi16>, vector<4xi16>) -> i64
    "func.return"(%11) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "sdot_acc_sat_scalar_i32_i32"}> ({
  ^bb0(%arg20: i32):
    %10 = "spirv.SDotAccSat"(%arg20, %arg20, %arg20) <{format = #spirv.packed_vector_format<PackedVectorFormat4x8Bit>}> : (i32, i32, i32) -> i32
    "func.return"(%10) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>, i64) -> i64, sym_name = "sdot_acc_sat_vector_4xi8_i64"}> ({
  ^bb0(%arg18: vector<4xi8>, %arg19: i64):
    %9 = "spirv.SDotAccSat"(%arg18, %arg18, %arg19) : (vector<4xi8>, vector<4xi8>, i64) -> i64
    "func.return"(%9) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi16>, i64) -> i64, sym_name = "sdot_acc_sat_vector_4xi16_i64"}> ({
  ^bb0(%arg16: vector<4xi16>, %arg17: i64):
    %8 = "spirv.SDotAccSat"(%arg16, %arg16, %arg17) : (vector<4xi16>, vector<4xi16>, i64) -> i64
    "func.return"(%8) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "sudot_acc_sat_scalar_i32_i32"}> ({
  ^bb0(%arg15: i32):
    %7 = "spirv.SUDotAccSat"(%arg15, %arg15, %arg15) <{format = #spirv.packed_vector_format<PackedVectorFormat4x8Bit>}> : (i32, i32, i32) -> i32
    "func.return"(%7) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>, i64) -> i64, sym_name = "sudot_acc_sat_vector_4xi8_i64"}> ({
  ^bb0(%arg13: vector<4xi8>, %arg14: i64):
    %6 = "spirv.SUDotAccSat"(%arg13, %arg13, %arg14) : (vector<4xi8>, vector<4xi8>, i64) -> i64
    "func.return"(%6) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi16>, i64) -> i64, sym_name = "sudot_acc_sat_vector_4xi16_i64"}> ({
  ^bb0(%arg11: vector<4xi16>, %arg12: i64):
    %5 = "spirv.SUDotAccSat"(%arg11, %arg11, %arg12) : (vector<4xi16>, vector<4xi16>, i64) -> i64
    "func.return"(%5) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "udot_acc_sat_scalar_i32_i32"}> ({
  ^bb0(%arg10: i32):
    %4 = "spirv.UDotAccSat"(%arg10, %arg10, %arg10) <{format = #spirv.packed_vector_format<PackedVectorFormat4x8Bit>}> : (i32, i32, i32) -> i32
    "func.return"(%4) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>, i64) -> i64, sym_name = "udot_acc_sat_vector_4xi8_i64"}> ({
  ^bb0(%arg8: vector<4xi8>, %arg9: i64):
    %3 = "spirv.UDotAccSat"(%arg8, %arg8, %arg9) : (vector<4xi8>, vector<4xi8>, i64) -> i64
    "func.return"(%3) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi16>, i64) -> i64, sym_name = "udot_acc_sat_vector_4xi16_i64"}> ({
  ^bb0(%arg6: vector<4xi16>, %arg7: i64):
    %2 = "spirv.UDotAccSat"(%arg6, %arg6, %arg7) : (vector<4xi16>, vector<4xi16>, i64) -> i64
    "func.return"(%2) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xbf16>, vector<4xbf16>) -> bf16, sym_name = "dot_vector_4xbf16_bf16"}> ({
  ^bb0(%arg4: vector<4xbf16>, %arg5: vector<4xbf16>):
    %1 = "spirv.Dot"(%arg4, %arg4) : (vector<4xbf16>, vector<4xbf16>) -> bf16
    "func.return"(%1) : (bf16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "emit_vertex"}> ({
    "spirv.EmitVertex"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "end_primitive"}> ({
    "spirv.EndPrimitive"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "emit_mesh_tasks"}> ({
  ^bb0(%arg3: i32):
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "set_mesh_outputs"}> ({
  ^bb0(%arg1: i32, %arg2: i32):
    "spirv.EXT.SetMeshOutputs"(%arg1, %arg2) : (i32, i32) -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "constant_composite_replicate"}> ({
    %0 = "spirv.EXT.ConstantCompositeReplicate"() <{value = 1 : i32}> : () -> vector<2xi32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x16x16x16xi8>) -> !spirv.arm.tensor<1x16x16x16xi8>, sym_name = "graph_arm"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<1x16x16x16xi8>):
    "spirv.ARM.GraphOutputs"(%arg0) : (!spirv.arm.tensor<1x16x16x16xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"empty block: expect at least a terminator"#,
        }
        reject_verify spirv_rule_cover_5 {
            input: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.SpecConstant"() <{default_value = 1 : i32, sym_name = "sc_i32_1"}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> i32, sym_name = "use_composite"}> ({
      %0 = "spirv.mlir.referenceof"() <{spec_const = @sc_i32_1}> : () -> i32
      %1 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      "spirv.mlir.yield"(%5) : (i32) -> ()
      %2 = "spirv.SpecConstantOperation"() ({
        %5 = "spirv.ISub"(%0, %1) : (i32, i32) -> i32
      }) : () -> i32
      %3 = "spirv.SpecConstantOperation"() ({
        %4 = "spirv.IMul"(%2, %2) : (i32, i32) -> i32
        "spirv.mlir.yield"(%4) : (i32) -> ()
      }) : () -> i32
      "spirv.ReturnValue"(%3) : (i32) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'spirv.mlir.yield' op expects parent op 'spirv.SpecConstantOperation'"#,
        }
        reject_verify spirv_rule_cover_6 {
            input: r#""builtin.module"() ({
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "arg_0", type = !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "arg_1", type = !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "inline_into_selection_region"}> ({
      %1 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      %2 = "spirv.mlir.addressof"() <{variable = @arg_0}> : () -> !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %3 = "spirv.mlir.addressof"() <{variable = @arg_1}> : () -> !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %4 = "spirv.AccessChain"(%2, %1) : (!spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32) -> !spirv.ptr<i32, StorageBuffer>
      %5 = "spirv.Load"(%4) : (!spirv.ptr<i32, StorageBuffer>) -> i32
      %6 = "spirv.SGreaterThan"(%5, %1) : (i32, i32) -> i1
      "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
        "spirv.BranchConditional"(%6)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
      ^bb1:  // pred: ^bb0
        %7 = "spirv.AccessChain"(%3, %1) : (!spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32) -> !spirv.ptr<i32, StorageBuffer>
        "spirv.FunctionCall"(%5, %7) <{callee = @atomic_add}> : (i32, !spirv.ptr<i32, StorageBuffer>) -> ()
        "spirv.Branch"()[^bb2] : () -> ()
      ^bb2:  // 2 preds: ^bb0, ^bb1
        "spirv.mlir.merge"() : () -> ()
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, !spirv.ptr<i32, StorageBuffer>) -> (), sym_name = "atomic_add"}> ({
    ^bb0(%arg0: i32, %arg1: !spirv.ptr<i32, StorageBuffer>):
      %0 = "spirv.AtomicIAdd"(%arg1, %arg0) <{memory_scope = #spirv.scope<Device>, semantics = #spirv.memory_semantics<AcquireRelease>}> : (!spirv.ptr<i32, StorageBuffer>, i32) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @inline_into_selection_region, interface = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<LocalSize>, fn = @inline_into_selection_region, values = [32 : i32, 1 : i32, 1 : i32]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify spirv_rule_cover_7 {
            input: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "arg_0", type = !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "arg_1", type = !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>}> : () -> ()
    %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "inline_into_selection_region"}> ({
      %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %1 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      %2 = "spirv.mlir.addressof"() <{variable = @arg_0}> : () -> !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %3 = "spirv.mlir.addressof"() <{variable = @arg_1}> : () -> !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %4 = "spirv.AccessChain"(%2, %1) : (!spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32) -> !spirv.ptr<i32, StorageBuffer>
      %5 = "spirv.Load"(%4) : (!spirv.ptr<i32, StorageBuffer>) -> i32
      %6 = "spirv.SGreaterThan"(%5, %1) : (i32, i32) -> i1
      "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
        "spirv.BranchConditional"(%6)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
      ^bb1:  // pred: ^bb0
        %7 = "spirv.AccessChain"(%3, %1) : (!spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32) -> !spirv.ptr<i32, StorageBuffer>
        "spirv.FunctionCall"(%5, %7) <{callee = @atomic_add}> : (i32, !spirv.ptr<i32, StorageBuffer>) -> ()
        "spirv.Branch"()[^bb2] : () -> ()
      ^bb2:  // 2 preds: ^bb0, ^bb1
        "spirv.mlir.merge"() : () -> ()
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, !spirv.ptr<i32, StorageBuffer>) -> (), sym_name = "atomic_add"}> ({
    ^bb0(%arg0: i32, %arg1: !spirv.ptr<i32, StorageBuffer>):
      %0 = "spirv.AtomicIAdd"(%arg1, %arg0) <{memory_scope = #spirv.scope<Device>, semantics = #spirv.memory_semantics<AcquireRelease>}> : (!spirv.ptr<i32, StorageBuffer>, i32) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @inline_into_selection_region, interface = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<LocalSize>, fn = @inline_into_selection_region, values = [32 : i32, 1 : i32, 1 : i32]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        accept spirv_types_cover_0 {
            input: r#"// Equivalent to:
//   struct a { struct b *bPtr; };
//   struct b { struct a *aPtr; };
func.func private @id_struct_recursive(!spirv.struct<a9, (!spirv.ptr<!spirv.struct<b9, (!spirv.ptr<!spirv.struct<a9>, Uniform>)>, Uniform>)>) -> ()
"#,
            custom: r#"module {
  func.func private @id_struct_recursive(!spirv.struct<a9, (!spirv.ptr<!spirv.struct<b9, (!spirv.ptr<!spirv.struct<a9>, Uniform>)>, Uniform>)>)
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.struct<a9, (!spirv.ptr<!spirv.struct<b9, (!spirv.ptr<!spirv.struct<a9>, Uniform>)>, Uniform>)>) -> (), sym_name = "id_struct_recursive", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_types_cover_1 {
            input: r#"// 1D storage image — validates Image1D.
spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, Image1D, Sampled1D], []> {
  spirv.GlobalVariable @img_1d_storage bind(0, 0) :
    !spirv.ptr<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>, UniformConstant>
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, Image1D, Sampled1D], []> {
    spirv.GlobalVariable @img_1d_storage bind(0, 0) : !spirv.ptr<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>, UniformConstant>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage, Image1D, Sampled1D], []>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "img_1d_storage", type = !spirv.ptr<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>, UniformConstant>}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_types_cover_2 {
            input: r#"// ALL-LABEL:   func.func @view_memref_as_rank0(
// ALL-SAME:      %[[OFFSET:.*]]: index,
// ALL-SAME:      %[[MEM:.*]]: memref<2xi8>) {
func.func @view_memref_as_rank0(%offset: index, %mem: memref<2xi8>) {

  // ALL:  builtin.unrealized_conversion_cast %[[OFFSET]] : index to i64
  // ALL:  builtin.unrealized_conversion_cast %[[MEM]] : memref<2xi8> to !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
  // ALL:  llvm.mlir.poison : !llvm.struct<(ptr, ptr, i64)>
  // ALL:  llvm.extractvalue %{{.*}}[0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
  // ALL:  llvm.insertvalue %{{.*}}, %{{.*}}[0] : !llvm.struct<(ptr, ptr, i64)>
  // ALL:  llvm.extractvalue %{{.*}}[1] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
  // ALL:  llvm.getelementptr %{{.*}}[%{{.*}}] : (!llvm.ptr, i64) -> !llvm.ptr, i8
  // ALL:  llvm.insertvalue %{{.*}}, %{{.*}}[1] : !llvm.struct<(ptr, ptr, i64)>
  // ALL:  llvm.mlir.constant(0 : index) : i64
  // ALL:  llvm.insertvalue %{{.*}}, %{{.*}}[2] : !llvm.struct<(ptr, ptr, i64)>
  %memref_view_bf16 = memref.view %mem[%offset][] : memref<2xi8> to memref<bf16>

  return
}
"#,
            custom: r#"module {
  func.func @view_memref_as_rank0(%arg0: index, %arg1: memref<2xi8>) {
    %view = memref.view %arg1[%arg0][] : memref<2xi8> to memref<bf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, memref<2xi8>) -> (), sym_name = "view_memref_as_rank0"}> ({
  ^bb0(%arg0: index, %arg1: memref<2xi8>):
    %0 = "memref.view"(%arg1, %arg0) : (memref<2xi8>, index) -> memref<bf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_types_cover_3 {
            input: r#"spirv.func @runtime_array_vector(!spirv.rtarray< vector<4xf32> >) "None"
"#,
            custom: r#"module {
  spirv.func @runtime_array_vector(!spirv.rtarray<vector<4xf32>>) "None"
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.rtarray<vector<4xf32>>) -> (), sym_name = "runtime_array_vector"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept spirv_dialect_cover_82 {
            input: r#"func.func @subgroup_block_read_intel_vector(%ptr : !spirv.ptr<i32, StorageBuffer>) -> vector<3xi32> {
  %0 = spirv.INTEL.SubgroupBlockRead %ptr : !spirv.ptr<i32, StorageBuffer> -> vector<3xi32>
  return %0: vector<3xi32>
}
"#,
            custom: r#"module {
  func.func @subgroup_block_read_intel_vector(%arg0: !spirv.ptr<i32, StorageBuffer>) -> vector<3xi32> {
    %0 = spirv.INTEL.SubgroupBlockRead %arg0 : !spirv.ptr<i32, StorageBuffer> -> vector<3xi32>
    return %0 : vector<3xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<i32, StorageBuffer>) -> vector<3xi32>, sym_name = "subgroup_block_read_intel_vector"}> ({
  ^bb0(%arg0: !spirv.ptr<i32, StorageBuffer>):
    %0 = "spirv.INTEL.SubgroupBlockRead"(%arg0) : (!spirv.ptr<i32, StorageBuffer>) -> vector<3xi32>
    "func.return"(%0) : (vector<3xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

