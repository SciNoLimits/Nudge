@gopkgs = go list ./... 2>/dev/null

go : Go toolchain
 !test ./... : Test every package
 !mod tidy : Sync go.mod
 build @gopkgs : Compile packages
  -o @files : Output file
  -v : Show package names
  -race : Detect data races
 run @files : Compile and run
 test @gopkgs : Run tests
  -v : Verbose output
  -run @none : Filter by test name
  -cover : Show coverage
  -race : Detect data races
 mod : Manage modules
  init : Create go.mod
  tidy : Add and remove requirements
  download : Fetch modules
  vendor : Copy dependencies locally
 get @none : Add a dependency
 install @none : Install a program
 fmt @gopkgs : Format code
 vet @gopkgs : Report likely mistakes
 env : Show Go environment
 version : Show Go version
