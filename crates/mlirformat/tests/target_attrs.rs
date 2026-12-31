//! `emitc.opaque`、`llvm.poison` / `undef` / `mmra_tag` / `md_*`、`ub.poison`、`nvvm` / `rocdl` / `xevm` 的 `target`：文字与结构体互转。

use mlircontext::{Attr, AttrData, AttrTrait, Context};
use mlirformat::dialects::{emitc, llvm, nvvm::NVVMTarget, rocdl::ROCDLTarget, ub, xevm::XeVMTarget};
use mlirformat::{Cursor, Dialects, Printer, dialect};

fn context() -> Context {
    let mut ds = Dialects::new();
    ds.add(dialect!(Emitc));
    ds.add(dialect!(Llvm));
    ds.add(dialect!(Nvvm));
    ds.add(dialect!(Rocdl));
    ds.add(dialect!(Ub));
    ds.add(dialect!(Xevm));
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    ctx
}

fn read(ctx: &Context, text: &str) -> Attr {
    Cursor::parse_attr(ctx, text).unwrap_or_else(|e| panic!("{text}: {e:?}"))
}

/// 正例：读进来再打印，一字不差
#[test]
fn text_round_trips() {
    let ctx = context();
    for text in [
        "#emitc.opaque<\"\">",
        "#emitc.opaque<\"\\22quoted_attr\\22\">",
        "#llvm.mmra_tag<\"amdgpu-synchronize-as\":\"local\">",
        "#llvm.poison",
        "#llvm.undef",
        "#ub.poison",
        "#nvvm.target",
        "#nvvm.target<O = 3, chip = \"sm_90\", features = \"+ptx80\", flags = {fast, \"ptxas-cmd-options\" = [\"-v\"]}, link = [\"a.bc\"], verifyTarget = false>",
        "#rocdl.target<chip = \"gfx90a\", abi = \"500\", flags = {no_wave64}>",
        "#xevm.target<triple = \"spirv64\", chip = \"pvc\", linkFiles = [\"a.spv\"]>",
    ] {
        assert_eq!(Printer::attr_text(&ctx, read(&ctx, text)), text);
    }
}

/// 正例：字段读得到，没写的是缺省值，写出的缺省值不打印
#[test]
fn fields_and_defaults() {
    let ctx = context();
    assert_eq!(emitc::OpaqueAttr::of(read(&ctx, "#emitc.opaque<\"NULL\">"), &ctx), Some(emitc::OpaqueAttr { value: "NULL".into() }));
    assert_eq!(llvm::MMRATag::of(read(&ctx, "#llvm.mmra_tag<\"foo\":\"bar\">"), &ctx), Some(llvm::MMRATag { prefix: "foo".into(), suffix: "bar".into() }));
    assert_eq!(NVVMTarget::of(read(&ctx, "#nvvm.target"), &ctx), Some(NVVMTarget::default()));
    assert_eq!(ROCDLTarget::of(read(&ctx, "#rocdl.target<O = 2>"), &ctx), Some(ROCDLTarget::default()));
    let t = XeVMTarget::of(read(&ctx, "#xevm.target<chip = \"pvc\">"), &ctx).unwrap();
    assert_eq!(t, XeVMTarget { chip: "pvc".into(), ..Default::default() });
    let same = NVVMTarget::of(read(&ctx, "#nvvm.target<chip = \"sm_75\", verifyTarget = true>"), &ctx).unwrap();
    assert_eq!(Printer::attr_text(&ctx, same.attr(&ctx)), "#nvvm.target");
    // 写与不写缺省值是同一个属性
    assert_eq!(same.attr(&ctx), read(&ctx, "#nvvm.target"));
}

/// 反例：`llvm.poison` 与 `ub.poison` 不是同一种，别的属性也认不成
#[test]
fn kinds_do_not_mix() {
    let ctx = context();
    let (l, u) = (read(&ctx, "#llvm.poison"), read(&ctx, "#ub.poison"));
    assert!(llvm::PoisonAttr::of(l, &ctx).is_some() && ub::PoisonAttr::of(u, &ctx).is_some());
    assert!(llvm::PoisonAttr::of(u, &ctx).is_none() && ub::PoisonAttr::of(l, &ctx).is_none());
    assert!(llvm::UndefAttr::of(l, &ctx).is_none());
    assert!(NVVMTarget::of(read(&ctx, "#rocdl.target"), &ctx).is_none());
    assert!(ub::PoisonAttr::of(ctx.attr(AttrData::Unit), &ctx).is_none());
}

/// 反例：写错的读不进来
#[test]
fn malformed_text_is_rejected() {
    let ctx = context();
    for text in [
        "#emitc.opaque",
        "#emitc.opaque<NULL>",
        "#llvm.mmra_tag<\"foo\">",
        "#llvm.mmra_tag<\"foo\", \"bar\">",
        "#nvvm.target<chip = sm_90>",
        "#nvvm.target<abi = \"600\">",
        "#rocdl.target<chip = \"a\", chip = \"b\">",
        "#xevm.target<link = [\"a\"]>",
    ] {
        assert!(Cursor::parse_attr(&ctx, text).is_err(), "{text}");
    }
}

/// 字典的名字存内容：不是 bare-id 的打印时加引号；是的不加，原来写了引号也一样
#[test]
fn dictionary_names_are_quoted_only_when_needed() {
    let ctx = context();
    let built = ctx.attr(AttrData::Dict([(ctx.sym("cmd-options"), Attr::UNIT)].into()));
    assert_eq!(Printer::attr_text(&ctx, built), "{\"cmd-options\"}");
    assert_eq!(built, read(&ctx, "{\"cmd-options\"}"));
    assert_eq!(read(&ctx, "{\"a.b\"}"), read(&ctx, "{a.b}"));
    assert_eq!(Printer::attr_text(&ctx, read(&ctx, "{\"a.b\"}")), "{a.b}");
    assert!(Cursor::parse_attr(&ctx, "{cmd-options}").is_err());
}

/// 元数据结点：源码里怎么换行都是同一个属性，印成一行；没写完的不收
#[test]
fn metadata_node() {
    let ctx = context();
    let line = "#llvm.md_node<#llvm.md_func<@k>, #llvm.md_node<>, #llvm.md_node<#llvm.md_const<0 : i32>, #llvm.md_string<\"a  b\">>>";
    let one = read(&ctx, line);
    assert_eq!(Printer::attr_text(&ctx, one), line);
    assert_eq!(read(&ctx, &line.replace(", ", ",\n    ").replace("_node<#", "_node<\n  #")), one);
    assert_eq!(llvm::MDNode::of(one, &ctx).unwrap().operands.len(), 3);
    assert!(Cursor::parse_attr(&ctx, "#llvm.md_node<#llvm.md_const<0 : i32>").is_err());
}
