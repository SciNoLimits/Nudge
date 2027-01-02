@just = just --summary 2>/dev/null | tr ' ' '\n'

just @just : Run a recipe
 -l,--list : List recipes
 -n,--dry-run : Print commands without running them
 -s,--show @just : Show a recipe
 -f,--justfile @files : Use another justfile
 --choose : Pick a recipe interactively
 --fmt : Format the justfile
 --init : Create a justfile
 --evaluate : Print variables
