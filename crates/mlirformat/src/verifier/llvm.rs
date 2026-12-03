use alloc::string::ToString;

use super::{DialectRules, Invalid, Verifier};
use crate::Attribute;

const CCONVS: &[&str] = &[
    "ccc", "fastcc", "coldcc", "cc_10", "cc_11", "anyregcc", "preserve_mostcc", "preserve_allcc",
    "swiftcc", "cxx_fast_tlscc", "tailcc", "cfguard_checkcc", "swifttailcc", "x86_stdcallcc", "x86_fastcallcc", "arm_apcscc",
    "arm_aapcscc", "arm_aapcs_vfpcc", "msp430_intrcc", "x86_thiscallcc", "ptx_kernelcc", "ptx_devicecc", "spir_funccc", "spir_kernelcc",
    "intel_ocl_bicc", "x86_64_sysvcc", "win64cc", "x86_vectorcallcc", "hhvmcc", "hhvm_ccc", "x86_intrcc", "avr_intrcc",
    "avr_signalcc", "avr_builtincc", "amdgpu_vscc", "amdgpu_gscc", "amdgpu_pscc", "amdgpu_cscc", "amdgpu_kernelcc", "x86_regcallcc",
    "amdgpu_hscc", "msp430_builtincc", "amdgpu_lscc", "amdgpu_escc", "aarch64_vectorcallcc", "aarch64_sve_vectorcallcc", "wasm_emscripten_invokecc", "amdgpu_gfxcc",
    "m68k_intrcc",
];

const LINKAGES: &[&str] = &[
    "external", "available_externally", "linkonce", "linkonce_odr", "weak", "weak_odr", "appending", "internal",
    "private", "extern_weak", "common",
];

pub(super) struct Llvm;

impl DialectRules for Llvm {
    #[inline]
    fn namespace(&self) -> &'static str {
        "llvm"
    }

    fn attr(&self, _v: &Verifier<'_>, a: &Attribute<'_>) -> Result<(), Invalid> {
        let Attribute::Extended { ext, .. } = a else { return Ok(()) };
        let cases = match ext.mnemonic() {
            "cconv" => CCONVS,
            "linkage" => LINKAGES,
            _ => return Ok(()),
        };
        let case = ext.body.as_deref().and_then(|b| b.trim().strip_prefix('<')?.strip_suffix('>')).map(str::trim);
        match case {
            Some(c) if !cases.contains(&c) => Err(Invalid::DialectAttr { attr: a.to_string(), why: alloc::format!("expected one of {cases:?}") }),
            _ => Ok(()),
        }
    }
}
