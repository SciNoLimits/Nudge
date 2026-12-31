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
 > Launch nodes, inspect live topics, services, parameters, and record bags.
 = ros2 <verb> [args]
 run @pkg @exe : Run an executable
  > Lists installed ROS 2 packages and dynamically discovers executables for the chosen package.
  = ros2 run <pkg> <executable>
 launch @pkg @launch : Run a launch file
  > Discovers launch files inside the selected package share directory automatically.
  = ros2 launch <pkg> <launch_file>
 topic : Topics
  > Inspect active ROS 2 topics with echo, info, hz, bw, type, list, and pub.
  = ros2 topic <verb> <topic>
  list : List topics
  echo,info,hz,bw,type @topic : Inspect topic
  pub @topic @msg : Publish
 node : Nodes
  > List running nodes or inspect publishers, subscribers, and services for a node.
  = ros2 node list|info <node>
  list : List nodes
  info @rosnode : Node details
 service : Services
  > Query service types and invoke services with auto-resolved message types.
  = ros2 service list|type|call <srv>
  list : List services
  type @srv : Service type
  call @srv @srvtype : Call a service
 param : Parameters
  > List, get, set, describe, dump, or load parameters on a live ROS 2 node.
  = ros2 param <verb> <node> [param]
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
  > Record live topics into a rosbag or inspect and replay recorded bag directories.
  = ros2 bag record|play|info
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
