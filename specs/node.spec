@npm = python3 -c "import json;print(*json.load(open('package.json')).get('scripts',{}),sep='\n')" 2>/dev/null

npm : Node.js package manager
 > Manage dependencies, scripts, packages, and registries.
 = npm <command> [options]
 -v,--version : Show npm version

 install : Install dependencies
  = npm install [package]
  --save-dev @none : Add development dependency
  --save @none : Add production dependency
  --save-optional @none : Add optional dependency
  --save-exact @none : Save exact version
  --global @none : Install globally
  --ignore-scripts : Skip lifecycle scripts
  --legacy-peer-deps : Use legacy peer dependency resolution

 ci : Clean install dependencies
  --ignore-scripts : Skip lifecycle scripts
  --omit @none : Omit dependency type

 uninstall : Remove packages
 update : Update dependencies
 outdated : Check outdated dependencies
 audit : Check dependency vulnerabilities
  fix : Fix vulnerabilities
 exec : Execute package binary
 run @npm : Run project script
 test : Run tests
 start : Start application
 init : Initialize project
 publish : Publish package
 pack : Create package archive
 view : Inspect registry package
 search : Search packages
 list : List installed packages
  --depth @none : Limit dependency tree depth
  --global : List global packages
 config : Manage configuration
  get @none : Get configuration value
  set @none : Set configuration value
  delete @none : Delete configuration value
 cache : Manage package cache
  clean : Clear cache
  verify : Verify cache
 login : Authenticate with registry
 logout : Sign out from registry
 whoami : Show authenticated user

yarn : Node.js package manager
 > Manage dependencies, scripts, and workspaces with Yarn.
 = yarn <command> [options]
 -v,--version : Show Yarn version

 install : Install dependencies
 add : Add dependencies
  -D,--dev : Add development dependency
  -P,--peer : Add peer dependency
  -O,--optional : Add optional dependency
  -E,--exact : Save exact version
  -W,--ignore-workspace-root-check : Add to workspace root
 remove : Remove dependencies
 upgrade : Upgrade dependencies
  --latest : Upgrade to latest versions
 outdated : Check outdated dependencies
 run @npm : Run project script
 exec : Execute package binary
 dlx : Download and execute package
 test : Run tests
 start : Start application
 build : Build project
 info : Show package information
 why : Explain dependency installation
 list : List installed packages
 cache : Manage package cache
  clean : Clear cache
  dir : Show cache directory
 config : Manage configuration
 global : Manage global packages
 workspace : Manage workspaces
 workspaces : Manage all workspaces
 publish : Publish package
 pack : Create package archive
 login : Authenticate with registry
 logout : Sign out from registry
 whoami : Show authenticated user