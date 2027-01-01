@aws_profiles = aws configure list-profiles 2>/dev/null
@aws_regions = aws ec2 describe-regions --query 'Regions[].RegionName' --output text 2>/dev/null | tr '\t' '\n'
@aws_buckets = aws s3api list-buckets --query 'Buckets[].Name' --output text 2>/dev/null | tr '\t' '\n'
@aws_instances = aws ec2 describe-instances --query 'Reservations[].Instances[].InstanceId' --output text 2>/dev/null | tr '\t' '\n'
@aws_functions = aws lambda list-functions --query 'Functions[].FunctionName' --output text 2>/dev/null | tr '\t' '\n'
@aws_clusters = aws eks list-clusters --query 'clusters[]' --output text 2>/dev/null | tr '\t' '\n'
@aws_stacks = aws cloudformation list-stacks --stack-status-filter CREATE_COMPLETE UPDATE_COMPLETE UPDATE_ROLLBACK_COMPLETE --query 'StackSummaries[].StackName' --output text 2>/dev/null | tr '\t' '\n'

aws : Amazon Web Services CLI
 > Configure credentials and regions, inspect cloud resources, and call AWS service APIs from the command line.
 = aws <service> <operation> [options]
 --profile @aws_profiles : Use a named credentials profile
 --region @aws_regions : Set AWS region
 --output @none : Output format: json, text, table, yaml, yaml-stream
 --query @none : Filter response with JMESPath
 --endpoint-url @none : Override service endpoint
 --no-paginate : Disable automatic pagination
 --page-size @none : Set service page size
 --max-items @none : Limit returned items
 --starting-token @none : Resume pagination
 --cli-input-json @files : Read parameters from JSON
 --cli-input-yaml @files : Read parameters from YAML
 --generate-cli-skeleton @none : Generate input skeleton
 --no-cli-pager : Disable output pager
 --debug : Enable debug logging
 configure : Manage CLI configuration
  > Configure access keys, default region, output format, and named profiles.
  = aws configure <command>
  list : Show active configuration
  list-profiles : List configured profiles
  get @none : Read a configuration value
  set @none : Set a configuration value
  sso : Configure IAM Identity Center
   login : Sign in to an SSO profile
   logout : End SSO session
  import : Import credentials
  export-credentials : Export credentials in a selected format
 s3 : High-level S3 file operations
  > Copy, synchronize, list, move, and remove objects and buckets.
  = aws s3 <command>
  ls @aws_buckets : List buckets or objects
   > List buckets, or list objects under an optional bucket/prefix.
   = aws s3 ls [s3://bucket/prefix]
   --recursive : List all objects recursively
   --human-readable : Show human-readable sizes
   --summarize : Show totals
  cp @files : Copy local files and S3 objects
   > Copy files between local paths and S3 locations.
   = aws s3 cp <source> <destination>
   --recursive : Copy directories recursively
   --exclude @none : Exclude matching paths
   --include @none : Include matching paths
   --acl @none : Set canned ACL
   --storage-class @none : Set storage class
   --sse @none : Set server-side encryption
   --dryrun : Preview operations
  sync @files : Synchronize directories and S3 locations
   > Synchronize source and destination, transferring only changed files.
   = aws s3 sync <source> <destination>
   --delete : Remove destination objects absent from source
   --exclude @none : Exclude matching paths
   --include @none : Include matching paths
   --dryrun : Preview operations
   --size-only : Compare by size
   --exact-timestamps : Compare exact timestamps
  mv @files : Move or rename objects
  rm @files : Remove objects
   --recursive : Remove all objects under a prefix
   --dryrun : Preview operations
  mb : Create bucket
   --region @aws_regions : Bucket region
  rb @aws_buckets : Remove bucket
   --force : Remove bucket contents before deletion
  presign @none : Generate a presigned URL
   --expires-in @none : URL lifetime in seconds
 s3api : Low-level S3 API
  > Expose the S3 service API operations and their full request parameters.
  = aws s3api <operation> [options]
  list-buckets : List buckets
  get-bucket-location @aws_buckets : Show bucket region
  get-bucket-versioning @aws_buckets : Show versioning
  put-bucket-versioning @aws_buckets : Configure versioning
   --bucket @aws_buckets : Bucket name
   --versioning-configuration @files : Versioning JSON
  get-object : Download object
   --bucket @aws_buckets : Bucket name
   --key @none : Object key
   --outfile @files : Output file
  put-object : Upload object
   --bucket @aws_buckets : Bucket name
   --key @none : Object key
   --body @files : Local file
  delete-object : Delete object
   --bucket @aws_buckets : Bucket name
   --key @none : Object key
 ec2 : Elastic Compute Cloud
  > Inspect and manage virtual machines, images, networks, security groups, and storage volumes.
  = aws ec2 <operation> [options]
  describe-instances : List EC2 instances
   --instance-ids @aws_instances : Instance IDs
   --filters @none : Filter expression
  start-instances : Start instances
   --instance-ids @aws_instances : Instance IDs
  stop-instances : Stop instances
   --instance-ids @aws_instances : Instance IDs
   --hibernate : Hibernate supported instances
  reboot-instances : Reboot instances
   --instance-ids @aws_instances : Instance IDs
  terminate-instances : Terminate instances
   --instance-ids @aws_instances : Instance IDs
  describe-images : List machine images
   --owners @none : Image owners
   --filters @none : Image filters
  describe-security-groups : List security groups
  describe-vpcs : List VPCs
  describe-subnets : List subnets
  describe-volumes : List EBS volumes
  create-tags : Add resource tags
  delete-tags : Remove resource tags
  run-instances : Launch an instance
   --image-id @none : Machine image ID
   --instance-type @none : Instance type
   --key-name @none : SSH key pair
   --security-group-ids @none : Security groups
   --subnet-id @none : Subnet ID
   --count @none : Number of instances
   --tag-specifications @none : Resource tags
 iam : Identity and Access Management
  > Manage users, groups, roles, policies, and access keys. Prefer roles and short-lived credentials over long-lived keys.
  = aws iam <operation> [options]
  list-users : List IAM users
  list-roles : List IAM roles
  list-groups : List IAM groups
  list-policies : List policies
   --scope @none : Policy scope
  get-user : Show current IAM user
  get-role : Show role
   --role-name @none : Role name
  list-attached-user-policies : List user policies
   --user-name @none : IAM user
  list-attached-role-policies : List role policies
   --role-name @none : IAM role
  create-access-key : Create access key
   --user-name @none : IAM user
  delete-access-key : Delete access key
   --user-name @none : IAM user
   --access-key-id @none : Access key ID
 lambda : Serverless functions
  > List, inspect, invoke, update, and publish Lambda functions.
  = aws lambda <operation> [options]
  list-functions : List functions
  get-function @aws_functions : Inspect function
  invoke @aws_functions : Invoke function
   --payload @files : Input payload file
   --cli-binary-format @none : Payload encoding
   --invocation-type @none : RequestResponse, Event, or DryRun
   --log-type @none : Tail execution logs
  update-function-code @aws_functions : Update function code
   --zip-file @files : Deployment archive
   --s3-bucket @aws_buckets : S3 deployment bucket
   --s3-key @none : S3 object key
  publish-version @aws_functions : Publish version
  delete-function @aws_functions : Delete function
 eks : Elastic Kubernetes Service
  > Inspect EKS clusters and manage kubeconfig access for Kubernetes clusters.
  = aws eks <operation> [options]
  list-clusters : List clusters
  describe-cluster @aws_clusters : Describe cluster
  update-kubeconfig @aws_clusters : Add cluster to kubeconfig
   --name @aws_clusters : Cluster name
   --alias @none : Context alias
   --role-arn @none : IAM role ARN
   --kubeconfig @files : Kubeconfig path
  list-nodegroups @aws_clusters : List node groups
   --cluster-name @aws_clusters : Cluster name
 cloudformation : Infrastructure stacks
  > Create, inspect, update, and delete CloudFormation stacks and change sets.
  = aws cloudformation <operation> [options]
  list-stacks : List stacks
  describe-stacks @aws_stacks : Describe stack
  describe-stack-events @aws_stacks : Show stack events
  describe-stack-resources @aws_stacks : Show stack resources
  list-stack-resources @aws_stacks : List resources
  create-stack : Create stack
   --stack-name @none : Stack name
   --template-body @files : Template file
   --template-url @none : Template URL
   --parameters @none : Parameter values
  update-stack @aws_stacks : Update stack
   --template-body @files : Template file
   --parameters @none : Parameter values
  delete-stack @aws_stacks : Delete stack
  validate-template : Validate template
   --template-body @files : Template file
 sts : Security Token Service
  > Inspect caller identity and request temporary credentials.
  = aws sts <operation> [options]
  get-caller-identity : Show caller identity
  get-session-token : Request session credentials
  assume-role : Assume IAM role
   --role-arn @none : Role ARN
   --role-session-name @none : Session name
   --duration-seconds @none : Session duration
 ecr : Elastic Container Registry
  > Authenticate Docker and manage container image repositories.
  = aws ecr <operation> [options]
  describe-repositories : List repositories
  get-login-password : Get registry login password
  create-repository : Create repository
   --repository-name @none : Repository name
  delete-repository : Delete repository
   --repository-name @none : Repository name
   --force : Delete non-empty repository
 cloudwatch : Monitoring and logs
  > Query metrics, alarms, and log groups.
  = aws cloudwatch <operation> [options]
  list-metrics : List metrics
  describe-alarms : List alarms
  put-metric-alarm : Create or update alarm
  delete-alarms : Delete alarms
 logs : CloudWatch Logs
  > Inspect log groups and streams and retrieve log events.
  = aws logs <operation> [options]
  describe-log-groups : List log groups
  describe-log-streams : List log streams
   --log-group-name @none : Log group
  get-log-events : Read log events
   --log-group-name @none : Log group
   --log-stream-name @none : Log stream
  tail : Follow log events
   --follow : Stream continuously
  help : Show CLI help
