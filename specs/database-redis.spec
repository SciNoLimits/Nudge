@rediskeys = redis-cli --raw --scan 2>/dev/null

redis-cli : Redis client
 > Connect to Redis and inspect or modify keys and server state.
 = redis-cli [options]
 -h @none : Redis host
 -p @none : Redis port
 -n @none : Database number
 -a : Password authentication
 --user @none : ACL username
 --tls : Enable TLS
 --raw : Raw output
 --scan : Iterate keys
 --pattern @none : Match key pattern
 --bigkeys : Find large keys
 --latency : Measure latency
 --stat : Show server statistics
 --rdb @files : Export RDB snapshot
 ping : Test connection
 info : Show server information
 dbsize : Count keys
 keys @none : Find matching keys
 get @rediskeys : Get string value
 set @none : Set string value
 del @rediskeys : Delete keys
 exists @rediskeys : Check key existence
 type @rediskeys : Show key type
 ttl @rediskeys : Show key expiration
 expire @rediskeys : Set key expiration
 flushdb : Delete current database keys
 flushall : Delete all database keys

redis-server : Redis server
 > Start a Redis server instance.
 = redis-server [configuration]
 --port @none : Listen port
 --bind @none : Bind address
 --daemonize @none : Run as daemon
 --dir @dirs : Working directory
 --logfile @files : Log file
 --requirepass @none : Set password
 --appendonly @none : Enable append-only persistence
 --maxmemory @none : Memory limit
