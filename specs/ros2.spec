@pkg = ros2 pkg list 2>/dev/null
@exe = ros2 pkg executables {} 2>/dev/null | awk '{print $2}' | sort -u
@launch = find "$(ros2 pkg prefix {} 2>/dev/null)/share/{}" -type f \( -name '*.launch.py' -o -name '*.launch.xml' -o -name '*.launch.yaml' \) -printf '%p\n' 2>/dev/null | sed 's|.*/share/[^/]*/||'
@topic = ros2 topic list 2>/dev/null
@msg = ros2 topic type {} 2>/dev/null
@rosnode = ros2 node list 2>/dev/null
@srv = ros2 service list 2>/dev/null
@srvtype = ros2 service type {} 2>/dev/null
@param = ros2 param list {} 2>/dev/null | sed 's/^ *//'
@action = ros2 action list 2>/dev/null
@ros_iface = ros2 interface list 2>/dev/null | grep / | sed 's/^ *//'
@bag = find . -maxdepth 2 -type f -name metadata.yaml -printf '%h\n' 2>/dev/null
@cpkg = colcon list -n 2>/dev/null

ros2 : Robot Operating System 2
 > Develop, launch, inspect, debug, and manage distributed robotics applications using ROS 2 nodes, topics, services, actions, parameters, and bags.
 = ros2 <verb> [args]
 -h,--help : Show help
 -v,--version : Show ROS 2 version
 --ros-args : Pass ROS-specific arguments
 --log-level @none : Set logging severity
 --log-config-file @files : Load logging configuration

 run @pkg @exe : Run a package executable
  > Discover installed packages and their executables dynamically. ROS arguments can be passed after --ros-args.
  = ros2 run <package> <executable> [args]
  --prefix @none : Prefix executable with a command
  --ros-args : Pass ROS-specific arguments

 launch @pkg @launch : Launch a package
  > Find and execute launch files installed in a package's share directory.
  = ros2 launch <package> <launch-file> [args]
  --debug : Enable launch debugging
  --show-args : Display launch arguments
  --print-description : Print launch description
  --noninteractive : Disable interactive prompts
  --launch-prefix @none : Prefix launched processes
  --launch-prefix-filter @none : Filter launch prefix by node

 topic : Topic communication
  > Inspect publishers, subscribers, message types, bandwidth, frequency, and live message traffic.
  = ros2 topic <verb> [topic]
  list : List active topics
   > Display currently available topics.
   = ros2 topic list
   -t,--show-types : Show topic types
   --no-daemon : Avoid ROS daemon
  echo @topic : Print topic messages
   > Subscribe to a topic and display incoming messages.
   = ros2 topic echo <topic>
   --once : Print one message and exit
   --full-length : Display complete message
   --field @none : Display selected field
   --csv : Output CSV format
   --flow-style : Use YAML flow style
   --qos-profile @none : Set QoS profile
   --qos-reliability @none : Set reliability policy
   --qos-durability @none : Set durability policy
   --qos-depth @none : Set history depth
  info @topic : Show topic information
   > Display publisher and subscriber counts and topic type.
   = ros2 topic info <topic>
   -v,--verbose : Show endpoint details
  type @topic : Show message type
  hz @topic : Measure publishing frequency
   > Measure the average publishing rate of a topic.
   = ros2 topic hz <topic>
   --window @none : Number of samples
  bw @topic : Measure bandwidth
   > Measure approximate bandwidth consumed by a topic.
   = ros2 topic bw <topic>
   --window @none : Number of samples
  find : Find topics by message type
   = ros2 topic find <message-type>
  pub @topic @msg : Publish a message
   > Publish messages to a topic using a ROS interface type and YAML message data.
   = ros2 topic pub <topic> <type> <values>
   --once : Publish once
   --times @none : Number of publications
   --rate @none : Publication frequency
   --keep-alive @none : Keep publisher alive
   --qos-profile @none : Set QoS profile
   --use-ros-time : Use ROS clock

 node : Node inspection
  > Discover running nodes and inspect their publishers, subscribers, services, and configuration.
  = ros2 node <verb> [node]
  list : List running nodes
   = ros2 node list
   --all : Include hidden nodes
  info @rosnode : Inspect node
   > Display node namespace, publishers, subscribers, services, and actions.
   = ros2 node info <node>
  find : Find node by topic
   = ros2 node find <topic-type>

 service : Service communication
  > Discover services, inspect service types, and invoke synchronous service requests.
  = ros2 service <verb> [service]
  list : List services
   -t,--show-types : Display service types
  type @srv : Show service type
  find : Find services by type
   = ros2 service find <service-type>
  call @srv @srvtype : Call service
   > Send a request using the service's ROS interface type and YAML request data.
   = ros2 service call <service> <type> <values>
   --rate @none : Repeat requests at a specified rate

 param : Node parameters
  > Inspect, modify, export, and load parameters on running ROS 2 nodes.
  = ros2 param <verb> <node> [parameter]
  list @rosnode : List parameters
   --prefixes @none : Filter parameter prefixes
  get @rosnode @param : Read parameter
   = ros2 param get <node> <parameter>
  set @rosnode @param : Set parameter
   = ros2 param set <node> <parameter> <value>
  describe @rosnode @param : Describe parameter
  dump @rosnode : Export parameters
   > Save all parameters of a node to a YAML file.
   = ros2 param dump <node> [--output-dir <directory>]
  load @rosnode @files : Import parameters
   > Load parameter values from a YAML file into a running node.
   = ros2 param load <node> <file>
   --print : Print loaded parameters

 action : Action communication
  > Discover action servers, inspect action interfaces, and send or cancel goals.
  = ros2 action <verb> [action]
  list : List actions
   -t,--show-types : Display action types
  info @action : Inspect action server
  send_goal @action @ros_iface : Send action goal
   > Send a goal request and optionally wait for the result.
   = ros2 action send_goal <action> <type> <values>
   --feedback : Display feedback
   --timeout @none : Goal timeout

 interface : ROS interfaces
  > Inspect message, service, and action definitions installed in the ROS environment.
  = ros2 interface <verb> [interface]
  list : List interfaces
  packages : List interface packages
  package @pkg : List package interfaces
  show @ros_iface : Display interface definition
   = ros2 interface show <interface>
  proto @ros_iface : Show interface prototype

 pkg : Package management
  > Inspect installed ROS 2 packages, executable lists, prefixes, and package metadata.
  = ros2 pkg <verb> [package]
  list : List packages
  executables @pkg : List package executables
  prefix @pkg : Show package installation prefix
  xml @pkg : Show package manifest
  create : Create package
   > Generate a new ROS 2 package in the current workspace.
   = ros2 pkg create <package> [options]
   --build-type @none : ament_cmake or ament_python
   --dependencies @pkg : Add package dependencies
   --license @none : Package license
   --node-name @none : Generate starter node
   --library-name @none : Generate library
   --destination-directory @dirs : Package destination
   --maintainer-name @none : Maintainer name
   --maintainer-email @none : Maintainer email

 bag : Rosbag management
  > Record, replay, inspect, and convert ROS 2 data recordings.
  = ros2 bag <verb> [args]
  record : Record topics
   > Subscribe to selected topics and save messages in a rosbag directory.
   = ros2 bag record <topic...>
   -a,--all : Record all topics
   -o,--output @dirs : Output bag directory
   -s,--storage @none : Storage backend
   --max-bag-duration @none : Maximum duration per bag
   --max-bag-size @none : Maximum bag size
   --compression-mode @none : message or file
   --compression-format @none : Compression format
   --regex : Treat topic names as regular expressions
   --include-hidden-topics : Include hidden topics
  play @bag : Replay bag
   > Replay messages from a recorded bag.
   = ros2 bag play <bag>
   -r,--rate @none : Playback rate
   --loop : Loop playback
   --start-offset @none : Start offset
   --read-ahead-queue-size @none : Read-ahead queue size
   --topics @topic : Replay selected topics
   --remap @none : Remap topics
   --clock : Publish simulated clock
   --delay @none : Delay before playback
  info @bag : Inspect bag metadata
   = ros2 bag info <bag>
  convert @bag : Convert bag storage format
   = ros2 bag convert <bag>
  reindex @bag : Rebuild bag metadata
   = ros2 bag reindex <bag>

 doctor : Diagnose ROS 2 environment
  > Inspect the ROS installation, environment variables, middleware configuration, and common setup problems.
  = ros2 doctor [options]
  --report : Generate diagnostic report
  --include-warnings : Include warning checks
  --output @files : Write report to file

 daemon : ROS graph daemon
  > Manage the background daemon used to cache ROS graph information.
  = ros2 daemon <verb>
  start : Start daemon
  stop : Stop daemon
  status : Show daemon status

 wtf : Diagnose ROS environment
  > Run ROS 2 environment checks and display diagnostic information.

colcon : ROS workspace build tool
 > Build, test, inspect, and manage packages in a ROS 2 workspace.
 = colcon <verb> [options]
 build : Build workspace packages
  > Build selected packages and their dependencies using the configured build extensions.
  = colcon build [options]
  --build-base @dirs : Build directory
  --install-base @dirs : Install directory
  --log-base @dirs : Log directory
  --packages-select @cpkg : Build selected packages
  --packages-up-to @cpkg : Build packages and dependencies
  --packages-above @cpkg : Build packages depending on selected packages
  --packages-above-and-dependencies @cpkg : Build selected packages and reverse dependencies
  --packages-skip @cpkg : Skip selected packages
  --packages-skip-up-to @cpkg : Skip packages and dependencies
  --packages-ignore @cpkg : Ignore packages
  --packages-select-regex @none : Select packages by regular expression
  --packages-skip-regex @none : Skip packages by regular expression
  --symlink-install : Use symlink installation
  --merge-install : Merge install spaces
  --install-base @dirs : Set install directory
  --event-handlers @none : Configure build event handlers
  --executor @none : Select executor
  --parallel-workers @none : Number of parallel workers
  --cmake-args @none : Pass arguments to CMake
  --ament-cmake-args @none : Pass ament CMake arguments
  --cmake-clean-cache : Remove CMake cache
  --cmake-force-configure : Force CMake configuration
  --continue-on-error : Continue building after package failures
  --allow-overriding @cpkg : Allow overriding underlay packages
  -- Abbreviate : Pass remaining arguments to build extensions
 test : Run workspace tests
  > Run tests for packages in the workspace.
  = colcon test [options]
  --packages-select @cpkg : Test selected packages
  --packages-up-to @cpkg : Test packages and dependencies
  --ctest-args @none : Pass arguments to CTest
  --pytest-args @none : Pass arguments to pytest
  --event-handlers @none : Configure event handlers
 list : List workspace packages
  > Show discovered packages and their paths.
  = colcon list [options]
  -n,--names-only : Print package names only
  -p,--paths-only : Print package paths only
  -t,--topological-order : Sort by dependency order
  info : Show package information
  graph : Display package dependency graph
  test-result : Summarize test results
   --all : Include all test results
   --verbose : Show detailed results
   --delete : Delete test result files
   