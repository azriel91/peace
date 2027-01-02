# 🕊️ peace &ndash; zero stress automation

[![Crates.io](https://img.shields.io/crates/v/peace.svg)](https://crates.io/crates/peace)
[![docs.rs](https://img.shields.io/docsrs/peace)](https://docs.rs/peace)
[![CI](https://github.com/azriel91/peace/workflows/CI/badge.svg)](https://github.com/azriel91/peace/actions/workflows/ci.yml)
[![Coverage Status](https://codecov.io/gh/azriel91/peace/branch/main/graph/badge.svg)](https://codecov.io/gh/azriel91/peace)

`peace` is a framework to build empathetic and forgiving software automation.

See:

* [peace.mk](https://peace.mk) for the project vision.
* [Background](https://peace.mk/book/background.html) for the motivation to create this framework.
* [Operations UX](https://azriel.im/ops_ux/) for a book about the dimensions considered during `peace`'s design and development.


## Guiding Principles

* A joy to use.
* Ergonomic API and guidance to do the right thing.
* Understandable output.


## Features

| Symbol | Meaning              |
|:------:|:---------------------|
|   🟢   | Works well           |
|   🟡   | Partial support      |
|   ⚫   | Planned              |
|   🔵   | Compatible by design |
|   🟣   | Works, "fun idea"    |

* 🟢 **Idempotent:** Multiple invocations result in the goal outcome.
* 🟢 **Clean:** Every item creation is paired with how it is cleaned up.
* 🟢 **Understandable:** Progress is shown at an understandable level of detail.
* 🔵 **Understandable:** Error reporting is compatible with [`miette`].
* 🟢 **Interruptible:** Execution can be interrupted.
* 🟢 **Resumable:** Automation resumes where it was interrupted.
* 🟢 **Diffable:** States and diffs are serialized as YAML.
* 🟢 **Efficient:** Tasks are concurrently executed via [`fn_graph`].
* 🟢 **Namespaced:** Profile directories isolate environments from each other.
* 🟢 **Type Safe:** Items and parameters are defined in code, not configuration.

[`fn_graph`]: https://github.com/azriel91/fn_graph
[`miette`]: https://github.com/zkat/miette


### Roadmap

* 🟢 Define items to manage with automation.
* 🟢 Define dependencies between items.
* 🟢 Define "apply" logic.
* 🟢 Define "clean up" logic.
* 🟢 Discover current and goal states.
* 🟢 Define diff calculation between states.
* 🟢 Store and recall parameters across commands.
* 🟢 Diff states between multiple profiles.
* 🟢 Type-safe referential parameters -- specify usage of values generated during automation as parameters to subsequent items.
* 🟢 Cancel-safe interruption.
* 🟡 Feature-gated incremental functionality.
* 🟡 Off-the-shelf support for common items.
* 🟡 Dry run.
* 🟣 WASM support.
* 🟡 Web based UI with interactive graph.
* ⚫ Run command with subset of items.
* ⚫ Params specification: Read values from other flows.
* ⚫ Flow versions: Support migrating environment deployed using previous flow version.
* ⚫ Secure-by-design Support: Encrypted value storage, decrypted per execution / time based agent.
* ⚫ Tutorial for writing a software lifecycle management tool.
* ⚫ Built-in application execution methods -- CLI, web service.
* ⚫ `peace` binary for configuration based workflows.
* ⚫ Agent mode to run `peace` on servers (Web API invocation).

Further ideas:

* Back up current state.
* Restore previous state.
* Telemetry / metrics logging for analysis.

[`tokio-graceful-shutdown`]: https://docs.rs/tokio-graceful-shutdown/latest/tokio_graceful_shutdown/


## Examples

Examples are run using `--package` instead of `--example`, as each example is organized as its own crate.

<details><summary><code>download</code> example</summary>

```bash
cargo run --package $example_name --all-features

# e.g.
cargo build --package download --all-features
cargo run -q --package download --all-features -- init https://ifconfig.me ip.json

for cmd in status goal diff ensure ensure diff clean clean diff
do
    printf "=== ${cmd} ===\n"
    cargo run -q --package download --all-features -- --format text $cmd
    printf '\n'
done

# Look at metadata that Peace has saved
find .peace -type f -exec bash -c 'echo \# {}; cat {}; echo' \;

# Clean up the metadata directory
rm -rf .peace
```

### WASM

The `download` example can be built as a web assembly application using [`wasm-pack`]:

```bash
cd examples/download
wasm-pack build --target web
```

In the `examples/download` directory, start an [HTTP server], and open <http://localhost:8000/>:

```bash
python3 -m http.server 8000 # or
simple-http-server --nocache --port 8000 -i
```

[`wasm-pack`]: https://rustwasm.github.io/
[HTTP server]: https://crates.io/crates/simple-http-server

</details>

<details><summary><code>envman</code> example</summary>

1. Install the [`dioxus` CLI](https://crates.io/crates/dioxus-cli).

    ```bash
    cargo install --locked dioxus-cli --version "=0.8.0-alpha.4"
    ```

2. Build the `envman` example, either as a CLI tool that can also serve the
   web interface:

    ```bash
    dx build --package envman '@client' --web --no-default-features --features web '@server' --server --no-default-features --features cli
    ```

    or as a web server without the CLI commands:

    ```bash
    dx build --package envman --web
    ```

    Keep the quotes around `'@client'` and `'@server'`, because PowerShell
    removes the arguments without them. `dx build --server` does not build the
    browser side of the web interface, so the web page does not load.

3. Copy artifacts to a temporary directory:

    The server binary serves the web application from the `public` directory next
    to it.

    ```bash
    # Linux / OS X
    demo_dir=/tmp/demo/envman
    mkdir -p "${demo_dir}"
    cp -R ./target/dx/envman/debug/web/. "${demo_dir}"
    mv "${demo_dir}/server" "${demo_dir}/envman"
    ```

    ```powershell
    # Windows
    $demo_dir = "$env:TEMP\demo\envman"
    New-Item -ItemType Directory -Force $demo_dir
    Copy-Item -Recurse -Force .\target\dx\envman\debug\web\* $demo_dir
    Move-Item -Force "$demo_dir\server.exe" "$demo_dir\envman.exe"
    ```

4. Switch to the demo directory:

    ```bash
    # Linux / OS X
    cd /tmp/demo/envman
    ```

    ```powershell
    # Windows
    cd "$env:TEMP\demo\envman"
    ```

5. Make sure you have AWS credentials set up in `~/.aws/credentials`.

6. Run the appropriate `envman` commands:

    1. Initialize a project:

        ```bash
        # initialize a project to download from `azriel91/web_app`
        ./envman init --type development --flow deploy demo_1 azriel91/web_app 0.1.1
        ```

    2. Status / Goal / Diff:

        ```bash
        ./envman status
        ./envman goal
        ./envman diff
        ```

    3. Deploy / Clean

        ```bash
        ./envman deploy
        ./envman deploy --format json
        ./envman deploy --format none

        ./envman clean
        ./envman clean --format json
        ./envman clean --format none
        ```

    4. You can also interrupt the deploy/clean process.

7. Run the web interface, from a directory where a project has been
   initialized.

    With the CLI build, which listens on <http://127.0.0.1:7890>:

    ```bash
    ./envman web
    ```

    With the web server build, which listens on <http://127.0.0.1:8080>, or on
    the address in the `IP` and `PORT` environment variables:

    ```bash
    ./envman
    ```

    The web server build does not have the `init` command, so initialize the
    project with the CLI build first.


</details>


## License

Licensed under either of

* Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or https://www.apache.org/licenses/LICENSE-2.0)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or https://opensource.org/licenses/MIT)

at your option.


### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
