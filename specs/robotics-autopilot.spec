px4 : PX4 autopilot development
 > Build and configure PX4 flight controller firmware.
 = px4 <command> [options]
 --help : Show help
 --version : Show version

mavproxy.py : MAVLink ground control proxy
 > Connect to autopilots and route MAVLink telemetry and commands.
 = mavproxy.py [options]
 --master @none : Master connection
 --out @none : Forward MAVLink stream
 --baudrate @none : Serial baud rate
 --aircraft @none : Aircraft name
 --logfile @files : Log file
 --console : Enable console
 --map : Enable map
 --daemon : Run in background
 --source-system @none : System ID
 --source-component @none : Component ID

mavlogdump.py : MAVLink log inspector
 > Decode and inspect MAVLink telemetry logs.
 = mavlogdump.py [options] log
 --format @none : Output format
 --types @none : Select message types
 --condition @none : Filter messages
 --follow : Follow growing log
 --planner : Planner-compatible output
