@unit = systemctl list-unit-files --no-legend 2>/dev/null | awk '{print $1}'
@pid = ps -eo pid=,comm= | awk '{print $1 "\t" $2}'
@proc = ps -eo comm= | sort -u
@host = awk '$1=="Host"{for(i=2;i<=NF;i++) if($i !~ /[*?]/) print $i}' ~/.ssh/config 2>/dev/null
@user = cut -d: -f1 /etc/passwd
@group = cut -d: -f1 /etc/group
@aptpkg = apt-cache pkgnames 2>/dev/null | sort
@instpkg = dpkg-query -W -f='${Package}\n' 2>/dev/null
@kres = printf '%s\n' pods services deployments nodes namespaces configmaps secrets ingress jobs replicasets statefulsets daemonsets persistentvolumes persistentvolumeclaims
@pod = kubectl get pods -o name 2>/dev/null
@tmux = tmux ls -F '#S' 2>/dev/null

apt,apt-get : Debian package manager
 > Install, remove, update, and inspect system packages.
 = apt <command> [options]
 install @aptpkg : Install packages
  --reinstall : Reinstall packages
  --no-install-recommends : Skip recommended packages
 remove @instpkg : Remove packages
 purge @instpkg : Remove packages and configuration
 autoremove : Remove unused dependencies
 update : Refresh package indexes
 upgrade : Upgrade installed packages
 full-upgrade : Upgrade with dependency changes
 search : Search packages
 show @aptpkg : Show package information
 list : List packages
 clean : Clear package cache
 autoclean : Remove obsolete package archives
 edit-sources : Edit repository sources

systemctl : System services
 > Control systemd services, sockets, timers, mounts, and units.
 = systemctl <command> [unit]
 start @unit : Start unit
 stop @unit : Stop unit
 restart @unit : Restart unit
 reload @unit : Reload unit configuration
 try-restart @unit : Restart if already running
 reload-or-restart @unit : Reload or restart unit
 status @unit : Show unit status
 enable @unit : Enable unit at boot
 disable @unit : Disable unit at boot
 mask @unit : Prevent unit activation
 unmask @unit : Allow unit activation
 is-active @unit : Check active state
 is-enabled @unit : Check enabled state
 is-failed @unit : Check failed state
 cat @unit : Show unit configuration
 edit @unit : Edit unit configuration
 daemon-reload : Reload systemd configuration
 list-units : List loaded units
 list-unit-files : List installed unit files
 list-timers : List timers
 list-dependencies @unit : Show unit dependencies
 reset-failed : Reset failed unit states
 poweroff : Power off system
 reboot : Reboot system
 suspend : Suspend system
 hibernate : Hibernate system

journalctl : System logs
 > Inspect and filter systemd journal logs.
 = journalctl [options]
 -u,--unit @unit : Filter by unit
 -f,--follow : Follow new log entries
 -b,--boot @none : Show boot logs
 -k,--dmesg : Show kernel messages
 -n,--lines @none : Number of lines
 -p,--priority @none : Filter by priority
 --since @none : Show logs since time
 --until @none : Show logs until time
 --disk-usage : Show journal disk usage
 --vacuum-time @none : Remove old journal entries by age
 --vacuum-size @none : Limit journal size
 --list-boots : List recorded boots
 -r,--reverse : Show newest entries first
 -x,--catalog : Add explanatory messages
 --no-pager : Disable pager

dmesg : Kernel messages
 > Display and inspect kernel ring buffer messages.
 = dmesg [options]
 -T,--ctime : Human-readable timestamps
 -H,--human : Human-readable output
 -w,--follow : Follow new messages
 -l,--level @none : Filter by message level
 -k : Show kernel messages
 -c : Clear ring buffer after printing

kubectl : Kubernetes command-line tool
 > Manage Kubernetes clusters, workloads, resources, and namespaces.
 = kubectl <command> [options]
 get @kres : List resources
  -A,--all-namespaces : Search all namespaces
  -n,--namespace @none : Select namespace
  -o,--output @none : Output format
  -w,--watch : Watch resource changes
  --show-labels : Show resource labels
  --sort-by @none : Sort results
 describe @kres : Describe resource
  -n,--namespace @none : Select namespace
 delete @kres : Delete resource
  -n,--namespace @none : Select namespace
  -f @files : Delete manifest resources
 apply : Apply manifest
  -f @files : Manifest file
  -k @dirs : Kustomize directory
  -n,--namespace @none : Select namespace
 create : Create resource
  -f @files : Manifest file
  -n,--namespace @none : Select namespace
 edit @kres : Edit resource
  -n,--namespace @none : Select namespace
 logs @pod : Show pod logs
  -f,--follow : Follow logs
  -p,--previous : Previous container logs
  --tail @none : Number of lines
  -c,--container @none : Select container
  -n,--namespace @none : Select namespace
 exec @pod : Execute command inside pod
  -it : Interactive terminal
  -c,--container @none : Select container
  -n,--namespace @none : Select namespace
  -- : Separate command arguments
 port-forward @pod : Forward local port to pod
  -n,--namespace @none : Select namespace
  --address @none : Listen address
 scale @kres : Scale workload
  --replicas @none : Number of replicas
  -n,--namespace @none : Select namespace
 rollout : Manage deployments
  status @kres : Check rollout status
  history @kres : Show rollout history
  undo @kres : Undo rollout
  restart @kres : Restart workload
  pause @kres : Pause rollout
  resume @kres : Resume rollout
  -n,--namespace @none : Select namespace
 set : Update resource configuration
  image @kres : Update container image
  resources @kres : Update resource limits
  env @kres : Set environment variables
  -n,--namespace @none : Select namespace
 config : Manage cluster configuration
  get-contexts : List contexts
  current-context : Show current context
  use-context @none : Switch context
  set-context @none : Configure context
  delete-context @none : Delete context
  view : Show configuration
  set-cluster @none : Configure cluster
  set-credentials @none : Configure credentials
  -n,--namespace @none : Set namespace
 cluster-info : Show cluster information
 top : Show resource usage
  nodes : Node resource usage
  pods : Pod resource usage
  -n,--namespace @none : Select namespace
 describe : Describe resource
 wait @kres : Wait for resource condition
  --for @none : Condition to wait for
  --timeout @none : Maximum wait time

tmux : Terminal multiplexer
 > Manage persistent terminal sessions and windows.
 = tmux <command> [options]
 ls : List sessions
 new : Create session
  -s @none : Session name
  -d : Start detached
 new-session : Create named session
  -s @none : Session name
  -d : Start detached
 attach : Attach to session
  -t @tmux : Target session
 attach-session : Attach to session
  -t @tmux : Target session
 detach : Detach current session
 kill-session : Kill session
  -t @tmux : Target session
 kill-server : Stop tmux server
 switch-client : Switch session
  -t @tmux : Target session
 rename-session : Rename session
  -t @tmux : Target session
 list-windows : List windows
 split-window : Split pane
  -h : Horizontal split
  -v : Vertical split
 new-window : Create window
 select-window : Select window
  -t @none : Target window
 capture-pane : Capture pane contents
 resize-pane : Resize pane

ssh @host : Secure remote shell
 > Connect to remote machines using SSH.
 = ssh [options] [user@]host
 -p @none : Remote port
 -i @files : Identity file
 -L @none : Local port forwarding
 -R @none : Remote port forwarding
 -D @none : Dynamic port forwarding
 -J @host : Jump host
 -F @files : Configuration file
 -v : Verbose mode
 -A : Forward authentication agent
 -X : Enable X11 forwarding
 -N : Do not execute remote command
 -T : Disable pseudo-terminal
 -t : Force pseudo-terminal
 -o @none : Set SSH option

scp : Secure file copy
 > Copy files between local and remote hosts.
 = scp [options] source destination
 -r : Copy directories recursively
 -P @none : Remote port
 -i @files : Identity file
 -p : Preserve timestamps and permissions
 -C : Enable compression
 -v : Verbose mode

rsync : Remote file synchronization
 > Efficiently synchronize files and directories.
 = rsync [options] source destination
 -a : Archive mode
 -v : Verbose mode
 -z : Compress transfer
 -r : Recursive transfer
 -h : Human-readable output
 --delete : Delete destination files not in source
 --progress : Show transfer progress
 --dry-run : Preview changes
 --exclude @none : Exclude pattern
 --include @none : Include pattern
 -e @none : Remote shell command

ping @host : Test network connectivity
 > Send ICMP echo requests to a host.
 = ping [options] host
 -c @none : Number of packets
 -i @none : Interval between packets
 -W @none : Timeout
 -s @none : Packet size
 -4 : IPv4 only
 -6 : IPv6 only

ip : Network configuration
 > Inspect and manage network interfaces, routes, and neighbors.
 = ip <object> <command>
 addr : Manage IP addresses
  show : Show addresses
  add @none : Add address
  del @none : Remove address
 link : Manage network interfaces
  show : Show interfaces
  set @none : Configure interface
  add : Add interface
  del : Delete interface
 route : Manage routing table
  show : Show routes
  add @none : Add route
  del @none : Delete route
 neigh : Manage neighbor table
  show : Show neighbors
  add @none : Add neighbor
  del @none : Delete neighbor
 rule : Manage routing rules
  show : Show rules
  add @none : Add rule
  del @none : Delete rule

ss : Socket statistics
 > Inspect network sockets and listening ports.
 = ss [options]
 -t : TCP sockets
 -u : UDP sockets
 -l : Listening sockets
 -n : Numeric addresses
 -p : Show processes
 -a : All sockets
 -s : Socket statistics
 -r : Resolve names
 -4 : IPv4 sockets
 -6 : IPv6 sockets

curl : Transfer data from or to URLs
 > Make HTTP requests and transfer data.
 = curl [options] <url>
 -X @none : HTTP method
 -H @none : Add request header
 -d @none : Send request body
 -F @none : Upload form data
 -o @files : Write output file
 -O : Save using remote filename
 -I,--head : Fetch response headers
 -L,--location : Follow redirects
 -v,--verbose : Verbose output
 -s,--silent : Silent mode
 -u,--user @none : Authentication
 -b,--cookie @none : Send cookies
 -c,--cookie-jar @files : Save cookies
 --connect-timeout @none : Connection timeout
 --max-time @none : Maximum transfer time
 -k,--insecure : Skip TLS verification

wget : Download files
 > Retrieve files from HTTP, HTTPS, and FTP servers.
 = wget [options] <url>
 -O @files : Output filename
 -P @dirs : Download directory
 -c : Continue partial download
 -q : Quiet mode
 -b : Background download
 -r : Recursive download
 -np : Do not ascend to parent directory
 --limit-rate @none : Limit download speed
 --user @none : Username
 --password @none : Password

chown @user @files : Change file ownership
 > Change owner and optionally group of files.
 = chown [options] owner[:group] file
 -R : Recursive
 -v : Verbose
 -c : Report changes
 -h : Affect symbolic links

chgrp @group @files : Change file group
 > Change group ownership of files.
 = chgrp [options] group file
 -R : Recursive
 -v : Verbose

chmod @files : Change file permissions
 > Modify file and directory permissions.
 = chmod [options] mode file
 -R : Recursive
 -v : Verbose
 -c : Report changes

useradd : Create user
 > Create a new system user.
 = useradd [options] username
 -m : Create home directory
 -M : Do not create home directory
 -s @none : Login shell
 -g @group : Primary group
 -G @group : Supplementary groups
 -u @none : User ID
 -c @none : Comment

usermod @user : Modify user
 > Change user account settings.
 = usermod [options] username
 -aG @group : Append supplementary groups
 -s @none : Change login shell
 -d @dirs : Change home directory
 -L : Lock account
 -U : Unlock account
 -e @none : Set account expiration

userdel @user : Delete user
 > Remove a user account.
 = userdel [options] username
 -r : Remove home directory

groupadd : Create group
 > Create a new group.
 = groupadd [options] group
 -g @none : Set group ID
 -r : Create system group

groupdel @group : Delete group
 > Remove a group.
 = groupdel group

passwd @user : Change password
 > Change account password.
 = passwd [options] [user]
 -l : Lock account
 -u : Unlock account
 -d : Delete password
 -e : Expire password

id @user : Show user and group IDs
 > Display identity and group membership information.
 = id [user]
 -u : Show user ID
 -g : Show primary group ID
 -G : Show all group IDs
 -n : Show names

groups @user : Show group membership
 > Display groups associated with a user.

sudo : Execute command as another user
 > Run commands with elevated privileges.
 = sudo [options] command
 -u @user : Run as user
 -i : Login shell
 -s : Shell
 -E : Preserve environment
 -l : List privileges
 -k : Invalidate credentials
 -v : Refresh credentials

kill @pid : Send signal to process
 > Send a signal to a process ID.
 = kill [signal] PID
 -l : List signals
 -s @none : Specify signal

pkill @proc : Signal processes by name
 > Find and signal processes by command name.
 = pkill [options] pattern
 -f : Match full command line
 -u @user : Match user
 -x : Match exact name
 -9 : Force terminate

killall @proc : Terminate processes by name
 > Send signals to processes matching a command name.
 = killall [options] name
 -i : Interactive confirmation
 -w : Wait for termination
 -9 : Force terminate

pgrep @proc : Find processes by name
 > List process IDs matching a name.
 = pgrep [options] pattern
 -a : Show full command line
 -u @user : Match user
 -x : Match exact name
 -f : Match full command line
 -l : Show process name

nice : Start process with adjusted priority
 > Run a command with a modified scheduling priority.
 = nice [options] command
 -n @none : Set niceness value

renice @pid : Change process priority
 > Adjust scheduling priority of running processes.
 = renice [options] priority
 -n : Interpret priority as adjustment
 -u @user : Select user
 -p : Select process ID

lsblk : List block devices
 > Display disks, partitions, and mount points.
 = lsblk [options]
 -f : Show filesystem information
 -a : Show empty devices
 -o @none : Select output columns
 -J : JSON output
 -p : Show full device paths

blkid : Identify block devices
 > Display filesystem UUIDs and labels.
 = blkid [device]
 -o @none : Output format
 -s @none : Select field
 -L @none : Find by label
 -U @none : Find by UUID

mount : Mount filesystem
 > Attach a filesystem to a directory.
 = mount [options] device directory
 -a : Mount all configured filesystems
 -t @none : Filesystem type
 -o @none : Mount options
 -r : Read-only mount
 -v : Verbose output

umount : Unmount filesystem
 > Detach a mounted filesystem.
 = umount [options] target
 -a : Unmount all
 -f : Force unmount
 -l : Lazy unmount
 -R : Recursively unmount

df : Show filesystem disk usage
 > Display available and used filesystem space.
 = df [options]
 -h : Human-readable sizes
 -T : Show filesystem type
 -i : Show inode usage

free : Show memory usage
 > Display used and available memory.
 = free [options]
 -h : Human-readable output
 -m : Show megabytes
 -g : Show gigabytes
 -s @none : Refresh interval

timedatectl : Manage system time
 > Inspect and configure system clock and timezone.
 = timedatectl <command>
 status : Show time configuration
 list-timezones : List timezones
 set-timezone @none : Set timezone
 set-time @none : Set system time
 set-ntp @none : Enable or disable network time sync

hostnamectl : Manage hostname
 > Inspect and configure system hostname.
 = hostnamectl <command>
 status : Show hostname information
 hostname : Show or set hostname
 set-hostname @none : Set hostname
