@gcp_project = gcloud projects list --format='value(projectId)' 2>/dev/null
@gcp_config = gcloud config configurations list --format='value(name)' 2>/dev/null
@gcp_vm = gcloud compute instances list --format='value(name)' 2>/dev/null
@gke = gcloud container clusters list --format='value(name)' 2>/dev/null

gcloud : Google Cloud CLI
 --project @gcp_project : Project to use
 init : Set up the CLI
 auth : Manage credentials
  login : Sign in
  list : List accounts
  revoke : Sign out
  application-default : Credentials for your code
   login : Sign in for libraries
  configure-docker : Let Docker use Google registries
 config : Manage settings
  list : Show settings
  set : Change a setting
   project @gcp_project : Default project
   compute/region @none : Default region
   compute/zone @none : Default zone
  get-value @none : Read one setting
  configurations : Named sets of settings
   list : List configurations
   activate @gcp_config : Switch configuration
   create @none : New configuration
 projects : Manage projects
  list : List projects
  describe @gcp_project : Project details
  delete @gcp_project : Delete a project
 compute : Virtual machines
  ssh @gcp_vm : Connect to a VM
  instances : Manage VMs
   list : List VMs
   start @gcp_vm : Start a VM
   stop @gcp_vm : Stop a VM
   delete @gcp_vm : Delete a VM
 container : Kubernetes Engine
  clusters : Manage clusters
   list : List clusters
   get-credentials @gke : Configure kubectl
   delete @gke : Delete a cluster
 run : Cloud Run
  deploy @none : Deploy a service
  services : Manage services
   list : List services
 functions : Cloud Functions
  deploy @none : Deploy a function
  list : List functions
  logs : Function logs
   read @none : Read logs
 storage : Cloud Storage
  ls : List buckets and objects
  cp @files : Copy files
  rm @none : Delete objects
 builds : Cloud Build
  submit @dirs : Build from source
 app : App Engine
  deploy @files : Deploy an app
 services : Manage APIs
  list : List services
  enable @none : Turn on an API
 logging : Cloud Logging
  read @none : Search logs
