@mysqldb = mysql -N -e 'SHOW DATABASES' 2>/dev/null

mysql : MySQL and MariaDB client
 > Connect to a server and execute SQL statements.
 = mysql [options] [database]
 -h @none : Database host
 -P @none : Database port
 -u @none : Database user
 -p : Prompt for password
 -D @mysqldb : Select database
 -e @none : Execute SQL statement
 -N : Skip column names
 -B : Batch mode
 -A : Disable automatic database selection
 --ssl-mode @none : SSL mode
 --default-character-set @none : Character set

mysqldump : MySQL backup
 > Export MySQL or MariaDB databases.
 = mysqldump [options] database
 -h @none : Database host
 -P @none : Database port
 -u @none : Database user
 -p : Prompt for password
 -d : Structure only
 -t : Data only
 -B : Include database creation
 -r @files : Output file
 --single-transaction : Consistent InnoDB snapshot
 --no-data : Exclude table data
 --no-create-info : Exclude table definitions
 --all-databases : Export all databases
 --tables : Specify tables

mysqladmin : MySQL administration
 > Inspect and administer a MySQL server.
 = mysqladmin [options] command
 -h @none : Database host
 -P @none : Database port
 -u @none : Database user
 -p : Prompt for password
 status : Show server status
 version : Show server version
 ping : Check server availability
 processlist : Show active queries
 create @none : Create database
 drop @none : Drop database
 shutdown : Shut down server
 reload : Reload privileges
