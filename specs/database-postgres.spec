@pgdb = psql -lqt 2>/dev/null | cut -d '|' -f1 | sed 's/^ *//;s/ *$//' | grep -v '^$'

psql : PostgreSQL client
 > Connect to PostgreSQL, execute SQL, and inspect database objects.
 = psql [options] [database]
 -h @none : Database host
 -p @none : Database port
 -U @none : Database user
 -d @pgdb : Database name
 -W : Force password prompt
 -c @none : Execute SQL command
 -f @files : Execute SQL file
 -l : List databases
 -A : Unaligned output
 -t : Tuples only
 -x : Expanded output
 -v @none : Set variable
 -1 : Execute as single transaction

pg_dump : PostgreSQL backup
 > Export a PostgreSQL database or selected objects.
 = pg_dump [options] database
 -h @none : Database host
 -p @none : Database port
 -U @none : Database user
 -d @pgdb : Database name
 -f @files : Output file
 -F @none : Archive format
 -t @none : Select table
 -n @none : Select schema
 -s : Schema only
 -a : Data only
 -c : Include drop commands
 --no-owner : Exclude ownership commands
 --no-acl : Exclude access privileges
 --clean : Include cleanup commands
 --create : Include database creation

pg_dumpall : PostgreSQL cluster backup
 > Export all databases and global objects.
 = pg_dumpall [options]
 -h @none : Database host
 -p @none : Database port
 -U @none : Database user
 -f @files : Output file
 -g : Global objects only
 -r : Roles only
 -t : Tablespaces only
 --clean : Include cleanup commands

pg_restore : Restore PostgreSQL archive
 > Restore a database from a pg_dump archive.
 = pg_restore [options] archive
 -h @none : Database host
 -p @none : Database port
 -U @none : Database user
 -d @pgdb : Target database
 -f @files : Output SQL file
 -c : Clean existing objects
 -C : Create database
 -j @none : Parallel jobs
 -l : List archive contents
 -t @none : Restore selected table
 -n @none : Restore selected schema
 --no-owner : Skip ownership restoration
 --no-acl : Skip privileges

createdb : Create PostgreSQL database
 = createdb [options] database
 -h @none : Database host
 -p @none : Database port
 -U @none : Database user
 -O @none : Database owner
 -T @pgdb : Template database

dropdb @pgdb : Delete PostgreSQL database
 = dropdb [options] database
 -h @none : Database host
 -p @none : Database port
 -U @none : Database user
 -i : Interactive confirmation
 -f : Force disconnect clients

pg_isready : Check PostgreSQL availability
 = pg_isready [options]
 -h @none : Database host
 -p @none : Database port
 -U @none : Database user
 -d @pgdb : Database name
 -t @none : Timeout
