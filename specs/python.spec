@conda = conda env list 2>/dev/null | awk '!/^#/{if ($1 != "") print $1}'

python,python3 : Python interpreter
 -m : Run module
 -V,--version : Show version
 -c : Execute command
 -i : Interactive mode
 -O : Optimize bytecode
 -B : Disable bytecode writing

uv : Fast Python package and project manager
 > Manage Python environments, dependencies, tools, and scripts.
 = uv <command> [options]

 run : Run a command or script
  > Execute a Python script, module, or tool inside the project environment.
  = uv run <command>

 sync : Sync project environment
  > Update the virtual environment from the project lockfile.
 lock : Update project lockfile
 add : Add project dependencies
  > Add a package and update pyproject.toml and uv.lock.
  --dev : Add development dependency
 remove : Remove project dependencies
 init : Create a new Python project
 venv : Create a virtual environment
  > Create an isolated Python environment.
  = uv venv [path]

 pip : Manage packages
  > Use a pip-compatible interface for installing and inspecting packages.
  = uv pip <command>
  install : Install packages
  uninstall : Remove packages
  list : List installed packages
  freeze : Export installed packages
  show : Show package details
  compile : Compile requirements
  sync : Sync environment from requirements

 python : Manage Python versions
  list : List available Python versions
  install : Install Python version
  pin : Pin project Python version
  find : Find Python installation

 tool : Manage Python CLI tools
  > Run and install tools in isolated environments.
  = uv tool <command>
  run : Run tool temporarily
  install : Install tool
  uninstall : Remove tool
  list : List installed tools
  upgrade : Upgrade installed tools

pip,pip3 : Python package manager
 install : Install packages
 uninstall : Remove packages
 list : List installed packages
 show : Show package details
 freeze : Export installed packages
 check : Verify dependencies
 download : Download packages
 wheel : Build wheels
 cache : Manage package cache

venv : Python virtual environments
 create : Create environment

conda : Environment and package manager
 activate @conda : Activate environment
 deactivate : Deactivate environment
 create : Create environment
 install : Install packages
 remove : Remove packages
 update : Update packages
 list : List packages
 search : Search packages
 info : Show information
 run : Run command
 env : Environment management

pytest : Python testing framework
 > Discover and run Python tests.
 = pytest [options] [path]
 -v,--verbose : Increase verbosity
 -q,--quiet : Reduce output
 -s : Disable output capturing
 -x,--exitfirst : Stop after first failure
 --maxfail : Maximum failures
 -k @none : Filter tests by expression
 -m @none : Filter tests by marker
 --lf,--last-failed : Rerun failed tests
 --ff,--failed-first : Run failed tests first
 --collect-only : Collect tests without running
 --tb : Traceback format
 --cov : Measure code coverage (pytest-cov)

ruff : Python linter and formatter
 > Check code quality and format Python files.
 = ruff <command> [options]
 check @files : Run linter
  --fix : Automatically fix violations
  --diff : Show proposed fixes
  --watch : Run in watch mode
  --select @none : Select rule codes
  --ignore @none : Ignore rule codes
  --statistics : Show violation statistics

 format @files : Format Python files
  --check : Check formatting without modifying
  --diff : Show formatting differences
  --line-length @none : Set line length