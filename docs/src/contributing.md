# Contributing to this Book

- The book lives in `docs/` at the repository root. English (`docs/src/`) is the default;
  Chinese (`docs/zh-CN/src/`) mirrors it file by file. When you change a page, change both.
- Build: `mdbook build docs` (English → `docs/book/`) and `mdbook build docs/zh-CN`
  (Chinese → `docs/book/zh-CN/`). Preview with `mdbook serve docs`.
- `SPEC.md` is authoritative. If the book disagrees with `SPEC.md` or with the code, fix the book.
- Code samples should use real API names. Mark anything not implemented yet as *(planned)*.
