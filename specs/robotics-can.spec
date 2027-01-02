@can = ip -o link show type can 2>/dev/null | awk -F': ' '{print $2}'

candump : CAN bus monitor
 > Display CAN frames from a CAN interface.
 = candump [options] interface
 -L : Log format
 -t @none : Timestamp format
 -c : Colorize output
 -e : Show CAN error frames
 -x : Extra information

cansend : Send CAN frame
 > Transmit a CAN frame through a CAN interface.
 = cansend interface CAN-frame

cangen : CAN traffic generator
 > Generate CAN frames for testing.
 = cangen [options] interface
 -g @none : Frame interval
 -I @none : CAN identifier
 -L @none : Frame length
 -D @none : Payload data
 -n @none : Number of frames
 -v : Verbose output

canplayer : Replay CAN traffic
 > Replay CAN frames from a capture file.
 = canplayer [options]
 -I @files : Input capture
 -l @none : Loop count
 -v : Verbose output

canbusload : CAN bus load monitor
 > Estimate CAN bus utilization.
 = canbusload interface
 -t : Show total bus load
 -b @none : CAN bitrate

ip : CAN interface configuration
 > Configure SocketCAN interfaces.
 = ip link set interface type can [options]
 set @can : Select CAN interface
 !type can bitrate | : Configure the CAN bitrate
 bitrate @none : Set bitrate
 restart-ms @none : Automatic restart delay
 berr-reporting @none : Bus error reporting
