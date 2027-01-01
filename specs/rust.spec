@toolchain = rustup toolchain list 2>/dev/null | awk '{print $1}'
@target = rustup target list --installed 2>/dev/null
@cargobin = sed -n 's/^name *= *"\([^"]*\)"/\1/p' Cargo.toml 2>/dev/null

cargo : Rust package manager
 > Build, check, test, lint, and manage Rust crates and workspaces.
 = cargo <command> [options]

 build : Compile the current package
  > Compile local packages and all dependencies.
  = cargo build [options]
  --release : Build in release mode
  --bin @cargobin : Build specific binary
  --all-targets : Build all targets
  --all-features : Enable all features
  --features @none : Enable selected features
  --target @target : Specify compilation target
  --workspace : Build workspace packages
  --locked : Require Cargo.lock to remain unchanged
  --offline : Build without network access

 run : Run a binary or example
  > Compile and execute a binary target.
  = cargo run [options] [-- args]
  --release : Run in release mode
  --bin @cargobin : Select binary
  --example @none : Run example
  --features @none : Enable features
  --target @target : Specify compilation target
  -- : Pass arguments to executable

 test : Execute tests
  > Compile and run unit, integration, and documentation tests.
  = cargo test [filter] [options]
  --release : Run tests in release mode
  --all-targets : Test all targets
  --all-features : Enable all features
  --features @none : Enable selected features
  --workspace : Test workspace packages
  --doc : Run documentation tests
  --no-run : Compile tests without executing
  -- --nocapture : Show test output
  -- --test-threads @none : Set test thread count

 check : Analyze package without building final binaries
  > Quickly verify types and borrow checking.
  = cargo check [options]
  --all-targets : Check all targets
  --all-features : Enable all features
  --features @none : Enable selected features
  --workspace : Check workspace packages
  --target @target : Specify compilation target

 clippy : Run Rust lints
  > Catch common mistakes and improve code quality.
  = cargo clippy [options]
  --fix : Automatically apply suggestions
  --all-targets : Check all targets
  --all-features : Enable all features
  --features @none : Enable selected features
  -- -D warnings : Treat warnings as errors

 fmt : Format Rust source
  > Format all Rust files using rustfmt.
  = cargo fmt [options]
  --check : Check formatting without modifying
  --all : Format all workspace packages
  -- --check : Check rustfmt output

 add : Add dependencies
  > Add crates to Cargo.toml.
  = cargo add <crate>
  --dev : Add development dependency
  --build : Add build dependency
  --optional : Add optional dependency
  --features @none : Enable crate features
  --rename @none : Rename dependency
  --no-default-features : Disable default features

 remove : Remove dependencies
  > Remove dependencies from Cargo.toml.
  = cargo remove <crate>
  --dev : Remove development dependency
  --build : Remove build dependency
  --optional : Remove optional dependency

 update : Update dependencies
  > Update dependencies in Cargo.lock.
  = cargo update [crate]
  --workspace : Update workspace dependencies
  --dry-run : Preview updates
  --precise @none : Select precise version
  --aggressive : Update dependencies aggressively

 tree : Display dependency tree
  > Show dependency relationships.
  = cargo tree [options]
  -i,--invert @none : Show reverse dependency tree
  -d,--duplicates : Show duplicate dependencies
  -e,--edges @none : Select dependency edges
  --depth @none : Limit tree depth
  --all-features : Enable all features
  --features @none : Select features
  --workspace : Show workspace dependencies

 search : Search crates.io
  > Search for published Rust crates.
  = cargo search <query>
  --limit @none : Limit search results

 info : Show crate information
  > Display metadata about a crate.
  = cargo info <crate>
  --verbose : Show detailed information

 fetch : Download dependencies
  > Download dependencies without building.
  = cargo fetch [options]
  --locked : Require Cargo.lock
  --target @target : Fetch target-specific dependencies

 clean : Remove build artifacts
  > Delete the target directory.
  = cargo clean
  --release : Remove release artifacts
  --doc : Remove documentation artifacts

 doc : Build documentation
  > Generate documentation for the current package.
  = cargo doc [options]
  --open : Open documentation in browser
  --no-deps : Skip dependency documentation
  --document-private-items : Include private items
  --all-features : Enable all features

 bench : Run benchmarks
  > Execute benchmark targets.
  = cargo bench [options]
  --bench @none : Select benchmark
  --no-run : Compile without executing

 new @none : Create a new Cargo package
  > Create a new Rust project.
  = cargo new <path>
  --lib : Create library package
  --bin : Create binary package
  --vcs @none : Select version control system
  --name @none : Set package name

 init @dirs : Initialize existing directory
  > Create a Cargo package in an existing directory.
  = cargo init [path]
  --lib : Create library package
  --bin : Create binary package
  --vcs @none : Select version control system
  --name @none : Set package name

 install : Install Rust binaries
  > Install executable crates.
  = cargo install <crate>
  --version @none : Install specific version
  --root @dirs : Installation directory
  --path @dirs : Install from local path
  --git @none : Install from Git repository
  --locked : Use locked dependencies
  --force : Force reinstall

 package : Package crate
  > Create a distributable crate archive.
  = cargo package
  --list : List packaged files
  --no-verify : Skip package verification
  --allow-dirty : Allow uncommitted changes

 publish : Publish crate
  > Publish a package to crates.io.
  = cargo publish [options]
  --dry-run : Validate without publishing
  --allow-dirty : Allow uncommitted changes
  --token @none : Specify registry token
  --registry @none : Select registry

 metadata : Display package metadata
  > Output package and workspace metadata.
  = cargo metadata [options]
  --format-version @none : Metadata format version
  --no-deps : Exclude dependency metadata
  --filter-platform @none : Filter target platform

 locate-project : Locate Cargo.toml
  > Find the current Cargo project manifest.
  = cargo locate-project
  --workspace : Locate workspace manifest
  --message-format @none : Output format

 verify-project : Verify project manifest
  > Check whether the project manifest is valid.
  = cargo verify-project

 generate-lockfile : Generate Cargo.lock
  > Generate a lockfile for dependencies.
  = cargo generate-lockfile

 rustc : Invoke Rust compiler
  > Pass arguments directly to rustc.
  = cargo rustc [options] [-- compiler-options]
  --release : Compile in release mode
  --bin @cargobin : Select binary
  --lib : Compile library

 rustdoc : Invoke Rust documentation compiler
  > Pass arguments directly to rustdoc.
  = cargo rustdoc [options]

 rustup : Rust toolchain installer
  > Install, update, and manage Rust toolchains and components.
  = rustup <command> [options]

 update : Update Rust toolchains
  > Update installed toolchains and rustup.
  = rustup update [toolchain]
  --no-self-update : Skip rustup update

 default @toolchain : Set default toolchain
  > Select the default Rust toolchain.
  = rustup default <toolchain>

 show : Show active configuration
  > Display active toolchain and environment information.
  = rustup show

 toolchain : Manage toolchains
  > Install, list, and remove Rust toolchains.
  = rustup toolchain <command>
  list : List installed toolchains
  install @none : Install toolchain
  uninstall @toolchain : Remove toolchain
  link @none : Link custom toolchain

 target : Manage compilation targets
  > Add or remove cross-compilation targets.
  = rustup target <command>
  list : List available targets
  add @none : Install target
  remove @target : Remove installed target

 component : Manage Rust components
  > Install and remove compiler tools and documentation.
  = rustup component <command>
  list : List components
  add @none : Install component
  remove @none : Remove component

 override @toolchain : Set directory toolchain
  > Override the default toolchain for the current directory.
  = rustup override <command>
  list : List overrides
  set @toolchain : Set override
  unset : Remove override

 run @toolchain : Run command with toolchain
  > Execute a command using a specific toolchain.
  = rustup run <toolchain> <command>

 which : Locate Rust executable
  > Find the path to a Rust toolchain executable.
  = rustup which <binary>

 doc : Open local Rust documentation
  > Open installed Rust documentation.
  = rustup doc [topic]
  --std : Open standard library documentation
  --book : Open Rust book
  --rust-by-example : Open Rust by Example

 self : Manage rustup
  > Manage the rustup installation itself.
  = rustup self <command>
  update : Update rustup
  uninstall : Uninstall rustup
  upgrade-data : Upgrade rustup data

 rust-analyzer : Rust language server
  > Run the Rust language server.
  = rust-analyzer [options]