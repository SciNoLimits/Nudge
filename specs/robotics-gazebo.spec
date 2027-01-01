gz : Gazebo robotics simulator
 > Simulate robots, inspect simulation topics, manage models, and interact with worlds.
 = gz <command> [options]
 sim : Run simulation
  -v,--verbose : Verbosity level
  -r,--run : Start simulation immediately
  -s,--server : Run server only
  -g,--gui : Run GUI only
  -z,--pause : Start paused
  -w,--world @files : Load world file
  --iterations @none : Simulation iterations
 topic : Inspect simulation topics
  -l,--list : List topics
  -i,--info @none : Show topic information
  -e,--echo @none : Echo topic messages
  -t,--topic @none : Select topic
  -m,--msg @none : Message type
 service : Inspect simulation services
  -l,--list : List services
  -i,--info @none : Show service information
  -s,--service @none : Select service
  -r,--reqtype @none : Request type
  -R,--reptype @none : Response type
  -d,--req @none : Request data
 model : Manage simulation models
  --list : List models
  --spawn-file @files : Spawn model from file
  --spawn-string @none : Spawn model from description
  --delete @none : Delete model
  --model-name @none : Model name
  --pose @none : Model pose
 sdf : SDF tools
  -p,--print @files : Print formatted SDF
  -k,--check @files : Validate SDF
  -m,--model @files : Convert model
 fuel : Manage Gazebo Fuel resources
  download @none : Download resource
  upload @dirs : Upload resource
