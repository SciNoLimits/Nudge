@ctr = docker ps -a --format '{{.Names}}\t{{.Status}}'
@running = docker ps --format '{{.Names}}\t{{.Status}}'
@img = docker images --format '{{.Repository}}:{{.Tag}}' | grep -v '<none>'
@vol = docker volume ls -q
@net = docker network ls --format '{{.Name}}'

docker : Containers
 > Run containers, inspect logs, build images, and orchestrate Compose stacks.
 = docker <subcommand> [options]

 run @img : Run a container
  > Create and start a container from a local image.
  = docker run [options] <image>
  -v,--volume @dirs : Mount host directory
  --network @net : Connect to network
  --name : Container name
  -p,--publish : Publish container port
  -e,--env : Set environment variable
  -d,--detach : Run in background
  -it : Interactive terminal

 exec @running : Execute command in running container
  > Execute a command inside a running container.
  = docker exec <container> <command>
  -it : Interactive terminal
  -u,--user : Username or UID
  -w,--workdir @dirs : Working directory

 logs @ctr : Show container logs
  -f,--follow : Follow log output
  --tail : Number of lines
  --since : Show logs since timestamp

 start,stop,restart,kill,rm,inspect @ctr : Manage containers

 rmi @img : Remove images
 push : Push image to registry
 pull : Download image

 build @dirs : Build image
  > Build an image from a directory or Dockerfile.
  = docker build [-t tag] [-f file] <dir>
  -t,--tag : Image tag
  -f,--file @files : Dockerfile
  --no-cache : Disable build cache
  --pull : Always attempt to pull base image

 ps : List containers
  -a,--all : Include stopped containers
  images : List images
  cp : Copy files between host and container
  stats @running : Show container resource usage

 volume : Manage volumes
  > List, create, inspect, remove, or prune named Docker volumes.
  = docker volume <command>
  ls,create,prune : Volume operation
  rm,inspect @vol : Volume operation

 network : Manage networks
  > List, create, inspect, remove, or prune networks.
  = docker network <command>
  ls,create,prune : Network operation
  rm,inspect @net : Network operation

 system : Manage Docker data
  df,prune,info : System operation

 compose : Manage multi-container applications
  > Control multi-service stacks.
  = docker compose [-f file] <command>
  up,down,ps,logs,build,pull,restart,exec,run,stop,start,config : Compose command
  -f,--file @files : Compose file
  -d,--detach : Run in background
  