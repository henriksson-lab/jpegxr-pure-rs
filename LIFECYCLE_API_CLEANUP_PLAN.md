# Lifecycle API Cleanup Plan

The lifecycle layer should move away from C-shaped ownership even when that
means relaxing strict one-to-one function mapping. Algorithmic translation
still prioritizes auditability and one-to-one function correspondence.

## Scope

Treat constructors, release/free/clean functions, factory APIs, stream
ownership, metadata cleanup, and temporary buffer ownership as lifecycle code.
These can become idiomatic Rust constructors, destructors, owned fields, and
reset operations.

Keep codec/math/bitstream algorithms closer to one-to-one translation unless
there is a specific audit reason not to.

## Plan

1. Define the lifecycle boundary.
   Constructors, release/free/clean functions, factory APIs, stream ownership,
   metadata cleanup, and temporary buffer ownership are exempt from strict
   one-to-one translation where C-style ownership gets in the way of idiomatic
   Rust.

2. Classify lifecycle functions.
   Inventory every `free_*`, `clean`, `Release`, `Create*`, `Box::from_raw`,
   and `Box::into_raw` use as one of:
   - drop-only: remove explicit cleanup once fields own their data;
   - reset: keep as a reset operation when state must be reused;
   - FFI shim: retain only as a thin wrapper around Rust-owned APIs;
   - early-release: keep explicit `.take()` or `= None` when memory should be
     released before the parent object drops.

3. Introduce Rust-owned constructors first.
   Add owned constructors for codec/factory/stream objects, such as
   `try_new`/`new` methods returning Rust values or `Result<T, i32>`. Existing
   C-shaped `Create*` functions should become compatibility shims around those
   constructors until all internal call sites use owned values.

4. Replace release functions with ownership.
   Internal code should store `Box<T>`, concrete structs, `Option<T>`, or
   stream enum values instead of raw pointers requiring `Release`. Keep
   `Release` function pointers only where translated compatibility tables
   still require them.

5. Collapse free functions.
   If a `free_*` function only clears `Option<Box<_>>`, `Vec<_>`, or owned enum
   fields, remove the call and rely on `Drop`, or assign the owning field to
   `None`/`Default::default()` at the reset point. If it represents actual
   reusable-state reset, make that intent explicit in the call site without
   adding helper functions.

6. Remove raw mirror ownership.
   Many structs currently hold both an owner field and raw mirror pointers.
   Keep mirrors temporarily where hot translated code still needs pointer
   arithmetic, but derive them directly from the owner after allocation and
   clear them in the same block as owner reset. Prefer slices or indexes when
   performance and auditability allow.

7. Convert stream lifecycle.
   Replace `create_ws_*(&mut *mut WMPStream)` and
   `close_ws_*(&mut *mut WMPStream)` internal use with owned stream
   constructors/destructors. Keep C-shaped wrappers only for compatibility
   while remaining translated code still expects function tables.

8. Reduce function-table lifecycle use.
   Move internal paths away from `Create*`/`Release` function pointers toward
   direct Rust calls. Keep tables as compatibility adapters until dependent
   translated code is cleaned.

9. Verify each lifecycle slice.
   After each slice, run `cargo fmt`, `cargo check`, and `cargo test --no-run`.
   For stream, encode/decode, or temporary-buffer changes, also run real-data
   smoke tests and compare RSS when the change affects allocation lifetime.

10. Suggested first slices.
   Start with descriptive metadata cleanup by replacing per-field
   `free_desc_metadata` calls with owned-structure reset where needed. Then
   handle `free_pred_info`, `free_quantizer`, and `free_tile_info`, because
   they already mostly clear Rust owners plus raw mirror fields.
