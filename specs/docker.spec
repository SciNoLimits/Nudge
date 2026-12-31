@ctr = docker ps -a --format '{{.Names}}\t{{.Status}}'
@img = docker images --format '{{.Repository}}:{{.Tag}}' | grep -v '<none>'
@vol = docker volume ls -q
@net = docker network ls --format '{{.Name}}'

docker : Containers
 run @img : Run a container
  -v,--volume @files : Mount volume
  --network @net : Network
  --name @none : Container name
 exec @ctr @commands : Run in a container
 logs @ctr : Show logs
 start,stop,restart,kill,rm,inspect @ctr : Manage container
 rmi,push @img : Image operation
 pull : Download image
 build @dirs : Build image
  -t,--tag @none : Image tag
  -f,--file @files : Dockerfile
 ps : List containers
 images : List images
 cp @files : Copy files
 stats @ctr : Resource use
 volume : Volumes
  ls,create,prune : Volume operation
  rm,inspect @vol : Volume operation
 network : Networks
  ls,create,prune : Network operation
  rm,inspect @net : Network operation
 system : Disk and data
  df,prune,info : System operation
 compose : Multi-container apps
  up,down,ps,logs,build,pull,restart,exec,run,stop,start,config : Compose command
  -f,--file @files : Compose file
