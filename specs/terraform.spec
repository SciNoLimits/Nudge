@tf_workspace = terraform workspace list 2>/dev/null | sed 's/^[* ]*//'
@tf_state = terraform state list 2>/dev/null
@tf_modules = find . -maxdepth 3 -type f \( -name '*.tf' -o -name '*.tf.json' \) -printf '%h\n' 2>/dev/null | sort -u
@tf_vars = find . -maxdepth 3 -type f \( -name '*.tfvars' -o -name '*.tfvars.json' \) -printf '%p\n' 2>/dev/null | sort -u

terraform : Infrastructure as code
 > Provision, change, and manage infrastructure using declarative configuration, providers, modules, and state.
 = terraform <command> [options]
 version : Show Terraform version
  > Display the Terraform CLI and provider protocol versions.
  = terraform version
 init : Initialize working directory
  > Download providers and modules, configure the backend, and prepare the directory for Terraform operations.
  = terraform init [options]
  -upgrade : Upgrade provider and module selections
  -reconfigure : Reconfigure backend without migrating state
  -migrate-state : Migrate existing state to new backend
  -backend=false : Skip backend initialization
  -backend-config @files : Supply backend configuration
  -lockfile=readonly : Do not modify dependency lock file
 validate : Validate configuration
  > Check configuration syntax and internal consistency without accessing remote services.
  = terraform validate [options]
  -json : Output machine-readable diagnostics
  -no-color : Disable terminal colors
 fmt : Format configuration
  > Rewrite Terraform configuration into canonical formatting.
  = terraform fmt [path]
  -recursive : Format subdirectories
  -check : Check formatting without changing files
  -diff : Show formatting differences
  -write=false : Do not write changes
 plan : Preview infrastructure changes
  > Compare configuration with state and remote objects, then show proposed creates, updates, and deletes.
  = terraform plan [options]
  -out @files : Save execution plan
  -var @none : Set an input variable
  -var-file @tf_vars : Load variable values from a file
  -target @tf_state : Limit planning to a resource address
  -replace @tf_state : Force replacement of a resource
  -destroy : Plan resource destruction
  -refresh-only : Plan state refresh only
  -lock=false : Do not hold a state lock
  -parallelism @none : Limit concurrent operations
  apply : Apply infrastructure changes
  > Execute a saved plan or create and apply a new plan after interactive approval.
  = terraform apply [plan-file]
  -auto-approve : Skip interactive approval
  -var @none : Set an input variable
  -var-file @tf_vars : Load variable values from a file
  -target @tf_state : Limit apply to a resource address
  -replace @tf_state : Force resource replacement
  -refresh-only : Refresh state without changing infrastructure
  -lock=false : Disable state locking
  -parallelism @none : Limit concurrent operations
  destroy : Destroy managed infrastructure
  > Destroy resources managed by the current configuration. Review the plan carefully before approval.
  = terraform destroy [options]
  -auto-approve : Skip interactive approval
  -var @none : Set an input variable
  -var-file @tf_vars : Load variable values from a file
  -target @tf_state : Limit destruction to a resource address
  -lock=false : Disable state locking
  -parallelism @none : Limit concurrent operations
  show : Show state or saved plan
  > Inspect a current state snapshot or a saved plan in human-readable or JSON form.
  = terraform show [plan-file]
  -json : Output JSON representation
  -no-color : Disable terminal colors
  output : Show output values
  > Display root-module outputs from state, optionally selecting one output.
  = terraform output [name]
  -json : Output JSON
  -raw : Output raw string value
  -state @files : Read a specific state file
  providers : Show provider requirements
  > Show providers required by configuration and providers recorded in state.
  = terraform providers [options]
  lock : Update provider dependency selections
  > Update provider dependency lock information for selected platforms.
  = terraform providers lock [options]
  -platform @none : Target operating system and architecture
  -fs-mirror @dirs : Use filesystem mirror
  -net-mirror @none : Use network mirror
  state : Inspect and modify Terraform state
  > List, show, move, remove, and replace resource addresses recorded in state.
  = terraform state <subcommand> [options]
  list @tf_state : List resources in state
   > Display resource addresses currently tracked by the selected state.
   = terraform state list [address]
   -id @none : Filter by remote object ID
   -state @files : Select state file
  show @tf_state : Show a state resource
   > Print attributes for one resource instance in state.
   = terraform state show <address>
   -state @files : Select state file
  mv @tf_state : Move a resource address
   > Move an object to a new address in state, commonly after refactoring configuration.
   = terraform state mv <source> <destination>
   -dry-run : Preview the move
   -lock=false : Disable state locking
  rm @tf_state : Remove resource from state
   > Stop tracking an object without destroying the real infrastructure.
   = terraform state rm <address>
   -dry-run : Preview removal
   -lock=false : Disable state locking
  replace-provider : Replace provider source
   > Rewrite provider references recorded in state.
   = terraform state replace-provider <from> <to>
  pull : Download remote state
  push : Upload local state
   -force : Override lineage and serial checks
  -lock=false : Disable state locking
 workspace : Manage workspaces
  > Select isolated state instances within the same configuration and backend.
  = terraform workspace <subcommand>
  list : List workspaces
   > Show available workspaces; the current workspace is marked with an asterisk.
   = terraform workspace list
  show : Show current workspace
  new : Create workspace
   -state @files : Seed workspace from a state file
  select @tf_workspace : Switch workspace
  delete @tf_workspace : Delete workspace
   -force : Delete even if resources are tracked
  -orphan : Create workspace without copying current state
 graph : Render dependency graph
  > Output the dependency graph in DOT format for visualization tools.
  = terraform graph [options]
  -type @none : Select graph type
  -draw-cycles : Highlight dependency cycles
  get : Download modules
  > Download and update modules referenced by the configuration.
  = terraform get [options]
  -update : Check for module updates
  console : Interactive expression console
  > Evaluate Terraform expressions using the current configuration and state.
  = terraform console [options]
  -var @none : Set an input variable
  -var-file @tf_vars : Load variable values from a file
  taint @tf_state : Mark resource for replacement
  > Mark a resource instance as tainted so the next apply replaces it; prefer -replace with plan/apply in modern workflows.
  = terraform taint <address>
  untaint @tf_state : Remove taint from resource
  import @tf_state : Import existing infrastructure
  > Associate an existing remote object with a Terraform resource address.
  = terraform import [options] <address> <id>
  -var @none : Set an input variable
  -var-file @tf_vars : Load variable values from a file
  login : Authenticate to Terraform registry
  logout : Remove registry credentials
  force-unlock : Unlock state
   -force : Skip confirmation
  test : Run configuration tests
   -filter @files : Select test file
   -verbose : Show detailed test output
  -no-color : Disable colors
  -chdir @dirs : Run in another directory
  -help : Show help
