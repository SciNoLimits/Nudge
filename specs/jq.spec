jq @none @files : Query JSON
 !'.' | : Pretty-print
 !'keys' | : List keys
 !'length' | : Count items
 !-r '.|' : Read a field as plain text
 !-c '.[]' | : One item per line
 !'map(select(.|))' : Filter an array
 -r,--raw-output : Print strings without quotes
 -c,--compact-output : One line per value
 -s,--slurp : Read all input into an array
 -n,--null-input : Start without input
 -S,--sort-keys : Sort object keys
 -e,--exit-status : Fail on false or null
 --arg @none : Pass a string variable
