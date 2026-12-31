@ctr = docker ps -a --format '{{.Names}}\t{{.Status}}'
@img = docker images --format '{{.Repository}}:{{.Tag}}' | grep -v '<none>'
@vol = docker volume ls -q
@net = docker network ls --format '{{.Name}}'

docker : Containers
 > Run containers, inspect logs, build images, and orchestrate Compose stacks.
 = docker <subcommand> [options]
 run @img : Run a container
  > Create and start a new container from local image tags with volume & network suggestions.
  = docker run [-v|--volume] [--network] <image>
  -v,--volume @files : Mount volume
  --network @net : Network
  --name @none : Container name
 exec @ctr @commands : Run in a container
  > Execute a command inside a running container. Lists live container names and status.
  = docker exec <container> <command>
 logs @ctr : Show logs
  > Fetch stdout and stderr logs for any running or stopped container.
  = docker logs <container>
 start,stop,restart,kill,rm,inspect @ctr : Manage container
 rmi,push @img : Image operation
 pull : Download image
 build @dirs : Build image
  > Build a container image from a directory or Dockerfile.
  = docker build [-t tag] [-f file] <dir>
  -t,--tag @none : Image tag
  -f,--file @files : Dockerfile
 ps : List containers
  > Show active containers, status, ports, and names.
  = docker ps [options]
 images : List images
 cp @files : Copy files
 stats @ctr : Resource use
 volume : Volumes
  > List, create, inspect, remove, or prune named Docker volumes.
  = docker volume ls|create|rm|inspect|prune
  ls,create,prune : Volume operation
  rm,inspect @vol : Volume operation
 network : Networks
  ls,create,prune : Network operation
  rm,inspect @net : Network operation
 system : Disk and data
  df,prune,info : System operation
 compose : Multi-container apps
  > Control multi-service stacks with up, down, ps, logs, build, restart, and exec.
  = docker compose [-f file] <command>
  up,down,ps,logs,build,pull,restart,exec,run,stop,start,config : Compose command
  -f,--file @files : Compose file
