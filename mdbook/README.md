# mliruno book

Two books with the same chapters: English (default) and 简体中文.

```sh
mdbook build mdbook/en      # → target/mdbook/
mdbook build mdbook/zh-CN   # → target/mdbook/zh-CN/
mdbook serve mdbook/en      # preview
```

Build English first: it owns `target/mdbook/`, and the Chinese book is written into its `zh-CN/`.
A chapter changed in one language is changed in the other in the same commit.
