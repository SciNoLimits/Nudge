@toolchain = rustup toolchain list 2>/dev/null | awk '{print $1}'
@target = rustup target list --installed 2>/dev/null
@cargobin = sed -n 's/^name *= *"\([^"]*\)"/\1/p' Cargo.toml 2>/dev/null

cargo : Rust package manager
 build : Compile the current package
  --release : Build in release mode with optimizations
  --bin @cargobin : Build only the specified binary
  --all-targets : Build all targets
  --features @none : Space or comma separated features
 run : Run a binary or example of the local package
  --release : Run in release mode
  --bin @cargobin : Name of the bin target to run
 test : Execute all unit and integration tests
  --release : Run tests in release mode
  -- --nocapture : Show stdout from passing tests
 check : Analyze the current package without building
 clippy : Catch common mistakes with Clippy lints
  --fix : Automatically apply Clippy suggestions
 fmt : Format all bin and lib files with rustfmt
  --check : Run in check mode without modifying files
 add : Add dependencies to Cargo.toml
  --dev : Add as development dependency
  --features @none : Features to activate
 remove : Remove dependencies from Cargo.toml
 update : Update dependencies in Cargo.lock
 clean : Remove the target directory
 doc : Build this package's documentation
  --open : Open the docs in a browser
 new @none : Create a new cargo package
 init : Create a new cargo package in an existing directory
 install : Install a Rust binary
  --path @dirs : Install from a local path

rustup : Rust toolchain installer
 update : Update Rust toolchains and rustup
 default @toolchain : Set the default toolchain
 toolchain : Modify or query installed toolchains
  list,install,uninstall : Toolchain action
 target : Modify a toolchain's supported targets
  list,add,remove @target : Target action
 component : Modify a toolchain's installed components
  list,add,remove : Component action
 show : Show the active and installed toolchains
