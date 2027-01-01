mongosh : MongoDB shell
 > Connect to MongoDB and execute JavaScript queries.
 = mongosh [options] [connection]
 --host @none : Database host
 --port @none : Database port
 --username @none : Database user
 --password : Prompt for password
 --authenticationDatabase @none : Authentication database
 --authenticationMechanism @none : Authentication mechanism
 --database @none : Default database
 --eval @none : Execute JavaScript
 --file @files : Execute script file
 --norc : Skip startup configuration
 --quiet : Suppress startup messages
 --tls : Enable TLS
 --tlsCAFile @files : CA certificate

mongodump : MongoDB backup
 > Export MongoDB databases and collections.
 = mongodump [options]
 --host @none : Database host
 --port @none : Database port
 --username @none : Database user
 --password : Prompt for password
 --db @none : Database name
 --collection @none : Collection name
 --out @dirs : Output directory
 --archive @files : Archive output
 --gzip : Compress backup
 --authenticationDatabase @none : Authentication database

mongorestore : MongoDB restore
 > Restore MongoDB data from a dump or archive.
 = mongorestore [options] [directory]
 --host @none : Database host
 --port @none : Database port
 --username @none : Database user
 --password : Prompt for password
 --db @none : Target database
 --collection @none : Target collection
 --drop : Drop collections before restore
 --gzip : Restore compressed dump
 --archive @files : Archive input
 --nsInclude @none : Include namespace
 --nsExclude @none : Exclude namespace
