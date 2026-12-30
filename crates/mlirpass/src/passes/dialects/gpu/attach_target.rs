//! `nvvm-attach-target` / `rocdl-attach-target` / `xevm-attach-target`：给名字匹配的 `gpu.module` 的 `targets`
//! 追加一个目标属性（`#nvvm.target<..>`、`#rocdl.target<..>`、`#xevm.target<..>`），已有相同的不重复加
//! （MLIR `NVVMAttachTarget.cpp` / `ROCDLAttachTarget.cpp` / `XeVMAttachTarget.cpp`）。
//!
//! 只看根 op 各 region 里直接的 `gpu.module`；属性里与默认值相同的参数不写（同 MLIR 的 `struct(..)` 打印）。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, AttrTrait, Context, OpId};
use mlirformat::dialects::{gpu, nvvm::NVVMTarget, rocdl::ROCDLTarget, xevm::XeVMTarget};
use mlircontext::StaticSingleAssignment;

use crate::consts::CtxBuild;
use crate::{Pass, PassCx, PassError};

/// 目标属性的种类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetKind {
    Nvvm,
    Rocdl,
    Xevm,
}

/// 给 `gpu.module` 加目标属性；选项同上游（`module=` 正则、`O=`、`triple=`、`chip=`、`l=` 等）
pub struct AttachTarget {
    kind: TargetKind,
    module: String,
    /// 没给的取属性的缺省值
    triple: Option<String>,
    chip: Option<String>,
    features: String,
    abi: Option<String>,
    opt: u32,
    /// 打开的布尔开关（上游 `getFlags` 的名字）
    flags: Vec<&'static str>,
    link: Vec<String>,
    cmd_options: String,
    /// nvvm：`verifyTarget`（缺省为真，不写出）
    verify: bool,
}

impl AttachTarget {
    pub fn new(kind: TargetKind) -> Self {
        Self { kind, module: String::new(), triple: None, chip: None, features: String::new(), abi: None, opt: 2, flags: Vec::new(), link: Vec::new(), cmd_options: String::new(), verify: true }
    }

    fn flag(&mut self, name: &'static str, on: bool) {
        self.flags.retain(|f| *f != name);
        if on {
            self.flags.push(name);
        }
    }

    /// 设一个命令行选项 `key=value`
    pub fn option(mut self, key: &str, value: &str) -> Result<Self, String> {
        let bool_of = |v: &str| match v {
            "true" | "1" | "" => Ok(true),
            "false" | "0" => Ok(false),
            _ => Err(format!("{key} 要 true/false，得到 {v}")),
        };
        let kind = self.kind;
        match (kind, key) {
            (_, "module") => self.module = value.to_string(),
            (_, "triple") => self.triple = Some(value.to_string()),
            (_, "chip") => self.chip = Some(value.to_string()),
            (_, "O") => self.opt = value.parse().map_err(|_| format!("O 要整数，得到 {value}"))?,
            (_, "l") => self.link = value.split(',').filter(|s| !s.is_empty()).map(String::from).collect(),
            (TargetKind::Nvvm | TargetKind::Rocdl, "features") => self.features = value.to_string(),
            (TargetKind::Rocdl, "abi") => self.abi = Some(value.to_string()),
            (TargetKind::Nvvm | TargetKind::Rocdl, "fast") => self.flag("fast", bool_of(value)?),
            (TargetKind::Nvvm, "ftz") => self.flag("ftz", bool_of(value)?),
            (TargetKind::Nvvm, "verify-target-arch") => self.verify = bool_of(value)?,
            (TargetKind::Nvvm, "collect-compiler-diagnostics") => self.flag("collect-compiler-diagnostics", bool_of(value)?),
            (TargetKind::Rocdl, "wave64") => self.flag("no_wave64", !bool_of(value)?),
            (TargetKind::Rocdl, "daz") => self.flag("daz", bool_of(value)?),
            (TargetKind::Rocdl, "finite-only") => self.flag("finite_only", bool_of(value)?),
            (TargetKind::Rocdl, "unsafe-math") => self.flag("unsafe_math", bool_of(value)?),
            (TargetKind::Rocdl, "correct-sqrt") => self.flag("unsafe_sqrt", !bool_of(value)?),
            (TargetKind::Nvvm, "ptxas-cmd-options") | (TargetKind::Xevm, "cmd-options") => self.cmd_options = value.to_string(),
            _ => return Err(format!("{} 不认识选项 {key}", self.name_of())),
        }
        Ok(self)
    }

    fn name_of(&self) -> &'static str {
        match self.kind {
            TargetKind::Nvvm => "nvvm-attach-target",
            TargetKind::Rocdl => "rocdl-attach-target",
            TargetKind::Xevm => "xevm-attach-target",
        }
    }

    /// `flags = {..}` 的字典（按名字排序）；没有时为 `None`
    fn flags(&self, ctx: &Context) -> Option<Attr> {
        let mut entries: Vec<(&str, Attr)> = self.flags.iter().map(|&f| (f, ctx.attr(AttrData::Unit))).collect();
        if let Some(opts) = strings(ctx, self.cmd_options.split_whitespace()) {
            entries.push((if self.kind == TargetKind::Nvvm { "ptxas-cmd-options" } else { "cmd-options" }, opts));
        }
        entries.sort_by_key(|e| e.0);
        (!entries.is_empty()).then(|| ctx.attr(AttrData::Dict(entries.into_iter().map(|(k, v)| (ctx.sym(k), v)).collect())))
    }

    /// 目标属性
    #[allow(non_snake_case)]
    fn target(&self, ctx: &Context) -> Attr {
        let (O, flags, link) = (self.opt, self.flags(ctx), strings(ctx, self.link.iter().map(String::as_str)));
        let or = |given: &Option<String>, default: String| given.clone().unwrap_or(default);
        match self.kind {
            TargetKind::Nvvm => {
                let d = NVVMTarget::default();
                NVVMTarget { O, triple: or(&self.triple, d.triple), chip: or(&self.chip, d.chip), features: self.features.clone(), flags, link, verifyTarget: self.verify }.attr(ctx)
            }
            TargetKind::Rocdl => {
                let d = ROCDLTarget::default();
                ROCDLTarget { O, triple: or(&self.triple, d.triple), chip: or(&self.chip, d.chip), features: self.features.clone(), abi: or(&self.abi, d.abi), flags, link }.attr(ctx)
            }
            TargetKind::Xevm => {
                let d = XeVMTarget::default();
                XeVMTarget { O, triple: or(&self.triple, d.triple), chip: or(&self.chip, d.chip), flags, linkFiles: link }.attr(ctx)
            }
        }
    }
}

/// 字符串的数组；空的时没有
fn strings<'s>(ctx: &Context, items: impl Iterator<Item = &'s str>) -> Option<Attr> {
    let items: Vec<Attr> = items.map(|s| ctx.str_attr(s)).collect();
    (!items.is_empty()).then(|| ctx.attr(AttrData::Array(items.into())))
}

/// 很小的正则（同 `llvm::Regex::match`：不锚定，找得到就算）：字面字符、`.`、`*`、`+`、`?`、`^`、`$`
fn regex_search(re: &[u8], text: &[u8]) -> bool {
    if let Some(rest) = re.strip_prefix(b"^") {
        return regex_here(rest, text);
    }
    (0..=text.len()).any(|i| regex_here(re, &text[i..]))
}

fn regex_here(re: &[u8], text: &[u8]) -> bool {
    let Some(&c) = re.first() else { return true };
    if c == b'$' && re.len() == 1 {
        return text.is_empty();
    }
    let one = |t: &[u8]| t.first().is_some_and(|&x| c == b'.' || x == c);
    match re.get(1) {
        Some(b'*') => {
            let mut t = text;
            loop {
                if regex_here(&re[2..], t) {
                    return true;
                }
                if !one(t) {
                    return false;
                }
                t = &t[1..];
            }
        }
        Some(b'+') => one(text) && regex_here(&[&[c, b'*'][..], &re[2..]].concat(), &text[1..]),
        Some(b'?') => (one(text) && regex_here(&re[2..], &text[1..])) || regex_here(&re[2..], text),
        _ => one(text) && regex_here(&re[1..], &text[1..]),
    }
}

impl Pass for AttachTarget {
    fn name(&self) -> &str {
        self.name_of()
    }

    fn run<'a>(&self, _cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = _cx.ctx();
        let target = self.target(ctx);
        let regions: Vec<_> = ssa.op(root).regions().to_vec();
        let mut modules = Vec::new();
        for r in regions {
            for &b in ssa.region(r).blocks() {
                modules.extend(ssa.block(b).ops().filter(|&o| ssa.op(o).is::<gpu::GPUModuleOp>()));
            }
        }
        for m in modules {
            let Some(g) = ssa.op(m).get::<gpu::GPUModuleOp>() else { continue };
            let name = match ctx.attr_data(g.sym_name) {
                AttrData::Str { text: lit, .. } => String::from(ctx.sym_str(*lit)),
                _ => String::new(),
            };
            if !self.module.is_empty() && !regex_search(self.module.as_bytes(), name.as_bytes()) {
                continue;
            }
            let mut targets = match g.targets.map(|x| ctx.attr_data(x)) {
                Some(AttrData::Array(xs)) => xs.to_vec(),
                _ => Vec::new(),
            };
            if !targets.contains(&target) {
                targets.push(target.clone());
            }
            let _ = ssa.op_mut(m).update(&gpu::GPUModuleOp { targets: Some(ctx.attr(AttrData::Array(targets.into()))), ..g });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::regex_search;

    #[test]
    fn regex() {
        assert!(regex_search(b"xevm.*", b"xevm_module"));
        assert!(regex_search(b"xevm_*", b"xevm_test"));
        assert!(!regex_search(b"nvvm.*", b"rocdl_module"));
        assert!(regex_search(b"options.*", b"options_module_2"));
        assert!(!regex_search(b"^a$", b"ab"));
    }
}
