@pnpm_scripts = node -e "const p=require('./package.json'); console.log(Object.keys(p.scripts||{}).join('\n'))"
@pnpm_workspace = node -e "const p=require('./package.json'); console.log((p.workspaces||[]).map(x=>typeof x==='string'?x:x.path).join('\n'))"
@pnpm_packages = pnpm list --depth -1 --parseable 2>/dev/null | sed '1d'
@pnpm_store = pnpm store path 2>/dev/null

pnpm : Fast, disk-efficient JavaScript package manager
 > Manage dependencies, workspaces, package scripts, registries, lockfiles, and project configuration.
 = pnpm <command> [options]
 -v,--version : Show pnpm version
 -h,--help : Display help information
 --dir @dirs : Run command in a different directory
 -C @dirs : Change working directory
 --filter @pnpm_packages : Select workspace packages
 --workspace-root : Run command at workspace root
 --recursive : Run command in every workspace package
 -r : Recursive execution
 --reporter @none : Set output reporter
 --silent : Suppress output
 --offline : Use only cached packages
 --prefer-offline : Prefer cached packages
 --ignore-scripts : Skip lifecycle scripts
 --no-frozen-lockfile : Allow lockfile updates

 install : Install project dependencies
  > Install all dependencies declared in package.json and update node_modules according to the pnpm lockfile.
  = pnpm install [options]
  -D,--save-dev @none : Add as development dependency
  -P,--save-prod @none : Add as production dependency
  -O,--save-optional @none : Add as optional dependency
  --frozen-lockfile : Fail if lockfile needs updating
  --lockfile-only : Update lockfile without installing packages
  --offline : Install from local store only
  --prefer-offline : Prefer cached packages
  --ignore-scripts : Skip package lifecycle scripts
  --force : Force reinstall dependencies
  --prod : Install production dependencies only
  --dev : Install development dependencies only
  --no-optional : Skip optional dependencies

 add : Add dependencies to the project
  > Install one or more packages and save them to the selected dependency section in package.json.
  = pnpm add <package> [options]
  -D,--save-dev @none : Add development dependency
  -P,--save-prod @none : Add production dependency
  -O,--save-optional @none : Add optional dependency
  -E,--save-exact @none : Save exact package version
  -g,--global @none : Install globally
  --workspace @none : Add dependency to workspace root
  --filter @pnpm_packages : Select target workspace package
  --save-peer @none : Save as peer dependency
  --allow-build @none : Allow package build scripts

 remove : Remove project dependencies
  > Uninstall packages and remove their entries from package.json and the lockfile.
  = pnpm remove <package> [options]
  -D,--save-dev @none : Remove development dependency
  -g,--global @none : Remove global package
  --filter @pnpm_packages : Select workspace package
  --recursive : Remove from all workspace packages

 update : Update installed dependencies
  > Update packages within the version ranges specified in package.json.
  = pnpm update [package] [options]
  -i,--interactive @none : Choose updates interactively
  -L,--latest @none : Ignore version ranges and update to latest
  --recursive : Update workspace packages
  --filter @pnpm_packages : Select workspace packages
  --no-save @none : Do not update package.json
  --dry-run @none : Preview updates

 outdated : Check outdated dependencies
  > Display installed packages whose available versions differ from the requested versions.
  = pnpm outdated [package]
  -r,--recursive @none : Check all workspace packages
  --filter @pnpm_packages : Select workspace packages
  --long @none : Show detailed version information

 audit : Check dependency vulnerabilities
  > Scan project dependencies for known security vulnerabilities.
  = pnpm audit [options]
  --fix @none : Apply compatible vulnerability fixes
  --prod @none : Audit production dependencies only
  --dev @none : Audit development dependencies only
  --json @none : Output JSON
  --audit-level @none : Set minimum severity level

 run : Execute package scripts
  > Run scripts declared in the current package.json. Supports lifecycle hooks and script arguments.
  = pnpm run <script> [args]
  @pnpm_scripts : Available project scripts
  --if-present @none : Skip when script is missing
  --parallel @none : Run scripts concurrently
  --sequential @none : Run scripts sequentially
  --stream @none : Stream output from child processes
  --filter @pnpm_packages : Run scripts in selected workspace packages
  -r,--recursive @none : Run in all workspace packages
  -w,--workspace-root @none : Run at workspace root

 exec : Execute a command in project context
  > Run a shell command with access to project dependencies and the local node_modules/.bin directory.
  = pnpm exec <command> [args]
  --filter @pnpm_packages : Select workspace packages
  --recursive @none : Execute in every workspace package

 dlx : Download and execute a package temporarily
  > Fetch a package from the registry and run its binary without adding it as a project dependency.
  = pnpm dlx <package> [args]
  --package @none : Specify package to download
  --allow-build @none : Allow package build scripts

 start : Start application
  > Execute the start script from package.json.
  = pnpm start [args]

 test : Run project tests
  > Execute the test script from package.json.
  = pnpm test [args]

 build : Build project
  > Execute the build script from package.json.
  = pnpm build [args]

 dev : Start development environment
  > Execute the dev script from package.json.
  = pnpm dev [args]

 preview : Preview production build
  > Execute the preview script from package.json.
  = pnpm preview [args]

 lint : Run code linting
  > Execute the lint script from package.json.
  = pnpm lint [args]

 format : Format project files
  > Execute the format script from package.json.
  = pnpm format [args]

 clean : Clean project build artifacts
  > Execute the clean script from package.json.
  = pnpm clean [args]

 list : List installed packages
  > Display the dependency tree, including package versions and dependency relationships.
  = pnpm list [package] [options]
  -D,--dev @none : Show development dependencies
  -P,--prod @none : Show production dependencies
  -O,--optional @none : Show optional dependencies
  --depth @none : Limit dependency tree depth
  --json @none : Output JSON
  --parseable @none : Output parseable paths
  -r,--recursive @none : List workspace dependencies

 why : Explain dependency installation
  > Show why a package is installed and which dependencies require it.
  = pnpm why <package> [options]
  -r,--recursive @none : Search all workspace packages
  --json @none : Output JSON

 import : Import another package manager lockfile
  > Convert an npm, Yarn, or other supported lockfile into pnpm-lock.yaml.
  = pnpm import

 prune : Remove unnecessary packages
  > Remove packages that are not required by the current project.
  = pnpm prune [options]
  --prod @none : Remove development dependencies
  --no-optional @none : Remove optional dependencies

 rebuild : Rebuild packages
  > Re-run lifecycle scripts for installed dependencies.
  = pnpm rebuild [package]
  --recursive @none : Rebuild workspace packages
  --pending @none : Rebuild packages with pending builds

 deploy : Deploy a workspace package
  > Create a portable deployment directory containing a package and its production dependencies.
  = pnpm deploy <target-directory>
  --filter @pnpm_packages : Select deployment package
  --prod @none : Include production dependencies only

 patch : Prepare a package for modification
  > Extract a dependency into a temporary directory so its source can be modified.
  = pnpm patch <package>@<version>

 patch-commit : Commit a package patch
  > Save modifications from a pnpm patch directory as a persistent package patch.
  = pnpm patch-commit <patch-directory>

 store : Manage pnpm's content-addressable package store
  > Inspect, maintain, and configure the local package store.
  = pnpm store <command>
  path : Show store directory
  status : Check store consistency
  prune : Remove unreferenced packages
  add @none : Add packages to the store

 config : Manage pnpm configuration
  > Read, modify, and remove pnpm configuration values.
  = pnpm config <command>
  get @none : Read configuration
  set @none : Set configuration
  delete @none : Delete configuration
  list : List configuration
  --global @none : Use global configuration

 setup : Configure pnpm environment
  > Configure the system to use pnpm, including shell environment and global package directories.
  = pnpm setup

 self-update : Update pnpm itself
  > Update the pnpm package manager to a newer version.
  = pnpm self-update [version]
  --global @none : Update global pnpm installation

 env : Manage Node.js environments
  > Manage Node.js versions and environment configuration supported by pnpm.
  = pnpm env <command>
  use @none : Install and use a Node.js version
  list : List available Node.js versions
  remove @none : Remove a Node.js version
  --global @none : Manage global Node.js installation

 publish : Publish package to registry
  > Publish the current package to a configured npm-compatible registry.
  = pnpm publish [options]
  --tag @none : Set distribution tag
  --access @none : Set package access
  --dry-run @none : Preview publication
  --no-git-checks @none : Skip Git checks
  --otp @none : One-time password
  --recursive @none : Publish workspace packages

 pack : Create package archive
  > Create a compressed package archive suitable for distribution.
  = pnpm pack [options]
  --pack-destination @dirs : Set output directory
  --json @none : Output JSON

 login : Authenticate with package registry
  > Authenticate against the configured npm-compatible registry.
  = pnpm login [options]
  --registry @none : Specify registry

 logout : Sign out from package registry
  > Remove authentication credentials for the configured registry.
  = pnpm logout

 whoami : Show authenticated registry user
  > Display the username associated with the current registry authentication.
  = pnpm whoami [options]
  --registry @none : Specify registry

 view : Inspect package registry metadata
  > Display package information such as versions, dependencies, and distribution tags.
  = pnpm view <package> [field]
  versions : List published versions
  dist-tags : Show distribution tags
  dependencies : Show dependencies
  devDependencies : Show development dependencies
  peerDependencies : Show peer dependencies
  --json @none : Output JSON

 info : Show package information
  > Display metadata about a package from the configured registry.
  = pnpm info <package> [field]

 store-dir : Show package store location
  > Display the configured content-addressable store directory.
  = pnpm store path

 completion : Generate shell completion script
  > Generate shell completion definitions for the current shell.
  = pnpm completion <shell>

 help : Display command help
  > Show usage information for pnpm and its subcommands.
  = pnpm help [command]