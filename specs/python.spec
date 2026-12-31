uv : Fast Python package and project manager
 > Manage Python environments, dependencies, tools, and scripts.
 = uv <command> [options]
 run @files : Run a command or script in the project environment
  > Execute a Python script or tool inside the managed project environment.
  = uv run <script|cmd>
 sync : Update the project's environment from lockfile
  > Update the virtual environment to match the project lockfile.
  = uv sync
 lock : Update the project's lockfile
 add : Add dependencies to the project
  > Install a package and update pyproject.toml and uv.lock.
  = uv add <package>
  --dev : Add to development dependencies
 remove : Remove dependencies from the project
 init : Create a new Python project
 venv : Create a virtual environment
  > Create an isolated Python environment rapidly.
  = uv venv [path]
 pip : Manage packages with a pip-compatible interface
  > Drop-in fast pip interface for installing, compiling, and inspecting packages.
  = uv pip install|list|compile
  install,uninstall,list,freeze,show : Pip subcommand
 python : Manage Python versions
  list,install,pin,find : Python version action
 tool : Run and install Python CLI tools
  > Run or install isolated Python command-line tools.
  = uv tool run|install
  run,install,uninstall,list,upgrade : Tool action

pytest : Python testing framework
 -v,--verbose : Increase verbosity
 -s : Disable output capturing (show prints)
 -x,--exitfirst : Exit instantly on first error or failed test
 -k @none : Only run tests matching expression
 --lf,--last-failed : Rerun only tests that failed last time
 --cov : Measure code coverage

ruff : Fast Python linter and formatter
 check @files : Run Ruff linter on files or directories
  --fix : Attempt to automatically fix lint violations
  --watch : Run in watch mode
 format @files : Run Ruff formatter on files or directories
  --check : Check if files are formatted without modifying
