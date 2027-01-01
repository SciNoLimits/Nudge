@iface = ip -o link show 2>/dev/null | awk -F': ' '{print $2}' | cut -d@ -f1
@host = awk '$1=="Host"{for(i=2;i<=NF;i++) if($i !~ /[*?]/) print $i}' ~/.ssh/config 2>/dev/null

nmcli : NetworkManager
 > Inspect and manage network connections and devices.
 = nmcli <object> <command>
 device : Manage network devices
  status : Show device status
  show : Show device details
  connect @iface : Connect device
  disconnect @iface : Disconnect device
  wifi : Manage wireless devices
   list : List Wi-Fi networks
   rescan : Scan for networks
 connection : Manage connections
  show : List saved connections
  up @none : Activate connection
  down @none : Deactivate connection
  delete @none : Delete connection
  modify @none : Modify connection
  add : Create connection
 radio : Manage wireless radios
  wifi : Wi-Fi radio settings
  wwan : Mobile broadband settings

iw : Wireless device configuration
 > Inspect wireless interfaces and scan for nearby networks.
 = iw <object> <command>
 dev @iface : Wireless device
  info : Show device information
  link : Show connection status
  scan : Scan nearby networks
  station : Inspect connected stations
  set : Configure device
 phy : Wireless hardware
  list : List wireless hardware

traceroute : Trace network route
 > Display the network path packets take to a destination.
 = traceroute [options] host
 -4 : IPv4 only
 -6 : IPv6 only
 -I : ICMP probes
 -T : TCP probes
 -n : Disable DNS resolution
 -m @none : Maximum hops
 -p @none : Destination port
 -w @none : Probe timeout

tracepath : Trace network path
 > Discover network path and path MTU.
 = tracepath [options] host
 -4 : IPv4 only
 -6 : IPv6 only
 -n : Disable name resolution
 -m @none : Maximum hops

mtr : Network diagnostic
 > Combine ping and traceroute to inspect network quality.
 = mtr [options] host
 -r,--report : Generate report
 -w,--wide : Wide report
 -c,--report-cycles @none : Number of probes
 -n,--no-dns : Disable DNS lookup
 -4 : IPv4 only
 -6 : IPv6 only
 -T : TCP mode
 -u : UDP mode

nmap : Network scanner
 > Discover hosts and inspect open ports and services. Only scan systems you own or are authorized to test.
 = nmap [options] target
 -sT : TCP connect scan
 -sU : UDP scan
 -sV : Detect service versions
 -O : Detect operating system
 -sn : Host discovery only
 -p @none : Select ports
 -F : Fast scan
 -Pn : Skip host discovery
 -n : Disable DNS resolution
 -oN @files : Normal output file
 -oX @files : XML output file

nc,ncat : Netcat
 > Read and write data over network connections.
 = nc [options] host port
 -l : Listen for connections
 -v : Verbose output
 -n : Numeric addresses
 -z : Scan for listening ports
 -u : UDP mode
 -p @none : Local port
 -w @none : Connection timeout
 -k : Keep listening

tcpdump : Packet capture
 > Capture and inspect network traffic.
 = tcpdump [options] [expression]
 -i @iface : Capture interface
 -D : List capture interfaces
 -n : Disable name resolution
 -nn : Disable address and port resolution
 -c @none : Packet count
 -w @files : Write capture file
 -r @files : Read capture file
 -s @none : Snapshot length
 -v : Verbose output
 -A : Print packet contents as ASCII
 -X : Print packet contents as hex and ASCII

tshark : Wireshark CLI
 > Capture and analyze network packets.
 = tshark [options]
 -D : List capture interfaces
 -i @iface : Capture interface
 -r @files : Read capture file
 -w @files : Write capture file
 -f @none : Capture filter
 -Y @none : Display filter
 -c @none : Packet count
 -n : Disable name resolution
 -V : Detailed packet output
 -T @none : Output format
 -e @none : Select output field

ethtool : Ethernet device settings
 > Inspect and configure Ethernet interfaces.
 = ethtool [options] interface
 -i : Driver information
 -k : Offload settings
 -S : Interface statistics
 -s : Change device settings
 -a : Pause parameters
 -g : Ring parameters

ufw : Uncomplicated Firewall
 > Manage host firewall rules.
 = ufw <command>
 status : Show firewall status
 enable : Enable firewall
 disable : Disable firewall
 reload : Reload firewall
 reset : Reset firewall
 allow @none : Allow traffic
 deny @none : Deny traffic
 reject @none : Reject traffic
 limit @none : Rate-limit traffic
 delete @none : Delete rule
 insert @none : Insert rule
 logging @none : Configure logging
 app : Manage application profiles
  list : List profiles
  info @none : Show profile details

firewall-cmd : Firewalld
 > Manage firewall zones, services, ports, and rules.
 = firewall-cmd [options]
 --state : Show firewall state
 --reload : Reload configuration
 --list-all : Show active zone rules
 --list-zones : List zones
 --get-active-zones : Show active zones
 --get-default-zone : Show default zone
 --set-default-zone @none : Set default zone
 --zone @none : Select zone
 --add-port @none : Allow port
 --remove-port @none : Remove port
 --add-service @none : Allow service
 --remove-service @none : Remove service
 --permanent : Apply permanently

arping : ARP diagnostic
 > Discover devices on a local network using ARP.
 = arping [options] host
 -I @iface : Network interface
 -c @none : Packet count
 -D : Duplicate address detection
 -w @none : Timeout
