@serial = ls /dev/ttyUSB* /dev/ttyACM* 2>/dev/null

platformio : Embedded development platform
 > Build, upload, test, and manage embedded firmware projects.
 = pio <command> [options]
 project : Project management
  config : Show project configuration
  init : Initialize project
 run : Build and upload firmware
  -e @none : Select environment
  -t @none : Select target
  -v : Verbose output
  -j @none : Parallel jobs
  -d @dirs : Project directory
 test : Run embedded tests
  -e @none : Select environment
  -f @none : Select test filter
 device : Manage connected devices
  -p @serial : Select serial port
  -b @none : Baud rate
  -f @none : Monitor filter
  list : List devices
  monitor : Open serial monitor
 pkg : Manage packages
  install @none : Install package
  uninstall @none : Remove package
  search @none : Search packages
  update : Update packages
  list : List installed packages
 platform : Manage platforms
  install @none : Install platform
  uninstall @none : Remove platform
  update : Update platforms
  list : List platforms
 upgrade : Upgrade packages
 system : Manage PlatformIO system
  info : Show system information
  prune : Remove unused packages

arduino-cli : Arduino development CLI
 > Compile, upload, and manage Arduino boards, libraries, and cores.
 = arduino-cli <command> [options]
 board : Manage boards
  list : Detect connected boards
  details : Show board information
 core : Manage board cores
  list : List installed cores
  search @none : Search cores
  install @none : Install core
  uninstall @none : Remove core
  update-index : Update core index
  upgrade : Upgrade installed cores
 compile @dirs : Compile sketch
  --fqbn @none : Select board
  --build-path @dirs : Build directory
  --warnings @none : Warning level
 upload @dirs : Upload sketch
  --port @serial : Select serial port
  --fqbn @none : Select board
  --verify : Verify upload
  --programmer @none : Select programmer
 monitor : Open serial monitor
  --port @serial : Select serial port
  --config @none : Set an option, such as baudrate=115200
 lib : Manage libraries
  list : List installed libraries
  search @none : Search libraries
  install @none : Install library
  uninstall @none : Remove library
  upgrade : Upgrade libraries
 sketch : Manage sketches
  new @dirs : Create sketch
  archive @dirs : Archive sketch
 debug @dirs : Debug sketch
 config : Manage configuration
  dump : Show configuration
  init : Initialize configuration
 version : Show version
 update : Update Arduino CLI
