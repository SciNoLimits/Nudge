sqlite3 : SQLite database client
 > Open SQLite databases and execute SQL statements.
 = sqlite3 [options] [database]
 -readonly : Open read-only
 -readwrite : Open read-write
 -create : Create database if missing
 -header : Show column headers
 -column : Column-aligned output
 -json : JSON output
 -csv : CSV output
 -line : One value per line
 -table : Table output
 -separator @none : Set column separator
 -init @files : Initialization SQL file
 -cmd @none : Execute SQL command
 -bail : Stop on error
 -echo : Echo commands
 -version : Show version
 .tables : List tables
 .schema : Show schema
 .databases : List databases
 .indexes : List indexes
 .dump : Export SQL
 .backup @files : Create backup
 .restore @files : Restore backup
 .read @files : Execute SQL file
 .output @files : Set output file
 .mode @none : Set output mode
 .headers @none : Toggle headers
 .quit : Exit shell
