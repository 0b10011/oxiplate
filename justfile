default:
    @echo '`just` expects a command name after it.'
    @echo '`just watch dev` will format code, run checks and tests, and generate coverage every time a file is changed.'
    @echo '`just --list` will list all available commands.'

# Watch files for changes and run the provided `just` command when there's a change. Typically used as `just watch dev`.
[group("~Common Commands~")]
watch +commands:
    watchexec just {{ commands }}

# Format code, run tests, generate coverage, and run clippy. Typically used via `just watch dev`.
[group("~Common Commands~")]
dev: format check coverage clippy-strict expansion-tests doc-strict

# Build documentation for libraries, allowing warnings.
[group("~Common Commands~")]
doc:
    cargo doc --locked --lib --no-deps

# Build documentation for libraries, denying warnings.
[group("~Common Commands~")]
doc-strict:
    RUSTDOCFLAGS='-D warnings' cargo doc --locked --lib --no-deps

# Generate the book and open in your default browser.
[group("~Common Commands~")]
book:
    mdbook serve --open

# Generate the book.
[group("Build")]
book-build:
    mdbook build

# Update expected output for broken and expansion tests to the current output.
[group("~Common Commands~")]
update-test-output: format clippy-strict rebuild-config-test-crates
    #!/bin/bash

    # Update broken test results
    TRYBUILD=overwrite just run-against-broken "cargo test --locked"

    # Update config test output
    if ls ./oxiplate-derive/tests/config/crates/*/tests/broken/*.stderr &>/dev/null
    then
        cp ./oxiplate-derive/tests/config/crates/*/tests/broken/*.stderr ./oxiplate-derive/tests/config/tests/
    fi

    # Update expansion test results
    OXIP_EXPANSION=overwrite cargo test --locked --test expansion --features better-errors --no-fail-fast -- --ignored || true

    # Run clippy tests and update results
    just clippy-tests || true
    if ls ./oxiplate-derive/tests/clippy/crate/actual/*.stderr &>/dev/null
    then
        mv ./oxiplate-derive/tests/clippy/crate/actual/*.stderr ./oxiplate-derive/tests/clippy/crate/expected/
    fi

    echo "Test output updated successfully!"

# Rebuild test crates for config
[group("Build")]
rebuild-config-test-crates:
    cargo run --bin oxiplate-derive-test-config
    cargo update --workspace

# Run book tests.
[group("Test")]
book-tests:
    cargo build --package oxiplate --target-dir target/book/
    RUSTUP_TOOLCHAIN="nightly-2026-12-06" CARGO_MANIFEST_DIR=`pwd`/book/lib mdbook test \
        --library-path "$(find ./target/book/debug/build -name out -type d | paste -sd ',' -)"

# Format code.
[group("Build")]
format: && (format-broken "rustfmt")
    cargo fmt

# Check if code is formatted properly. Use `just format` to format automatically.
[group("Checks")]
format-check: && (format-broken "rustfmt --check")
    cargo fmt --check

# Format Rust files in each `/broken/` directory
[private]
[group("Lint")]
format-broken command:
    find -type d -name broken -print0 | xargs -0 -I{} find '{}' -name '*.rs' -print0 | xargs -0 -n 999 {{ command }}

# Run `cargo clippy` against all packages with all features turned on.
[group("Checks")]
clippy: check
    cargo clippy --locked --workspace --features oxiplate/better-errors,oxiplate-derive/better-errors

# Run `cargo clippy` against all packages and various combinations of features, denying warnings.
[group("Checks")]
clippy-strict: check-strict \
    (clippy-features "--workspace" "oxiplate/better-errors,oxiplate-derive/better-errors") && \
    (clippy-features "--workspace" "oxiplate/better-internal-errors,oxiplate-derive/better-internal-errors") \
    (clippy-features "--workspace" "oxiplate/external-template-spans,oxiplate-derive/external-template-spans") \
    (clippy-features "--workspace" "oxiplate/config,oxiplate-derive/config") \
    (clippy-features "--workspace" "oxiplate/fast-escape-ints,oxiplate-traits/fast-escape-ints") \
    (clippy-features "--workspace" "oxiplate/built-in-escapers,oxiplate-derive/built-in-escapers") \
    (clippy-features "--workspace" "oxiplate/_unreachable,oxiplate-derive/_unreachable")\
    (clippy-features "--package oxiplate-derive" "oxiplate-derive/better-errors") \
    (clippy-features "--package oxiplate-derive" "oxiplate-derive/better-internal-errors") \
    (clippy-features "--package oxiplate-derive" "oxiplate-derive/external-template-spans") \
    (clippy-features "--package oxiplate-derive" "oxiplate-derive/config") \
    (clippy-features "--package oxiplate-derive" "oxiplate-derive/_unreachable")
    cargo clippy --locked --workspace -- -Dwarnings
    cargo clippy --locked --workspace --no-default-features -- -Dwarnings

[private]
clippy-features options features:
    cargo clippy --locked {{ options }} --no-default-features --features {{ features }} -- -Dwarnings

# Run check against all packages.
[group("Test")]
check: (run-against-stable "cargo check --locked" "") (run-against-unstable "cargo check --locked" "")

# Run check against all packages, denying warnings.
[group("Test")]
check-strict: (run-against-stable "CARGO_BUILD_WARNINGS=deny RUSTFLAGS='-D warnings' cargo check --locked" "") (run-against-unstable "CARGO_BUILD_WARNINGS=deny RUSTFLAGS='-D warnings' cargo check --locked" "")

# Check dependencies for licenses, bans, and sources
[group("Test")]
check-deps toolchain="": (cargo toolchain 'deny check licenses bans sources')

# Run tests without coverage.
[group("Test")]
test: (run-against-all "cargo test --locked") \
    build-no-std (run-against-libs "cargo test --locked --doc") \
    book-tests \
    expansion-tests \
    clippy-tests

# Run stable tests against specified toolchain (target triples not supported).
[group("Test")]
[arg("toolchain", pattern='(stable|beta|nightly|\d+\.\d+(\.\d+)?(-beta(\.\d+)?)?)(-\d{4}-\d{2}-\d{2})?')]
test-toolchain toolchain: && (run-against-stable f"cargo +{{ toolchain }} test --locked") (build-no-std toolchain)
    @echo "Running tests against {{ toolchain }} toolchain..."

# Run stable tests against `rust-version` listed in `/Cargo.toml`.
[group("Test")]
test-msrv: (test-toolchain `just get-msrv`)

# Build `oxiplate` against a target with no `std`
[group("Build")]
[arg("toolchain", pattern='((stable|beta|nightly|\d+\.\d+(\.\d+)?(-beta(\.\d+)?)?)(-\d{4}-\d{2}-\d{2})?)?')]
build-no-std toolchain="":
    RUSTFLAGS='-D warnings' cargo{{ if toolchain != "" { ' +' + toolchain } else { '' } }} build --locked --target=x86_64-unknown-none --package oxiplate

[private]
get-msrv toolchain="":
    @cargo{{ if toolchain != "" { ' +' + toolchain } else { '' } }} metadata --no-deps --format-version 1 \
    | jq --join-output '.packages[] | select(.name == "oxiplate") | .rust_version'

# Build HTML and LCOV reports from running tests with coverage.
[group("Test")]
coverage: coverage-lcov coverage-html

# Build LCOV report from running tests with coverage.
[group("Test")]
coverage-lcov: coverage-no-report
    [ -d target/test-coverage ] || mkdir target/test-coverage
    cargo llvm-cov report --lcov --output-path target/test-coverage/lcov.info

# Build HTML report from running tests with coverage.
[group("Test")]
coverage-html: coverage-no-report
    # `coverage-no-report` results in the default output directory
    # being deleted almost immediately,
    # so the coverage report isn't readable until all of the tests finish.
    # This will build the report in that directory,
    # delete the final directory if it exists,
    # and then move the report to its final directory in a quick `mv` command.
    # This ensures the report continues to be readable
    # even if tests are running or fail.
    cargo llvm-cov report --html
    if [ -d target/test-coverage/html/ ]; then rm -r target/test-coverage/html/; fi
    mv target/llvm-cov/html/ target/test-coverage/html/

# Build LCOV report for each package from running tests with coverage.
[group("Test")]
coverage-lcov-packages: coverage-no-report \
    (coverage-lcov-package "oxiplate" "oxiplate-derive|oxiplate-traits") \
    (coverage-lcov-package "oxiplate-derive" "oxiplate|oxiplate-traits") \
    (coverage-lcov-package "oxiplate-traits" "oxiplate|oxiplate-derive")

[private]
[group("Test")]
coverage-lcov-package package other-packages: coverage-no-report
    cargo llvm-cov report --ignore-filename-regex "^$PWD/({{ other-packages }})/" --lcov --output-path target/test-coverage/{{ package }}.lcov

# Run tests with coverage without building a report. Typically used with `cargo llvm-cov report`.
[group("Test")]
coverage-no-report: clean-coverage \
    (run-against-all "cargo llvm-cov --no-report --locked --no-rustc-wrapper") \
    (run-against-libs "cargo llvm-cov --no-report --locked --no-rustc-wrapper --doc")
    cargo test --package oxiplate-derive --test clippy -- --ignored

[group("Test")]
expansion-tests:
    cargo test --locked --test expansion --features better-errors -- --ignored

[group("Test")]
clippy-tests: (cargo '' 'test --package oxiplate-derive --test clippy -- --ignored')

[private]
clean-coverage:
    cargo llvm-cov clean --workspace

[private]
run-against-libs command test-arguments="":
    {{ command }} --package oxiplate-derive -- {{ test-arguments }}
    {{ command }} --workspace \
        --exclude oxiplate-derive \
        --exclude oxiplate-derive-test-config-* \
        --exclude oxiplate-derive-test-unreachable \
        --exclude oxiplate-derive-test-unreachable-stable \
        --exclude oxiplate-test-better-errors \
        --exclude oxiplate-test-fast-escape-type-priority \
        --exclude oxiplate-test-file-extension-inferrence-off \
        --exclude oxiplate-test-slow-escape-ints \
        --exclude oxiplate-test-unreachable \
        --exclude oxiplate-test-unreachable-config \
        --exclude oxiplate-test-unreachable-stable \
        --exclude oxiplate-test-unreachable-template-dir-absolute \
        -- {{ test-arguments }}

[private]
run-against-all command test-arguments="": (run-against-stable command test-arguments) (run-against-unstable command test-arguments) check-strict (run-against-broken command)

# Tests that can be run against the MSRV in `/Cargo.toml`
# and the nightly specified in `/rust-toolchain.toml`.
[private]
run-against-stable command test-arguments="": (run-against-libs command test-arguments)
    {{ command }} --package oxiplate-test-fast-escape-type-priority -- {{ test-arguments }}
    {{ command }} --package oxiplate-test-slow-escape-ints -- {{ test-arguments }}

# Tests requiring unstable features that cannot be run against the MSRV.
[private]
run-against-unstable command test-arguments="":
    {{ command }} --package oxiplate-test-better-errors -- {{ test-arguments }}
    {{ command }} --package oxiplate-test-unreachable -- {{ test-arguments }}
    {{ command }} --package oxiplate-test-unreachable-config -- {{ test-arguments }}
    {{ command }} --package oxiplate-test-unreachable-stable -- {{ test-arguments }}
    {{ command }} --package oxiplate-test-unreachable-template-dir-absolute -- {{ test-arguments }}
    {{ command }} --package oxiplate-test-file-extension-inferrence-off -- {{ test-arguments }}
    {{ command }} --package oxiplate-derive-test-config-* -- {{ test-arguments }}
    {{ command }} --package oxiplate-derive-test-unreachable -- {{ test-arguments }}
    {{ command }} --package oxiplate-derive-test-unreachable-stable -- {{ test-arguments }}

# Tests for broken compilations.
[private]
run-against-broken command: (run-against-libs f"{{ command }} --test broken --features external-template-spans" "--ignored") (run-against-unstable f"{{ command }} --test broken" "--ignored")

# Initial setup. Run once to install all necessary binaries. Run again to ensure they are all up-to-date.
[group("Setup"), group("~Common Commands~")]
setup: setup-dev setup-expansion setup-coverage setup-book

# Initial setup for general development.
[group("Setup")]
setup-dev: (cargo-install '' 'just@1.59.0 watchexec-cli@2.3.2')

# Initial setup for expansion tests and debugging.
[group("Setup")]
setup-expansion: (cargo-install '' 'cargo-expand@1.0.127')
    rustup component add rustfmt

# Initial setup for test coverage.
[group("Setup")]
setup-coverage: (cargo-install '' 'cargo-llvm-cov@0.9.1')
    rustup component add llvm-tools-preview

# Initial setup for generating the book.
[group("Setup")]
setup-book: (cargo-install '' 'mdbook@0.5.4')

[private]
[arg("toolchain", pattern='((stable|beta|nightly|\d+\.\d+(\.\d+)?(-beta(\.\d+)?)?)(-\d{4}-\d{2}-\d{2})?)?')]
cargo-install toolchain packages: (cargo toolchain f'install --locked {{ packages }}')

[private]
[arg("toolchain", pattern='((stable|beta|nightly|\d+\.\d+(\.\d+)?(-beta(\.\d+)?)?)(-\d{4}-\d{2}-\d{2})?)?')]
cargo toolchain command:
    cargo{{ if toolchain != "" { ' +' + toolchain } else { '' } }} {{ command }}
