//! `nvvm-attach-target`, `xevm-attach-target` and `spirv-attach-target` (upstream
//! `GpuNVVMAttachTarget`, `GpuXeVMAttachTarget`, `GpuSPIRVAttachTarget`): an `#nvvm.target` /
//! `#xevm.target` / `#spirv.target_env` of the options added to the `targets` of each
//! `gpu.module` directly in the op's regions whose name matches option `module`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Error, OpId, SSA};
use mlirformat::gpu;
use moremath::Executor;

use crate::pass::{Options, Pass};

/// The pattern of option `module`: `^`, `$`, `.`, `*`, `+` and `?` (what upstream's names use)
struct Pattern<'p>(&'p [u8]);

impl Pattern<'_> {
    fn search(&self, s: &str) -> bool {
        let s = s.as_bytes();
        if let Some(p) = self.0.strip_prefix(b"^") {
            return Pattern(p).here(s);
        }
        (0..=s.len()).any(|i| self.here(&s[i..]))
    }

    fn here(&self, s: &[u8]) -> bool {
        let p = self.0;
        let Some(&c) = p.first() else { return true };
        if c == b'$' && p.len() == 1 {
            return s.is_empty();
        }
        let one = |x: Option<&u8>| x.is_some_and(|x| c == b'.' || *x == c);
        match p.get(1) {
            Some(b'*') => (0..=s.len()).take_while(|n| *n == 0 || one(s.get(n - 1))).any(|n| s[..n].iter().all(|x| one(Some(x))) && Pattern(&p[2..]).here(&s[n..])),
            Some(b'+') => one(s.first()) && Pattern(&[&[c, b'*'][..], &p[2..]].concat()).here(&s[1..]),
            Some(b'?') => (one(s.first()) && Pattern(&p[2..]).here(&s[1..])) || Pattern(&p[2..]).here(s),
            _ => one(s.first()) && Pattern(&p[1..]).here(&s[1..]),
        }
    }
}

/// `s` as a string literal
fn quoted(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// A dictionary key: bare when an identifier
fn key(s: &str) -> String {
    let bare = s.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '$');
    if bare { String::from(s) } else { quoted(s) }
}

/// A unit option: given bare or `true` / `1`
fn unit(options: &Options<'_>, k: &str) -> Result<bool, Error> {
    match options.get(k) {
        Some("") => Ok(true),
        _ => options.flag(k, false),
    }
}

/// `TargetOptions::tokenizeCmdOptions`: unquoted, split as a GNU command line
fn tokenize(options: &str) -> Vec<String> {
    let mut s = options;
    for q in ['"', '\''] {
        if s.len() >= 2 && s.starts_with(q) && s.ends_with(q) {
            s = &s[1..s.len() - 1];
        }
    }
    let mut out = Vec::new();
    let mut word = String::new();
    let mut started = false;
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(n) = chars.next() {
                    word.push(n);
                }
                started = true;
            }
            '"' | '\'' => {
                started = true;
                while let Some(n) = chars.next() {
                    if n == c {
                        break;
                    }
                    if n == '\\' && c == '"' {
                        if let Some(e) = chars.next() {
                            word.push(e);
                        }
                        continue;
                    }
                    word.push(n);
                }
            }
            c if c.is_whitespace() => {
                if started {
                    out.push(core::mem::take(&mut word));
                    started = false;
                }
            }
            c => {
                word.push(c);
                started = true;
            }
        }
    }
    if started {
        out.push(word);
    }
    out
}

fn nvvm_target(options: &Options<'_>) -> Result<Attribute<'static>, Error> {
    let opt_level: i64 = options.value("O", 2)?;
    let triple = options.get("triple").unwrap_or("nvptx64-nvidia-cuda");
    let chip = options.get("chip").unwrap_or("sm_75");
    let features = options.get("features").unwrap_or("");
    let libs = options.list("l");
    let mut params = Vec::new();
    if opt_level != 2 {
        params.push(format!("O = {opt_level}"));
    }
    if triple != "nvptx64-nvidia-cuda" {
        params.push(format!("triple = {}", quoted(triple)));
    }
    if chip != "sm_75" {
        params.push(format!("chip = {}", quoted(chip)));
    }
    if !features.is_empty() {
        params.push(format!("features = {}", quoted(features)));
    }
    // `getFlags`: a dictionary (sorted by key) of the unit flags and the ptxas options
    let mut flags: Vec<(&str, Option<String>)> = Vec::new();
    for name in ["fast", "ftz", "collect-compiler-diagnostics"] {
        if unit(options, name)? {
            flags.push((name, None));
        }
    }
    let cmd = tokenize(options.get("ptxas-cmd-options").unwrap_or(""));
    if !cmd.is_empty() {
        let list: Vec<String> = cmd.iter().map(|o| quoted(o)).collect();
        flags.push(("ptxas-cmd-options", Some(format!("[{}]", list.join(", ")))));
    }
    if !flags.is_empty() {
        flags.sort_by(|a, b| a.0.cmp(b.0));
        let entries: Vec<String> = flags
            .iter()
            .map(|(k, v)| match v {
                Some(v) => format!("{} = {v}", key(k)),
                None => key(k),
            })
            .collect();
        params.push(format!("flags = {{{}}}", entries.join(", ")));
    }
    if !libs.is_empty() {
        params.push(format!("link = [{}]", libs.iter().map(|l| quoted(l)).collect::<Vec<_>>().join(", ")));
    }
    if !options.flag("verify-target-arch", true)? {
        params.push(String::from("verifyTarget = false"));
    }
    let body = if params.is_empty() { String::new() } else { format!("<{}>", params.join(", ")) };
    Ok(Attribute::dialect("nvvm.target", &body))
}

fn xevm_target(options: &Options<'_>) -> Result<Attribute<'static>, Error> {
    let opt_level: i64 = options.value("O", 2)?;
    let triple = options.get("triple").unwrap_or("spirv64-unknown-unknown");
    let chip = options.get("chip").unwrap_or("bmg");
    let libs = options.list("l");
    let mut params = Vec::new();
    if opt_level != 2 {
        params.push(format!("O = {opt_level}"));
    }
    if triple != "spirv64-unknown-unknown" {
        params.push(format!("triple = {}", quoted(triple)));
    }
    if chip != "bmg" {
        params.push(format!("chip = {}", quoted(chip)));
    }
    let words: Vec<String> = options.get("cmd-options").unwrap_or("").split_whitespace().map(quoted).collect();
    if !words.is_empty() {
        params.push(format!("flags = {{\"cmd-options\" = [{}]}}", words.join(", ")));
    }
    if !libs.is_empty() {
        params.push(format!("linkFiles = [{}]", libs.iter().map(|l| quoted(l)).collect::<Vec<_>>().join(", ")));
    }
    let body = if params.is_empty() { String::new() } else { format!("<{}>", params.join(", ")) };
    Ok(Attribute::dialect("xevm.target", &body))
}

/// upstream's `TargetEnvAttr::kUnknownDeviceID`
const UNKNOWN_DEVICE_ID: u32 = 0x7FFF_FFFF;

/// The `#spirv.target_env` of the options; each must be a case of its SPIR-V enum
fn spirv_target(options: &Options<'_>) -> Result<Attribute<'static>, Error> {
    use mlirformat::spirv::enum_value;
    let invalid = |what: &str, v: &str| Error(format!("spirv-attach-target: invalid {what} '{v}'"));
    let ver = options.get("ver").unwrap_or("v1.0");
    let api = options.get("client_api").unwrap_or("Unknown");
    let vendor = options.get("vendor").unwrap_or("Unknown");
    let device_type = options.get("device_type").unwrap_or("Unknown");
    for (class, v) in [("Version", ver), ("ClientAPI", api), ("Vendor", vendor), ("DeviceType", device_type)] {
        if enum_value(class, v).is_none() {
            return Err(invalid(class, v));
        }
    }
    let device_id: u32 = options.value("device_id", UNKNOWN_DEVICE_ID)?;
    let caps = options.list("caps");
    let exts = options.list("exts");
    for c in &caps {
        if enum_value("Capability", c).is_none() {
            return Err(invalid("Capability", c));
        }
    }
    for e in &exts {
        if enum_value("Extension", e).is_none() {
            return Err(invalid("Extension", e));
        }
    }
    let mut body = format!("<#spirv.vce<{ver}, [{}], [{}]>", caps.join(", "), exts.join(", "));
    if api != "Unknown" {
        body += &format!(", api={api}");
    }
    if vendor != "Unknown" {
        body += &format!(", {vendor}:{device_type}");
        if device_id != UNKNOWN_DEVICE_ID {
            body += &format!(":{device_id}");
        }
    }
    body += ", #spirv.resource_limits<>>";
    Ok(Attribute::dialect("spirv.target_env", &body))
}

/// `target` added to the targets of the matching `gpu.module`s directly in `op`'s regions
fn attach<'a, O: mlirformat::Registry<'a> + Contains<gpu::GPUModuleOp<'a>>>(ssa: &mut SSA<'a, O>, op: OpId, pattern: &str, target: &Attribute<'static>) {
    let matcher = Pattern(pattern.as_bytes());
    let modules: Vec<OpId> = ssa.regions(op).iter().flat_map(|r| ssa.blocks(*r).to_vec()).flat_map(|b| ssa.block_ops(b).collect::<Vec<_>>()).filter(|o| ssa.get::<gpu::GPUModuleOp<'a>>(*o).is_some()).collect();
    for m in modules {
        let Some(module) = ssa.get_mut::<gpu::GPUModuleOp<'a>>(m) else { continue };
        let name = match &module.sym_name {
            Attribute::Str { lit, .. } => String::from(&**lit),
            _ => String::new(),
        };
        if !pattern.is_empty() && !matcher.search(&name) {
            continue;
        }
        let mut targets = match &module.targets {
            Some(Attribute::Array(ts)) => ts.clone(),
            _ => Vec::new(),
        };
        targets.push(target.clone());
        targets.dedup();
        module.targets = Some(Attribute::Array(targets));
    }
}

/// `nvvm-attach-target`, on any op
pub struct NvvmAttachTarget;

impl<'a, O: mlirformat::Registry<'a> + Contains<gpu::GPUModuleOp<'a>>, X: Executor + Sync> Pass<'a, O, X> for NvvmAttachTarget {
    const NAME: &'static str = "nvvm-attach-target";
    const OPTIONS: &'static [&'static str] = &["module", "triple", "chip", "features", "O", "fast", "ftz", "collect-compiler-diagnostics", "l", "ptxas-cmd-options", "verify-target-arch"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        let target = nvvm_target(options)?;
        attach(ssa, op, options.get("module").unwrap_or(""), &target);
        Ok(())
    }
}

/// `xevm-attach-target`, on any op
pub struct XevmAttachTarget;

impl<'a, O: mlirformat::Registry<'a> + Contains<gpu::GPUModuleOp<'a>>, X: Executor + Sync> Pass<'a, O, X> for XevmAttachTarget {
    const NAME: &'static str = "xevm-attach-target";
    const OPTIONS: &'static [&'static str] = &["module", "triple", "chip", "O", "l", "cmd-options"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        let target = xevm_target(options)?;
        attach(ssa, op, options.get("module").unwrap_or(""), &target);
        Ok(())
    }
}

/// `spirv-attach-target`, on any op
pub struct SpirvAttachTarget;

impl<'a, O: mlirformat::Registry<'a> + Contains<gpu::GPUModuleOp<'a>>, X: Executor + Sync> Pass<'a, O, X> for SpirvAttachTarget {
    const NAME: &'static str = "spirv-attach-target";
    const OPTIONS: &'static [&'static str] = &["module", "ver", "caps", "exts", "client_api", "vendor", "device_type", "device_id"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        let target = spirv_target(options)?;
        attach(ssa, op, options.get("module").unwrap_or(""), &target);
        Ok(())
    }
}
