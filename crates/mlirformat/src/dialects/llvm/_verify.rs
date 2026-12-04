use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::{DialectRules, Invalid, Operation, VerifyCx};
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
    /// The word of a `#llvm.linkage<..>` property (`None`: none)
    fn linkage(op: &Operation<'_>) -> Option<String> {
        let text = crate::op::prop(op, "linkage")?.to_string();
        let inner = text.rsplit_once('<').map_or(text.as_str(), |(_, r)| r);
        Some(String::from(inner.trim_end_matches('>').trim()))
    }

    /// Whether an op's region 0 has no block (`None`: not known)
    fn empty_body(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Option<bool> {
        match op.regions.first() {
            None => Some(true),
            Some(r) => Some(v.ir()?.blocks(*r).is_empty()),
        }
    }

    /// A `!llvm.func<R (P, ..)>`: its result type and its parameters (`...` for varargs)
    fn func_type(t: &str) -> Option<(String, Vec<String>)> {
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

    fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        match &*op.name {
            "llvm.func" => {
                let linkage = Self::linkage(op);
                if linkage.as_deref() == Some("common") {
                    return Err("functions cannot have 'common' linkage".into());
                }
                if Self::empty_body(v, op) == Some(true) && !matches!(linkage.as_deref(), None | Some("external" | "extern_weak")) {
                    return Err("external functions must have 'external' or 'extern_weak' linkage".into());
                }
            }
            "llvm.call" => {
                let Some(Attribute::SymbolRef(callee)) = crate::op::prop(op, "callee") else {
                    if op.operands.is_empty() {
                        return Err("must have either a `callee` attribute or at least an operand".into());
                    }
                    return Ok(());
                };
                if callee.len() != 1 || v.ir().is_none() {
                    return Ok(());
                }
                let name = callee[0].trim_matches('"');
                let Some(f) = v.nearest_symbol(name) else {
                    return Err(format!("'{name}' does not reference a symbol in the current scope"));
                };
                if f.name != "llvm.func" {
                    return Ok(());
                }
                let Some(Attribute::Type(ft)) = crate::op::prop(f, "function_type") else { return Ok(()) };
                let Some((ret, params)) = Self::func_type(&ft.to_string()) else { return Ok(()) };
                if params.iter().any(|p| p == "...") || op.ty.inputs.len() != op.operands.len() {
                    return Ok(());
                }
                let void = ret == "void" || ret == "!llvm.void";
                if op.results.is_empty() && !void {
                    return Err("expected function call to produce a value".into());
                }
                if !op.results.is_empty() && void {
                    return Err("calling function with void result must not produce values".into());
                }
            }
            "llvm.mlir.addressof" => {
                let Some(Attribute::SymbolRef(r)) = crate::op::prop(op, "global_name") else { return Ok(()) };
                if r.len() != 1 || v.ir().is_none() {
                    return Ok(());
                }
                let found = v.nearest_symbol(r[0].trim_matches('"')).filter(|g| matches!(&*g.name, "llvm.mlir.global" | "llvm.mlir.alias" | "llvm.func" | "llvm.mlir.ifunc"));
                let Some(g) = found else {
                    return Err("must reference a global defined by 'llvm.mlir.global', 'llvm.mlir.alias' or 'llvm.func' or 'llvm.mlir.ifunc'".into());
                };
                if matches!(&*g.name, "llvm.mlir.global" | "llvm.mlir.alias")
                    && let Some(t) = op.ty.results.first()
                {
                    let space = |text: &str| text.trim().strip_prefix("!llvm.ptr").map(|r| r.trim().trim_start_matches('<').trim_end_matches('>').trim().parse::<i64>().unwrap_or(0));
                    let want = match crate::op::prop(g, "addr_space") {
                        Some(Attribute::Int { lit, .. }) => lit.trim().parse::<i64>().unwrap_or(0),
                        _ => 0,
                    };
                    if let Some(got) = space(&t.to_string())
                        && got != want
                    {
                        return Err("pointer address space must match address space of the referenced global or alias".into());
                    }
                }
            }
            "llvm.mlir.global" => {
                if let Some(p) = v.parents().last()
                    && !v.opt().traits(&p.name).is_some_and(|t| t.set.symbol_table)
                {
                    return Err("symbol's parent must have the SymbolTable trait".into());
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl DialectRules for Llvm {
    #[inline]
    fn namespace(&self) -> &str {
        "llvm"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}

impl crate::VerifyDialect for super::LlvmDialect {
    fn verify_attr(&self, _v: &VerifyCx<'_, '_>, a: &Attribute<'_>) -> Result<(), Invalid> {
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
