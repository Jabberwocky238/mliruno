use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::{Invalid, VerifyCx};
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

pub(crate) struct Llvm;

impl Llvm {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// The word of a `#llvm.linkage<..>` property (`None`: none)
    pub(super) fn linkage(op: &Operation<'_>) -> Option<String> {
        let text = crate::op::prop(op, "linkage")?.to_string();
        let inner = text.rsplit_once('<').map_or(text.as_str(), |(_, r)| r);
        Some(String::from(inner.trim_end_matches('>').trim()))
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// Whether an op's region 0 has no block (`None`: not known)
    pub(super) fn empty_body(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Option<bool> {
        match op.regions.first() {
            None => Some(true),
            Some(r) => Some(v.ir()?.blocks(*r).is_empty()),
        }
    }

    /// A `!llvm.func<R (P, ..)>`: its result type and its parameters (`...` for varargs)
    pub(super) fn func_type(t: &str) -> Option<(String, Vec<String>)> {
        let body = t.trim().strip_prefix("!llvm.func<")?.strip_suffix('>')?;
        let (mut depth, mut open) = (0i32, None);
        for (i, c) in body.char_indices() {
            match c {
                '(' if depth == 0 => {
                    open = Some(i);
                    break;
                }
                '<' | '[' | '{' | '(' => depth += 1,
                '>' | ']' | '}' | ')' => depth -= 1,
                _ => {}
            }
        }
        let open = open?;
        let params = body[open + 1..].trim_end().strip_suffix(')')?;
        let (mut out, mut depth, mut start) = (Vec::new(), 0i32, 0);
        for (i, c) in params.char_indices() {
            match c {
                '<' | '(' | '[' | '{' => depth += 1,
                '>' | ')' | ']' | '}' => depth -= 1,
                ',' if depth == 0 => {
                    out.push(String::from(params[start..i].trim()));
                    start = i + 1;
                }
                _ => {}
            }
        }
        if !params.trim().is_empty() {
            out.push(String::from(params[start..].trim()));
        }
        Some((String::from(body[..open].trim()), out))
    }


}


impl crate::VerifyDialect for super::LlvmDialect<'_> {
    fn verify_attr<'a, O: crate::Registry<'a>>(_v: &crate::VerifyCx<'_, 'a, O>, a: &Attribute<'_>) -> Result<(), Invalid> {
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
