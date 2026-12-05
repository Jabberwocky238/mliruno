# Declaring ops

Every op is a struct with `#[mlir::op]`. Everything about an op is on its own attribute; nothing is
looked up by name in a table.

```rust
#[mlir::op(
    "cf.cond_br",
    format = "$condition (`weights` `(` $branch_weights^ `)`)? `,` $trueDest (`(` $trueDestOperands^ `:` type($trueDestOperands) `)`)? `,` $falseDest (`(` $falseDestOperands^ `:` type($falseDestOperands) `)`)? attr-dict",
    traits(IsTerminator),
    types("condition" = Tp::Int(Some(1), Some(Sign::Signless)),
          "trueDestOperands" = Tp::Not(&Tp::Token),
          "falseDestOperands" = Tp::Not(&Tp::Token))
)]
pub struct CondBr<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    pub branch_weights: Option<Vec<i32>>,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[slot(true_types, name = "trueDestOperands")]
    pub true_dest_operands: Vec<ValueId>,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    #[slot(false_types, name = "falseDestOperands")]
    pub false_dest_operands: Vec<ValueId>,
    #[dtype(i1)]
    pub condition_ty: Type<'a>,
    pub true_types: Vec<Type<'a>>,
    pub false_types: Vec<Type<'a>>,
}
```

## The declaration is read, not copied

The struct as written is a **declaration**. The macro reads `#[slot(T)]` (operands),
`#[successor]`, `#[region]` and `#[dtype(..)]` (type variables and how to infer them; those in
`results(..)` are results) as the op's structure; they do not become fields of the generated struct.
The generated struct holds only the properties (`#[attr]` and plain fields). Operands, successors,
regions and types are in the `SSA`.

The macro writes:

- `mlircontext::Op` (`SPEC`: name, groups, traits) and mlirformat's `Op` (format, property
  read/write by name, parse, print, verify);
- accessors that read the groups from `SSA`: `CondBr::true_dest(&ssa, op) -> BlockId`,
  `CondBr::true_dest_operands(&ssa, op) -> &[ValueId]`;
- `CondBrParts<'a>`, the parts the struct no longer holds, and
  `CondBr::state(parts, attrs, loc) -> OperationState`, which orders the groups as declared. Ops are
  built through it, in parsers and passes alike; nobody orders groups by hand.

## Arguments

| Argument | Declares |
|---|---|
| `format = ".."`, `custom`, `results(..)`, `segments = ".."` | syntax (an ODS assembly format, or a hand-written `Parse`/`Print`) |
| `traits(IsTerminator, SingleBlockImplicitTerminator = Yield, HasParent = [A, B], ..)` | traits; arguments name op structs, checked at compile time |
| `effects(read(operand = 0), alloc(result = 0, resource = ".."))`, `effects(custom)` | memory effects |
| `types(..)`, `ods(..)`, `kinds(..)` | ODS constraints the verifier checks |
| `asm_name = ".."`, `asm_names = f`, `asm_arg_names = f` | names of results and block arguments when printed |

A declaration that contradicts the struct does not compile (for example `SameOperandsAndResultType`
with operands and result of different type variables).

## Field markers

| Marker | The field is |
|---|---|
| `#[slot(T)]` | an operand (`ValueId`, `Vec<ValueId>` for variadic) typed by type variable `T` |
| `#[dtype]`, `#[dtype(i1)]`, `#[dtype(eq = x)]`, `#[dtype(of = attr)]`, ... | a type variable, and how to infer it when the custom form does not spell it |
| `#[attr]`, `#[attr(int = "i32")]`, `#[attr(dialect = "..", default = "..")]` | a property; with `default` it is an `Option`, filled when parsed and omitted when printed |
| `#[region]`, `#[successor]` | a region, a successor |

## Hand-written syntax

With `custom`, the op file implements `Parse` / `Print`. A hand-written parser names fields, never
group order:

```rust
let state = For::state(ForParts { lower_bound, upper_bound, step, init_args, region,
                                  lower_bound_ty, results }.typed(p), attrs, loc);
```

Entry block arguments written before a region (`scf.for %iv`, `func.func @f(%arg0: i32)`) are read
with `Parser::region_with_entry(args)`.

## Unit cases

An op file ends with `mlir_cases! { .. }`: `accept` (input, expected custom and generic forms),
`reject_parse`, `reject_verify`, each a `#[test]`. Expected text comes from `mlir-opt` 23.1.5, never
from this crate.
