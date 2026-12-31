# <indent>name[,alias] [@values per argument] : description
@br = git for-each-ref --sort=-HEAD --format='%(refname:short)%09%(if)%(HEAD)%(then)%(if:equals=*)%(HEAD)%(then)current%(end)%(end)' refs/heads refs/remotes refs/tags
@remote = git remote
@changed = git status --porcelain | cut -c4-
@stash = git stash list --format='%gd%x09%s'
@ctr = docker ps -a --format '{{.Names}}\t{{.Status}}'
@img = docker images --format '{{.Repository}}:{{.Tag}}' | grep -v '<none>'
@vol = docker volume ls -q
@net = docker network ls --format '{{.Name}}'
@pkg = ros2 pkg list
@exe = ros2 pkg executables {} | awk '{print $2}'
@launch = ls "$(ros2 pkg prefix {})/share/"{}/launch
@topic = ros2 topic list
@msg = ros2 topic type {}
@rosnode = ros2 node list
@srv = ros2 service list
@srvtype = ros2 service type {}
@param = ros2 param list {} | sed 's/^ *//'
@action = ros2 action list
@iface = ros2 interface list | grep / | sed 's/^ *//'
@bag = ls -d */
@cpkg = colcon list -n
@unit = systemctl list-unit-files --no-legend | awk '{print $1}'
@pid = ps -eo pid=,comm= | awk '{print $1 "\t" $2}'
@proc = ps -eo comm= | sort -u
@host = awk '$1=="Host"{for(i=2;i<=NF;i++) if($i ~ /[*?]/) print $i}' ~/.ssh/config
@user = cut -d: -f1 /etc/passwd
@group = cut -d: -f1 /etc/group
@aptpkg = apt-cache pkgnames | head -20000
@instpkg = dpkg-query -W -f '${Package}\n'
@make = sed -n 's/^\([A-Za-z0-9_][A-Za-z0-9_./-]*\):\([^=].*\)\{0,1\}$/\1/p' Makefile
@npm = python3 -c "import json;print(*json.load(open('package.json'))['scripts'],sep='\n')"
@kres = printf '%s\n' pods services deployments nodes namespaces configmaps secrets ingress jobs
@pod = kubectl get pods -o name
@tmux = tmux ls -F '#S'
@conda = conda env list | awk '!/^#/{print $1}'

git : Version control
 status : Show working tree state
  -s,--short : Short format
 add @changed : Stage changes
 !commit -m '|' : Git commit shortcut
 commit @files : Record changes
  -m,--message @none : Commit message
  --amend : Edit last commit
 checkout @br : Switch or restore
  -b @none : New branch
 switch @br : Switch branch
  -c @none : New branch
 restore @changed : Discard changes
 branch @br : Manage branches
 merge @br : Merge a branch
 rebase @br : Reapply commits
 cherry-pick @br : Apply a commit
 reset @br : Move HEAD
 revert @br : Undo a commit
 diff @br : Show changes
 log @br : History
 show @br : Show an object
 push @remote @br : Upload commits
  --force-with-lease : Safer force push
 pull @remote @br : Fetch and merge
 fetch @remote : Download refs
 clone : Copy a repository
 init @dirs : New repository
 tag @br : Manage tags
 remote : Manage remotes
  add : Add a remote
  remove @remote : Remove a remote
 stash : Shelve changes
  push : Stash now
  pop @stash : Apply and drop
  apply @stash : Apply
  drop @stash : Delete
  list : List stashes
 bisect : Find a bad commit
 blame @files : Who changed each line
 submodule : Submodules
 worktree : Multiple working trees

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

ros2 : ROS 2
 run @pkg @exe : Run an executable
 launch @pkg @launch : Run a launch file
 topic : Topics
  list : List topics
  echo,info,hz,bw,type @topic : Inspect topic
  pub @topic @msg : Publish
 node : Nodes
  list : List nodes
  info @rosnode : Node details
 service : Services
  list : List services
  type @srv : Service type
  call @srv @srvtype : Call a service
 param : Parameters
  list @rosnode : List
  get,set,describe @rosnode @param : Access parameter
  dump,load @rosnode @files : Save or load
 action : Actions
  list : List actions
  info @action : Details
  send_goal @action : Send goal
 interface : Message types
  list,packages : List
  show,proto @iface : Show definition
 pkg : Packages
  list : List packages
  prefix,executables,xml @pkg : Package info
  create : New package
   --build-type : ament_cmake or ament_python
   --dependencies @pkg : Dependencies
 bag : Recording
  record @topic : Record topics
  play,info @bag : Use a bag
 doctor : Check setup
 daemon : Background daemon
  start,stop,status : Control daemon
colcon : ROS build tool
 build : Build workspace
  --symlink-install : Symlink files
  --packages-select @cpkg : Only these
  --packages-up-to @cpkg : With dependencies
  --cmake-args @none : CMake arguments
 test,list,info,graph,test-result : Workspace command

apt,apt-get : Packages
 install @aptpkg : Install
 remove,purge @instpkg : Uninstall
 show @aptpkg : Details
 update,upgrade,autoremove,search,list : Maintenance
systemctl : Services
 start,stop,restart,reload,status,enable,disable,cat @unit : Unit operation
 daemon-reload,list-units,list-timers : Manager operation
journalctl : Logs
 -u,--unit @unit : Unit
kubectl : Kubernetes
 get,describe,delete @kres : Resources
 logs,exec @pod : Pod access
 apply : Apply manifest
  -f @files : File
pip,pip3 : Python packages
 install,uninstall,list,show,freeze : Command
npm : Node packages
 run @npm : Run script
 install,ci,test,start,init,publish : Command
conda : Environments
 activate @conda : Activate
 create,install,list,deactivate,env : Command
tmux : Terminal multiplexer
 attach,kill-session : Session command
  -t @tmux : Target
 new,ls : Command

cd,pushd @dirs : Change directory
mkdir,rmdir @dirs : Directories
ls : List files
cp : Copy
mv : Move
rm : Remove
ln : Link
cat : Print file
less : Page file
head : First lines
tail : Last lines
grep : Search text
find : Find files
sed : Edit stream
awk : Process text
sort : Sort lines
uniq : Deduplicate
wc : Count
tar : Archives
zip,unzip : Zip archives
chmod : Permissions
chown @user @files : Ownership
chgrp @group @files : Group
ssh @host : Remote shell
scp,rsync : Copy, local or remote
curl : Transfer URL
wget : Download
ping @host : Test host
ip : Networking
 addr,link,route,neigh : Object
ss : Sockets
df : Disk space
du : Disk usage
free : Memory
top,htop : Processes
ps : Processes
kill @pid : Signal a process
pkill,killall @proc : Signal by name
man,which,type @commands : Look up a command
make @make : Build targets
cmake : Configure builds
gcc,g++ : Compiler
python,python3 : Python
code : Editor
vim,nano : Editor

@theme = printf 'dark\nlight\nmonokai\n'
@icons = printf 'nerd\nbadge\nascii\nnone\n'
@toggle = printf 'on\noff\n'

nudge : Autocomplete settings
 theme @theme : Change colours
 config : Show or set options
  theme @theme : Colour theme
  icons @icons : Icon style (nerd, badge, ascii, none)
  rows,width : Popup size
  desc,fuzzy @toggle : Toggle feature
 on,off : Toggle in this shell
 setup : Enable or remove in your shell
 doctor : Check the setup
 cache : Cache
  clear : Forget cached values
 help,version : Info
