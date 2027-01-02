# Project: `peace`

Rust automation framework / library for building tools that manage workflows.

Goals:

1. Idempotent: running the same command twice does not incur any penalty.
2. Understandable: information is presentable at different levels of detail, in a suitable format in different presentations (command line, web, logs), so users are not overwhelmed.
3. Composable: commands can be composed into workflows, and workflows can be composed into larger workflows.
4. Safe: workflows can be previewed and run in a dry-run mode, and can be rolled back if they fail.


## Architecture

1. The main `peace` crate is a wrapper around sub-crates.
2. Subcrates (e.g. `peace_cmd_model`) are placed in `crate/cmd_model`.
3. The `envman` crate is in `examples/envman`, an application that supports both CLI and web views.


## Code Style / Patterns

1. Variable names should usually be the snake case version of their type, e.g. for the `ItemId`, use `item_id`.
2. When working with multiple variables of the same type, favour a common prefix so that they are grouped when sorted by name, e.g. `item_id_from`, `item_id_to`.
3. "Data model" types are usually separate from "logic" types (types that give a "namespace" to functions that take in data and compute new data / do work) -- so data models can be published without publishing logic. Sometimes logic modules contain supporting data types to pass parameters.
4. When creating functions, favour naming them in `noun_verb` order, so they are discoverable when searching by name, and grouped together when sorted. e.g. `thing_rename`, `thing_delete`, but you can omit the `thing_` prefix if the functions are all within a logic type that has the thing in its name.
4. When creating functions, favour adding them within a type's `impl` block instead of a non-scoped function, This helps group related functions together. e.g. `impl ThingBuilder { fn item_coordinates(thing: &Thing) -> Point<f32, f32> { .. } }`.
5. When extracting functions to keep function bodies small, if it is in the same type, the calling function name should be a prefix of the called function name, so that it is easy to identify functions that are easy to extract. If the extracted function is used by multiple calling functions, often that indicates it should be extracted to a separate type.
6. Favour using strong types, e.g. `ItemId` when handling Item IDs, but `Id` when handling different kinds of IDs (e.g. `ItemId`, `EdgeId`, etc.), instead of using `String` / `&str`, so that it is clear what concept the variable should represent, and the constraints built into those types are guaranteed.
7. This means do NOT map a type into a `String` / `&str` unless necessary to compile.
8. If you must use "stringly typed" / standard data types (e.g. primitive types, `String`, `Map`, `Vec`, `Set`, etc.), then instead of using tuples, create a new type with field names that indicate what information those types hold. e.g. instead of `(String, Vec<String>)`, use `struct ItemIdToCssClasses { item_id: String, css_classes: Vec<String>, }`
9. Each type usually is defined in its own snake_case module, e.g. `ItemId` would be in `item_id.rs`.
11. Try and keep functions under 150 lines by extracting logic / components with meaningful names.
12. Avoid non-ascii characters, e.g. "—". Use "--" for elaboration or "`param`: description" in parameter documentation.
13. Section comments should be written as `// === Section Name === //` instead of a 3 line comment.
14. Documentation should include example valid values.
15. Unless a type / component is small, it should be placed in its own module -- often a submodule of the current module.
16. A module and its submodules would be `foo.rs` and `foo/bar.rs`, not `foo/mod.rs` and `foo/bar.rs`.
17. Comment / documentation style:

    1. Use one sentence as a topic paragraph; explanations should be in subsequent paragraphs (up to 3 sentences per paragraph). Try and keep it to 1 paragraph, with at most 3 paragraphs if clarification is needed.
    2. Paragraphs in comments should not exceed 4 wrapped lines, as it is visually hard to track where one is reading.
    3. Instead of "X qualifying sentence: The explanation", write "The explanation".
    4. Instead of "X needs no Y", write "X does not need Y".
    5. Instead of "This is X, never Y.", write "This is X."
    6. Instead of "X ", write "This is X."
    7. Exclude words like "own", "actually", "itself".
    8. Surround file names / library names with backticks.

18. Avoid inline function calls as struct/enum field values or as function/method arguments. Extract the return value to a local variable first, then pass the variable in. This keeps each line to a single operation, and makes intermediate values easy to name and inspect.

    - e.g. instead of `Foo { id: FooId::from(row.id) }`, use `let id = FooId::from(row.id); Foo { id }`.

    - This also applies inside `Ok(..)`/`Some(..)`: the wrapped value must itself be a plain variable, not an inline function call or struct/enum constructor.

        e.g. instead of `Ok(Foo { id })` or `Some(compute())`, use `let foo = Foo { id }; Ok(foo)` and `let value = compute(); Some(value)`.

    - `Ok(..)`/`Some(..)` themselves do not need extracting into their own variable first, i.e. `Ok(foo)` as a function's final expression is fine -- no need for `let result = Ok(foo); result`.

    - Apply this at full depth, with no exceptions for simple accessor/cast arguments or for code inside a closure body.

        e.g. `Arc::new(Mutex::new(Foo { .. }))` becomes three `let`s, and a closure like `|error| ServerFnError::new(error.to_string())` becomes `|error| { let message = error.to_string(); ServerFnError::new(message) }`.

    - The only things that are NOT "a call needing extraction" are:

        - the outermost expression itself (a bare `foo()` alone is not nested in anything)
        - a plain variable/field-access/literal argument
        - passing a function by reference without calling it, e.g. `.map(Type::method)`

    - Name the extracted variable per rule 1 (the snake_case of its type), qualifying it if the bare field name would be ambiguous.

        e.g. `let foo_id = FooId::from(row.id);` instead of `let id = ..`, then assign it explicitly (`Foo { id: foo_id }`), since it no longer matches the field name for shorthand.


## Tests

Tests for all crates are placed inside the `workspace_tests` crate, and are run using the command:

```bash
cargo nextest run --workspace --all-features --no-tests warn
```

documentation is checked using the commands:

```bash
cargo test --doc --workspace --all-features
cargo doc --workspace --all-features --no-deps
```
