# Development

## Rust Development

### Dependencies

```bash
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov
cargo install cargo-nextest
```


### Running Tests

```bash
cargo nextest run --workspace --all-features

# To test individual features
for i in {0..3}; do cargo test_$i || break; done
```


### Coverage

Collect coverage and output as `lcov`.

```bash
./coverage.sh
```

Collect coverage and open `html` report.

```bash
./coverage.sh && cargo coverage_open
```


### Releasing

1. Update crate versions.

    ```bash
    sd -s 'version = "0.0.15"' 'version = "0.0.15"' $(fd -tf -F toml) README.md src/lib.rs

    # Make sure only `peace` crates are updated.
    git --no-pager diff | rg '^[+]' | rg -v '(peace)|(\+\+\+)|\+version'
    ```

2. Update `CHANGELOG.md` with the version and today's date.
3. If dependency versions have changed, update `licenses.html`:

    ```bash
    cargo about generate --workspace --all-features about.hbs > doc/src/licenses.html
    ```

4. Push a tag to the repository.

    The [`publish`] GitHub workflow will automatically publish the crates to [`crates.io`].

[`publish`]: https://github.com/azriel91/peace/actions/workflows/publish.yml
[`crates.io`]:https://crates.io/

**Note:**

An alternative to `cargo-release` is [`cargo-workspaces`], which may be used in case crates need to be published one by one -- if many new crates are being published, `cargo-release` gates the number of crates that can be published at one go.

```bash
cargo workspaces \
  publish \
  --from-git \
  --allow-branch main \
  --force '*' \
  --no-verify \
  --no-git-tag
```

[`cargo-workspaces`]: https://github.com/pksunkara/cargo-workspaces


## Web Development

### Set Up

1. Add the WASM target:

    ```bash
    rustup target add wasm32-unknown-unknown
    ```

2. Install the [`dioxus` CLI]:

    ```bash
    cargo install --locked dioxus-cli --version "=0.8.0-alpha.4"
    ```

    `dx` downloads `wasm-bindgen` and `tailwindcss` when it needs them.


[`dioxus` CLI]: https://crates.io/crates/dioxus-cli


### Development

> ℹ️ These commands assume you are running them from the repository root directory.

Build and serve the `envman` example.

```bash
# Build `envman` as a CLI tool, with its web application.
dx build --package envman '@client' --web --no-default-features --features web '@server' --server --no-default-features --features cli \
  && mkdir -p /tmp/demo \
  && cp -R target/dx/envman/debug/web/. /tmp/demo

# In a separate terminal
cd /tmp/demo
./server init --type development --flow deploy demo_1 azriel91/web_app 0.1.1
./server web
```

To build `envman` as a web server without the CLI commands, run
`dx build --package envman --web`.

See [`README.md`](README.md#examples) for the Windows commands.

`dx build` also generates `examples/envman/assets/tailwind.css`, which is
committed so that `cargo build` works without `dx`.
