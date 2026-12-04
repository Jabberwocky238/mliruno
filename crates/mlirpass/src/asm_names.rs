//! The names ODS gives op results, the ones an op that does not implement
//! `OpAsmOpInterface` prints its results by.

use alloc::borrow::Cow;
use alloc::vec::Vec;

use crate::{Body, OpId, ValueId};

const ODS_RESULT_NAMES: &[(&str, &[(&str, bool)])] = &[
    ("arith.addui_extended", &[("sum", false), ("overflow", false)]),
    ("arith.mulsi_extended", &[("low", false), ("high", false)]),
    ("arith.mului_extended", &[("low", false), ("high", false)]),
    ("arm_sve.zip.x2", &[("resultV1", false), ("resultV2", false)]),
    ("arm_sve.zip.x4", &[("resultV1", false), ("resultV2", false), ("resultV3", false), ("resultV4", false)]),
    ("async.execute", &[("token", false), ("bodyResults", true)]),
    ("gpu.alloc", &[("memref", false), ("asyncToken", true)]),
    ("gpu.create_2to4_spmat", &[("spMat", false), ("asyncToken", true)]),
    ("gpu.create_bsr", &[("spmat", false), ("asyncToken", true)]),
    ("gpu.create_coo", &[("spmat", false), ("asyncToken", true)]),
    ("gpu.create_coo_aos", &[("spmat", false), ("asyncToken", true)]),
    ("gpu.create_csc", &[("spmat", false), ("asyncToken", true)]),
    ("gpu.create_csr", &[("spmat", false), ("asyncToken", true)]),
    ("gpu.create_dn_tensor", &[("dnTensor", false), ("asyncToken", true)]),
    ("gpu.rotate", &[("rotateResult", false), ("valid", false)]),
    ("gpu.sddmm_buffer_size", &[("bufferSz", false), ("asyncToken", true)]),
    ("gpu.shuffle", &[("shuffleResult", false), ("valid", false)]),
    ("gpu.spgemm_create_descr", &[("desc", false), ("asyncToken", true)]),
    ("gpu.spgemm_work_estimation_or_compute", &[("bufferSzNew", false), ("asyncToken", true)]),
    ("gpu.spmat_get_size", &[("rows", false), ("cols", false), ("nnz", false), ("asyncToken", true)]),
    ("gpu.spmm_buffer_size", &[("bufferSzs", true), ("asyncToken", true)]),
    ("gpu.spmv_buffer_size", &[("bufferSz", false), ("asyncToken", true)]),
    ("math.sincos", &[("sin", false), ("cos", false)]),
    ("ml_program.global_load_graph", &[("result", false), ("produceToken", false)]),
    ("shape.split_at", &[("head", false), ("tail", false)]),
    ("tosa.cast_to_block_scaled", &[("output_data", false), ("output_scale", false)]),
    ("tosa.fft2d", &[("output_real", false), ("output_imag", false)]),
    ("tosa.rfft2d", &[("output_real", false), ("output_imag", false)]),
    ("vector.deinterleave", &[("res1", false), ("res2", false)]),
    ("vector.scan", &[("dest", false), ("accumulated_value", false)]),
    ("x86.avx512.vp2intersect", &[("k1", false), ("k2", false)]),
];

impl Body<'_> {
    pub fn result_named(&self, op: OpId, name: impl Into<Cow<'static, str>>) -> Vec<(ValueId, Cow<'static, str>)> {
        self[op].results.first().map(|r| (*r, name.into())).into_iter().collect()
    }

    pub fn ods_result_names(&self, op: OpId) -> Vec<(ValueId, Cow<'static, str>)> {
        let Ok(at) = ODS_RESULT_NAMES.binary_search_by(|(n, _)| (*n).cmp(&*self[op].name())) else { return Vec::new() };
        let names = ODS_RESULT_NAMES[at].1;
        let results = &self[op].results;
        let variadic = names.iter().filter(|(_, v)| *v).count();
        let groups: Vec<usize> = self[op].op.parts().results.iter().map(|g| g.len()).collect();
        let sizes: Vec<usize> = if groups.len() == names.len() {
            groups
        } else {
            let each = if variadic == 0 { 0 } else { results.len().saturating_sub(names.len() - variadic) / variadic };
            names.iter().map(|(_, v)| if *v { each } else { 1 }).collect()
        };
        let mut at = 0;
        let mut out = Vec::new();
        for ((name, _), size) in names.iter().zip(sizes) {
            if size > 0 && let Some(r) = results.get(at) {
                out.push((*r, Cow::Borrowed(*name)));
            }
            at += size;
        }
        out
    }
}

/// The `OpAsmOpInterface` methods of an op that names only its results: no block argument or
/// block names, no default dialect. Expands inside the `impl`.
#[macro_export]
macro_rules! asm_result_names_only {
    () => {
        fn get_asm_block_argument_names(&self, _: &$crate::Body<'a>, _: $crate::OpId, _: $crate::RegionId, _: &mut dyn FnMut($crate::ValueId, &str)) {}

        fn get_asm_block_names(&self, _: &$crate::Body<'a>, _: $crate::OpId, _: &mut dyn FnMut($crate::BlockId, &str)) {}

        fn get_default_dialect(&self, _: &$crate::Body<'a>, _: $crate::OpId) -> alloc::string::String {
            alloc::string::String::new()
        }
    };
}

/// Implements `OpAsmOpInterface` for op structs that name their first result a fixed `name`
macro_rules! fixed_result_name {
    ($($op:ident => $name:literal),+ $(,)?) => {$(
        impl<'a> mlirformat::interfaces::op_asm_interface::OpAsmOpInterface<'a, $crate::BodyCx> for $op<'a> {
            fn get_asm_result_names(&self, b: &$crate::Body<'a>, op: $crate::OpId, set_name_fn: &mut dyn FnMut($crate::ValueId, &str)) {
                if let Some(r) = b[op].results.first() {
                    set_name_fn(*r, $name);
                }
            }

            $crate::asm_result_names_only!();
        }
    )+};
}
pub(crate) use fixed_result_name;
