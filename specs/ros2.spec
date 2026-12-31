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
