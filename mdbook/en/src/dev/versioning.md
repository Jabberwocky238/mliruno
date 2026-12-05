# Versions and publishing

## Dependencies by version, not by path

So that each crate can move at its own pace, crates depend on each other's **published** versions
from crates.io, pinned exactly:

```toml
# crates/mlirpass/Cargo.toml
mlirformat = { version = "=0.13.5", default-features = false, features = ["all-dialects"] }
```

- Exact versions (`=x.y.z`): the downstream crate decides which version it uses; publishing upstream
  changes nothing downstream until downstream upgrades.
- No `path = "../x"` and no `workspace = true` for the repository's own crates.
- Exception: a crate and its own macro crate (`mlirformat` ↔ `mlirformat-macros`) are published
  together and linked with `path` plus an exact version.
- Changing a crate's interface means publishing a new version first; upgrading a downstream crate to
  it is a separate change that adapts to it.

## Only the patch number moves

Within the current plan, each crate only moves its third number:

| Crate | Range |
|---|---|
| mliruno (root) | 0.1.x |
| moremath / moremath-macros | 0.2.x |
| mlircontext | 0.1.x |
| mlirformat / mlirformat-macros | 0.13.x |
| mlirpass | 0.16.x |
| mlirpass-macros | 0.6.x |
| mlirllvm | 0.1.x |
| mlirtarget | 0.1.x |

Most of these changes are not compatible, which is exactly why downstream pins exact versions.

## Macro crates

Each main crate has its own macro crate (`foo` ↔ `foo-macros`), re-exported by the main crate. Users
depend on and name only the main crate (`mlirformat::mlir::op`, `moremath::bit!`); no `Cargo.toml`
other than the main crate's lists a `*-macros` crate, and generated code names the main crate's paths.
