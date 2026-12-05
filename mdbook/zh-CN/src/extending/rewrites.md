# fold、canonicalize 与 pattern

## 方言的改写：`DialectRewrites`

`canonicalize`（以及所有会 fold 的 pass）可以在任何注册表上运行，只要其中每个方言都有 mlirpass 的 `DialectRewrites`：

```rust
pub trait DialectRewrites<'a, O> {
    type Folds: FoldList<'a, O>;              // 会 fold 的 op：(A, (B, ()))
    type Canonicalizations: Patterns<'a, O>;  // 方言中各 op 的 canonicalization pattern
    type Constants: Materialize<'a, O>;       // 方言怎样建常量（不建就用 NoConstants）
}
```

在你的 crate 里为方言 enum 实现它。没有东西要 fold 的方言：

```rust
use mlirpass::{DialectRewrites, NoConstants};

impl<'a, O: mlirformat::Registry<'a>> DialectRewrites<'a, O> for XuantieDialect<'a> {
    type Folds = ();
    type Canonicalizations = ();
    type Constants = NoConstants;
}
```

没有它，含你方言的注册表不满足 `canonicalize` 的约束，管线编译不过——在构建时而不是运行时发现。

## fold

fold 是 op 上的 `Fold<'a, O>`：输入操作数的常量，输出结果。

```rust
impl<'a, O: Registry + Contains<Mula<'a>>> Fold<'a, O> for Mula<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, operands: Operands<'_, 'a>) -> FoldResult<'a> {
        // mula acc, x, 0 → acc
        match operands {
            [_, _, Some(z)] | [_, Some(z), _] if is_zero(z) => {
                FoldResult::Results(vec![Folded::Value(Mula::acc(ssa, op))])
            }
            _ => FoldResult::Failed,
        }
    }
}
```

然后列进去：`type Folds = (Mula<'a>, ());`。

## pattern

pattern 是类型：

```rust
pub struct FuseMulAdd;

impl<'a, O> Pattern<'a, O> for FuseMulAdd
where
    O: Registry + Contains<Mula<'a>> + Contains<arith::Addi<'a>> + Contains<arith::Muli<'a>>,
{
    const NAME: &'static str = "xuantie-fuse-mul-add";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool { <O as Contains<arith::Addi<'a>>>::as_op(op).is_some() }

    fn apply(r: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        // addi(muli(a, b), c)，且 muli 只用了一次 → xuantie.mula c, a, b
        // ……用 Mula::state(MulaParts { .. }, ..) 与 r.create 建 op，再 r.replace_op(op, ..)
        true
    }
}
```

- canonicalization pattern 放进方言的 `Canonicalizations`，`canonicalize` 就会跑它们。
- 某个变换的 pattern 放在你自己的 pass 里，对 pattern 集合 `(FuseMulAdd, (FuseShiftAdd, ()))` 的 `Selection` 用
  `apply_greedily` 运行。尝试顺序先按 benefit 再按名字，与书写顺序无关。
- 方言转换（`apply_partial_conversion`）要转换的 op 和非法的 op 也都以 op 集合给出。

所有修改经过 `Rewriter`，由它保存撤销日志和通知。
