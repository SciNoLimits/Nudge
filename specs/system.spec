@unit = systemctl list-unit-files --no-legend | awk '{print $1}'
@pid = ps -eo pid=,comm= | awk '{print $1 "\t" $2}'
@proc = ps -eo comm= | sort -u
@host = awk '$1=="Host"{for(i=2;i<=NF;i++) if($i !~ /[*?]/) print $i}' ~/.ssh/config
@user = cut -d: -f1 /etc/passwd
@group = cut -d: -f1 /etc/group
@aptpkg = apt-cache pkgnames | sort
@instpkg = dpkg-query -W -f '${Package}\n'
@kres = printf '%s\n' pods services deployments nodes namespaces configmaps secrets ingress jobs
@pod = kubectl get pods -o name
@tmux = tmux ls -F '#S'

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

tmux : Terminal multiplexer
 attach,kill-session : Session command
  -t @tmux : Target
 new,ls : Command

ssh @host : Remote shell
scp,rsync : Copy, local or remote
ping @host : Test host
ip : Networking
 addr,link,route,neigh : Object
ss : Sockets
curl : Transfer URL
wget : Download
chown @user @files : Ownership
chgrp @group @files : Group
kill @pid : Signal a process
pkill,killall @proc : Signal by name
