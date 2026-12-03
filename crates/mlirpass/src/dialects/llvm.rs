use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{Attribute, Extended, Type};

use crate::{Body, BlockId, BranchLayout, OpId, OpInterfaces};
use mlirformat::interfaces::types::{EffectInstance};
use mlirformat::EffectKind;

pub struct LlvmDialect;

impl LlvmDialect {
    fn ext<'a>(name: &str) -> Attribute<'a> {
        Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: String::from(name).into(), body: None, params: Vec::new() }), ty: None }
    }
}

impl OpInterfaces for LlvmDialect {
    fn namespace(&self) -> &str {
        "llvm"
    }

    fn inliner(&self) -> Option<&dyn crate::DialectInliner> {
        Some(self)
    }

    fn constant_value<'a>(&self, b: &Body<'a>, op: OpId) -> Option<Attribute<'a>> {
        let d = &b[op];
        match &*d.name() {
            "llvm.mlir.zero" => Some(match &b[d.results[0]].ty {
                t @ (Type::Integer { .. } | Type::Index) => Attribute::Int { lit: "0".into(), ty: Some(t.clone()) },
                t @ Type::Float(_) => Attribute::Float { lit: "0.000000e+00".into(), ty: Some(t.clone()) },
                _ => Self::ext("llvm.zero"),
            }),
            "llvm.mlir.undef" => Some(Self::ext("llvm.undef")),
            "llvm.mlir.poison" => Some(Self::ext("llvm.poison")),
            "llvm.mlir.addressof" => d.get("global_name"),
            "llvm.mlir.metadata_as_value" => d.get("metadata"),
            _ => d.get("value"),
        }
    }

    fn effects(&self, b: &Body<'_>, op: OpId) -> Option<Vec<EffectInstance>> {
        use EffectKind::{Read, Write};
        let d = &b[op];
        let synchronizing = || d.get("volatile_").is_some() || matches!(d.get("ordering"), Some(Attribute::Int { lit, .. }) if !matches!(&*lit, "0" | "1"));
        Some(match &*d.name() {
            "llvm.load" | "llvm.store" => {
                let (kind, addr) = if d.name() == "llvm.load" { (Read, 0) } else { (Write, 1) };
                let mut out = vec![EffectInstance::on(kind, d.operands().get(addr).copied())];
                if synchronizing() {
                    out.extend([EffectInstance::on(Write, None), EffectInstance::on(Read, None)]);
                }
                out
            }
            "llvm.inline_asm" if d.get("has_side_effects").is_some() => vec![EffectInstance::on(Write, None), EffectInstance::on(Read, None)],
            "llvm.inline_asm" => Vec::new(),
            _ => return None,
        })
    }

    fn speculatability(&self, b: &Body<'_>, op: OpId) -> Option<bool> {
        let divisor = || b.int_range(b[op].operands()[1]);
        match &*b[op].name() {
            "llvm.udiv" => divisor().filter(|r| r.unsigned_divisor()).map(|_| false),
            "llvm.sdiv" => divisor().filter(|r| r.signed_divisor()).map(|_| false),
            _ => None,
        }
    }

    fn branch_layout(&self, b: &Body<'_>, op: OpId) -> Option<BranchLayout> {
        Some(match &*b[op].name() {
            "llvm.br" => BranchLayout::All,
            "llvm.cond_br" | "llvm.invoke" => BranchLayout::Groups { groups: &crate::CONDITIONAL_GROUPS },
            "llvm.switch" => BranchLayout::Cases { default: Some(1), cases: 2, split: "case_operand_segments" },
            "llvm.indirectbr" => BranchLayout::Cases { default: None, cases: 1, split: "indbr_operand_segments" },
            _ => return None,
        })
    }

    fn successor_for<'a>(&self, b: &Body<'a>, op: OpId, c: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        let succ = &b[op].successors();
        match &*b[op].name() {
            "llvm.br" => Some(succ[0]),
            "llvm.cond_br" => Body::selector_of(&c[0]).map(|v| if v & 1 == 1 { succ[0] } else { succ[1] }),
            _ => None,
        }
    }
}

impl crate::DialectInliner for LlvmDialect {
    fn legal_call(&self, b: &Body<'_>, call: OpId, callable: OpId) -> bool {
        const DISALLOWED: [&str; 4] = ["noduplicate", "presplitcoroutine", "returns_twice", "strictfp"];
        let f = &b[callable];
        if b[call].name() != "llvm.call" || b[call].get("no_inline").is_some() || f.name() != "llvm.func" || f.get("no_inline").is_some() {
            return false;
        }
        let vararg = matches!(f.get("function_type"), Some(Attribute::Type(t)) if alloc::format!("{t}").contains("..."));
        if vararg || f.get("personality").is_some() || f.get("arg_attrs").is_some() || f.get("res_attrs").is_some() {
            return false;
        }
        if let Some(Attribute::Array(pass)) = f.get("passthrough")
            && pass.iter().any(|a| matches!(a, Attribute::Str { lit, .. } if DISALLOWED.contains(&&**lit)))
        {
            return false;
        }
        let Some(&region) = f.regions().first() else { return false };
        if !b[region].blocks.iter().all(|k| b.last_op(*k).is_some_and(|t| b.has(t, mlirformat::Trait::IsTerminator))) {
            return false;
        }
        let ops = b.ops_in(callable);
        const SCOPED: [&str; 4] = ["access_groups", "alias_scopes", "noalias_scopes", "loop_annotation"];
        !ops.iter().any(|o| b[*o].name() == "llvm.alloca" || SCOPED.iter().any(|a| b[*o].get(a).is_some()))
    }

    fn legal_region(&self, _: &Body<'_>, _: crate::RegionId) -> bool {
        true
    }

    fn legal_op(&self, b: &Body<'_>, op: OpId) -> bool {
        !matches!(&*b[op].name(), "llvm.intr.vastart" | "llvm.blocktag")
    }

    fn branch_terminator(&self, b: &mut Body<'_>, op: OpId, dest: BlockId) {
        if b[op].name() != "llvm.return" {
            return;
        }
        let mut data = crate::OpData::build("llvm.br").operands(&b[op].operands());
        data.successors = smallvec::smallvec![dest];
        data.loc = b[op].loc();
        let br = b.create(data, &[]);
        b.insert_before(br, op);
        b.erase(op);
    }

    fn replace_with_terminator(&self, b: &mut Body<'_>, op: OpId, results: &[crate::ValueId]) {
        if b[op].name() != "llvm.return" {
            return;
        }
        for (r, v) in results.iter().zip(b[op].operands()) {
            b.replace_all_uses(*r, v);
        }
    }
}
