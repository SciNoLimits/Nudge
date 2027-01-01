@helm_repos = helm repo list -o yaml 2>/dev/null | awk '/^[[:space:]]*name:/{print $2}'
@helm_releases = helm list --all --short 2>/dev/null
@helm_charts = helm search repo -o yaml 2>/dev/null | awk '/^[[:space:]]*name:/{print $2}'
@helm_contexts = kubectl config get-contexts -o name 2>/dev/null
@helm_namespaces = kubectl get namespaces -o jsonpath='{range .items[*]}{.metadata.name}{"\n"}{end}' 2>/dev/null

helm : Kubernetes package manager
 > Package, configure, install, upgrade, inspect, and uninstall Kubernetes applications using Helm charts and releases.
 = helm <command> [options]
 -n,--namespace @helm_namespaces : Kubernetes namespace
 --kube-context @helm_contexts : Select kubeconfig context
 --kubeconfig @files : Kubeconfig file
 --kube-apiserver @none : Kubernetes API server
 --kube-token @none : Bearer token
 --kube-as-user @none : Impersonate user
 --kube-as-group @none : Impersonate group
 --kube-ca-file @files : API server CA file
 --kube-insecure-skip-tls-verify : Skip API TLS verification
 --registry-config @files : Registry config file
 --repository-config @files : Repository config file
 --repository-cache @dirs : Repository cache directory
 --debug : Enable debug output
 --qps @none : Kubernetes API query rate
 --burst-limit @none : Kubernetes API burst limit
 version : Show Helm version
 env : Show Helm environment
 completion : Generate shell completion
  > Print shell completion code for bash, zsh, fish, or PowerShell.
  = helm completion <shell>
 create : Create chart scaffold
  > Generate a starter chart directory with templates, metadata, and default values.
  = helm create <chart-directory>
  --starter @dirs : Use a starter chart
 dependency : Manage chart dependencies
  > Update, build, and inspect dependencies declared in Chart.yaml.
  = helm dependency <command> <chart>
  build @dirs : Rebuild dependencies from Chart.lock
  update @dirs : Download and update dependencies
  list @dirs : List dependencies
  --skip-refresh : Skip repository index refresh
  --verify : Verify package signatures
 repo : Manage chart repositories
  > Add, list, update, and remove chart repository definitions.
  = helm repo <command>
  add : Add repository
   > Register a chart repository URL under a local name.
   = helm repo add <name> <url>
   --username @none : Repository username
   --password @none : Repository password
   --pass-credentials : Send credentials to all domains
   --ca-file @files : CA certificate
   --cert-file @files : Client certificate
   --key-file @files : Client key
   --insecure-skip-tls-verify : Skip TLS verification
   --force-update : Replace existing repository
  list @helm_repos : List repositories
   -o,--output @none : Output format
  update : Refresh repository indexes
  remove @helm_repos : Remove repository
 search : Search charts
  > Search chart repositories or locally available chart references.
  = helm search <repo|hub> [keyword]
  repo : Search configured repositories
   --versions : Show all chart versions
   --version @none : Filter chart version
   --regexp : Treat keyword as regular expression
   --devel : Include development versions
   -o,--output @none : Output format
  hub : Search Artifact Hub
   --list-repo-url : Show repository URLs
 install : Install a chart
  > Install a chart as a named release. Chart can be a repository reference, local directory, archive, or URL.
  = helm install <release> <chart> [options]
  --set @none : Set chart values
  --set-string @none : Set string value
  --set-file @files : Set value from file
  --set-json @none : Set JSON value
  -f,--values @files : Values file
  --version @none : Chart version
  --repo @none : Repository URL
  --namespace @helm_namespaces : Target namespace
  --create-namespace : Create namespace if missing
  --wait : Wait for resources to become ready
  --wait-for-jobs : Wait for jobs to complete
  --timeout @none : Operation timeout
  --atomic : Roll back on failure
  --dependency-update : Update dependencies before install
  --dry-run : Simulate installation
  --generate-name : Generate release name
 upgrade : Upgrade a release
  > Upgrade an existing release to a new chart version or configuration; use --install to install when absent.
  = helm upgrade <release> <chart> [options]
  --install : Install if release does not exist
  --reuse-values : Reuse last release values
  --reset-values : Reset values to chart defaults
  --reset-then-reuse-values : Reset then reuse prior values
  --set @none : Set chart values
  --set-string @none : Set string value
  --set-file @files : Set value from file
  -f,--values @files : Values file
  --version @none : Chart version
  --namespace @helm_namespaces : Target namespace
  --create-namespace : Create namespace if missing
  --wait : Wait for resources to become ready
  --wait-for-jobs : Wait for jobs to complete
  --timeout @none : Operation timeout
  --atomic : Roll back on failure
  --cleanup-on-fail : Delete newly created resources on failure
  --dry-run : Simulate upgrade
 uninstall @helm_releases : Uninstall release
  > Remove a release and its associated resources from the selected namespace.
  = helm uninstall <release> [options]
  --keep-history : Retain release history
  --dry-run : Preview removal
  --wait : Wait for resource deletion
  --timeout @none : Operation timeout
 list : List releases
  > List releases in the current namespace or across all namespaces.
  = helm list [options]
  -A,--all-namespaces : List releases in all namespaces
  -a,--all : Show all release states
  -q,--short : Print release names only
  --deployed : Show deployed releases
  --failed : Show failed releases
  --pending : Show pending releases
  --uninstalled : Show uninstalled releases
  --superseded : Show superseded releases
  --filter @none : Filter release names
  --max @none : Maximum number of releases
 status @helm_releases : Show release status
  > Display the status of a release, including deployment state and resource summary.
  = helm status <release> [options]
  --show-desc : Show release description
  --show-resources : Show resources
  history @helm_releases : Show release history
  > Display revisions for a release and their deployment status.
  = helm history <release>
  --max @none : Maximum revisions
 rollback @helm_releases : Roll back release
  > Roll back a release to a previous revision.
  = helm rollback <release> [revision]
  --wait : Wait for resources
  --timeout @none : Operation timeout
  --cleanup-on-fail : Clean up failed rollback resources
  --dry-run : Preview rollback
 get : Get release information
  > Retrieve rendered manifests, values, hooks, or notes for a release.
  = helm get <subcommand> <release>
  all @helm_releases : Get all release information
  values @helm_releases : Get computed values
   --all : Include default values
   -o,--output @none : Output format
  manifest @helm_releases : Get rendered manifest
  hooks @helm_releases : Get hooks
  notes @helm_releases : Get release notes
  metadata @helm_releases : Get release metadata
 show : Inspect chart information
  > Display chart metadata, values, readme, or packaged files.
  = helm show <subcommand> <chart>
  all @helm_charts : Show all chart information
  chart @helm_charts : Show chart metadata
  values @helm_charts : Show default values
  readme @helm_charts : Show chart readme
  crds @helm_charts : Show custom resource definitions
  -o,--output @none : Output format
 template : Render chart templates locally
  > Render Kubernetes manifests without installing a release into the cluster.
  = helm template <release> <chart> [options]
  -f,--values @files : Values file
  --set @none : Set chart values
  --set-string @none : Set string value
  --set-file @files : Set value from file
  --namespace @helm_namespaces : Target namespace
  --include-crds : Include CRDs
  --show-only @files : Render selected template
  --output-dir @dirs : Write rendered files to directory
  --validate : Validate against cluster
 lint : Check chart quality
  > Run chart linting checks and report structural or metadata problems.
  = helm lint <chart-directory>
  --strict : Treat warnings as errors
  --with-subcharts : Lint dependencies
  --values @files : Values file
  --set @none : Set chart values
 package : Package chart
  > Create a versioned chart archive from a chart directory.
  = helm package <chart-directory>
  -d,--destination @dirs : Output directory
  --version @none : Override chart version
  --app-version @none : Override application version
  --dependency-update : Update dependencies first
  --sign : Sign chart package
  --key @none : Signing key
  --keyring @files : Keyring file
  verify : Verify chart package signature
  > Verify a packaged chart against a provenance file and keyring.
  = helm verify <chart-archive>
  --keyring @files : Keyring file
  pull : Download chart archive
  > Download a chart archive from a repository or registry.
  = helm pull <chart>
  --untar : Extract archive
  --untardir @dirs : Extraction directory
  --version @none : Chart version
  --destination @dirs : Download directory
  push : Push chart to OCI registry
  > Upload a packaged chart to an OCI-compatible registry.
  = helm push <chart-archive> <oci://registry>
  --plain-http : Use plain HTTP
  --insecure-skip-tls-verify : Skip TLS verification
  registry : Authenticate with OCI registries
  > Log in, log out, and inspect OCI registry authentication.
  = helm registry <command>
  login : Log in
   --username @none : Registry username
   --password-stdin : Read password from standard input
   --password @none : Registry password
   --insecure : Allow insecure registry
  logout : Log out
  logout : Remove registry credentials
  plugin : Manage Helm plugins
  > Install, list, update, and remove local Helm plugins.
  = helm plugin <command>
  install : Install plugin
   --version @none : Plugin version
  list : List plugins
  update : Update plugin
  uninstall : Remove plugin
  test @helm_releases : Run release tests
   > Execute chart-defined test hooks for a deployed release.
   = helm test <release>
   --logs : Show pod logs
   --filter @none : Select tests
  upgrade : Upgrade release
  -h,--help : Show help
