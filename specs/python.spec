uv : Fast Python package and project manager
 run @files : Run a command or script in the project environment
 sync : Update the project's environment from lockfile
 lock : Update the project's lockfile
 add : Add dependencies to the project
  --dev : Add to development dependencies
 remove : Remove dependencies from the project
 init : Create a new Python project
 venv : Create a virtual environment
 pip : Manage packages with a pip-compatible interface
  install,uninstall,list,freeze,show : Pip subcommand
 python : Manage Python versions
  list,install,pin,find : Python version action
 tool : Run and install Python CLI tools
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
