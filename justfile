# Shortcuts for the cargo commands in the developer guide and CI. Run `just` to list them.

set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-Command"]

# List the recipes.
[private]
default:
    @just --list

# Run the Rust test suite and gates (CI also runs check-packages and test-ts-codec).
[group('test')]
test-all:
    cargo xtask test

# Test the TypeScript codec against the conformance vectors.
[group('test')]
test-ts-codec:
    npm --prefix examples/extensions/ts-demo test

# Check the formatting, and the code with clippy.
[group('test')]
check-code:
    cargo xtask lint

# Test one crate, for example: just test-crate bones-engine-messages --all-features
[group('test')]
test-crate crate *args:
    cargo test -p {{crate}} {{args}}

# Build the .wasm extensions some tests load.
[group('test')]
build-test-extensions:
    cargo xtask fixtures

# Create a project with each starter extension and run its checks.
[group('test')]
test-starters:
    cargo xtask starters

# Check that every crate can be published: pack it and compile it from its archive. Uploads nothing.
[group('test')]
check-packages:
    cargo xtask check-packages

# Check that the generated files of crates/bones-engine-messages/wit/ are current.
[group('test')]
check-wit:
    cargo wit check

# Check agent-plugins/ against Agent Plugins 1.0.0.
[group('test')]
check-agent-plugins:
    cargo xtask plugins

# Fail if a commit in the range credits an AI tool.
[group('test')]
check-commit-authors range="origin/main..HEAD":
    cargo xtask check-commits {{range}}

# Warn if the range changes user-facing code but not the user guide.
[group('test')]
check-user-guide range="origin/main..HEAD":
    cargo xtask check-docs {{range}}

# Format the code.
[group('build')]
format:
    cargo fmt --all

# Check every prerequisite and say how to install what is missing.
[group('build')]
check-requirements:
    cargo xtask doctor

# List the Debian and Ubuntu packages a Linux build needs.
[group('build')]
list-linux-requirements:
    cargo xtask linux-packages

# List the examples.
[group('build')]
list-examples:
    cargo xtask example

# Build one example into its own dist/, for example: just build-example hello-demo
[group('build')]
build-example name:
    cargo xtask example {{name}}

# Bundle the developer tool into dist/.
[group('build')]
bundle-tools *args:
    cargo xtask dist {{args}}

# Update every generated file.
[group('update')]
update-all: update-wit update-schemas update-guide update-plugin-docs update-shipped-copies

# Update the generated files of the contract, crates/bones-engine-messages/wit/.
[group('update')]
update-wit:
    cargo wit update

# Update schemas/ from the types that read each format.
[group('update')]
update-schemas:
    cargo xtask schemas

# Update the user guide's generated blocks.
[group('update')]
update-guide:
    cargo xtask guide

# Update the bones-user plugin's references from the user guide.
[group('update')]
update-plugin-docs:
    cargo xtask plugin-docs

# Update the licence, extension.wit, and agent plugin files that crates ship.
[group('update')]
update-shipped-copies:
    cargo xtask copies

# Update the icons from an unpacked lucide-static npm package.
[group('update')]
update-icons package:
    cargo xtask lucide {{package}}

# Prepare or score an agent benchmark task; `list` names them.
[group('other')]
run-agent-benchmark *args:
    cargo xtask bench {{args}}
