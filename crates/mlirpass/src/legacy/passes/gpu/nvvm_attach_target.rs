use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::{gpu, Attribute, Error};

use crate::{Body, OpId, Regex};

/// GpuNVVMAttachTarget (NVVMAttachTarget.cpp): an `#nvvm.target` of the options added to the
/// targets of each `gpu.module` (whose name matches `module`) of the op's regions
#[crate::pass("nvvm-attach-target")]
pub struct NvvmAttachTarget {
    #[opt("module")]
    module: String,
    #[opt("triple", default = String::from("nvptx64-nvidia-cuda"))]
    triple: String,
    #[opt("chip", default = String::from("sm_75"))]
    chip: String,
    #[opt("features")]
    features: String,
    #[opt("O", default = 2)]
    opt_level: i64,
    #[opt("fast")]
    fast: bool,
    #[opt("ftz")]
    ftz: bool,
    #[opt("collect-compiler-diagnostics")]
    diagnostics: bool,
    #[opt("l")]
    libs: Vec<String>,
    #[opt("ptxas-cmd-options")]
    cmd_options: String,
    #[opt("verify-target-arch", default = true)]
    verify_target: bool,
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

impl NvvmAttachTarget {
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

    /// `getFlags`: a dictionary (sorted by key) of the unit flags and the ptxas options
    fn flags(&self) -> Option<String> {
        let mut flags: Vec<(&str, Option<String>)> = Vec::new();
        for (on, name) in [(self.fast, "fast"), (self.ftz, "ftz"), (self.diagnostics, "collect-compiler-diagnostics")] {
            if on {
                flags.push((name, None));
            }
        }
        let options = Self::tokenize(&self.cmd_options);
        if !options.is_empty() {
            let list: Vec<String> = options.iter().map(|o| quoted(o)).collect();
            flags.push(("ptxas-cmd-options", Some(format!("[{}]", list.join(", ")))));
        }
        if flags.is_empty() {
            return None;
        }
        flags.sort_by(|a, b| a.0.cmp(b.0));
        let entries: Vec<String> = flags.iter().map(|(k, v)| match v {
            Some(v) => format!("{} = {v}", key(k)),
            None => key(k),
        }).collect();
        Some(format!("{{{}}}", entries.join(", ")))
    }

    fn target(&self) -> Attribute<'static> {
        let mut params = Vec::new();
        if self.opt_level != 2 {
            params.push(format!("O = {}", self.opt_level));
        }
        if self.triple != "nvptx64-nvidia-cuda" {
            params.push(format!("triple = {}", quoted(&self.triple)));
        }
        if self.chip != "sm_75" {
            params.push(format!("chip = {}", quoted(&self.chip)));
        }
        if !self.features.is_empty() {
            params.push(format!("features = {}", quoted(&self.features)));
        }
        if let Some(f) = self.flags() {
            params.push(format!("flags = {f}"));
        }
        if !self.libs.is_empty() {
            params.push(format!("link = [{}]", self.libs.iter().map(|l| quoted(l)).collect::<Vec<_>>().join(", ")));
        }
        if !self.verify_target {
            params.push(String::from("verifyTarget = false"));
        }
        let body = if params.is_empty() { String::new() } else { format!("<{}>", params.join(", ")) };
        Attribute::dialect("nvvm.target", &body)
    }
}

impl crate::Run for NvvmAttachTarget {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let target = self.target();
        let matcher = Regex(self.module.as_bytes());
        let mut modules = Vec::new();
        for r in body[op].regions() {
            for b in body[r].blocks.clone() {
                modules.extend(body.ops(b).filter(|o| body[*o].is::<gpu::GPUModuleOp>()));
            }
        }
        for m in modules {
            let Some(module) = body[m].typed_mut::<gpu::GPUModuleOp>() else { continue };
            let name = match &module.sym_name {
                Attribute::Str { lit, .. } => String::from(&**lit),
                _ => String::new(),
            };
            if !self.module.is_empty() && !matcher.search(&name) {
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
        Ok(())
    }
}
