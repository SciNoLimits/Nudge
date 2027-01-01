cd @dirs : Change directory
pushd @dirs : Push directory onto stack
popd : Pop directory from stack

mkdir @dirs : Create directory
rmdir @dirs : Remove empty directory

ls @dirs : List files and directories
cp @files @dirs : Copy files
mv @files @dirs : Move or rename files
rm @files : Remove files
ln @files @dirs : Create links
chmod @files : Change permissions

cat @files : Print file contents
less @files : View file page by page
head @files : Show first lines
tail @files : Show last lines

grep @files : Search text
find @dirs : Find files and directories
sed @files : Edit text streams
awk @files : Process structured text
sort @files : Sort lines
uniq @files : Remove duplicate adjacent lines
wc @files : Count lines, words, and bytes

tar @files : Archive files
zip @files : Create ZIP archives
unzip @files : Extract ZIP archives

df @dirs : Show filesystem disk space
du @dirs : Show directory disk usage
free : Show memory usage

top : Monitor processes
htop : Interactive process monitor
ps : List processes

man @commands : Read command manuals
which @commands : Locate executable commands
type @commands : Identify command types
whereis @commands : Locate binaries and manuals
apropos @commands : Search manual descriptions

touch @files : Create or update files
file @files : Identify file types
stat @files : Display file information

realpath @files : Resolve absolute file paths
basename @files : Extract filename from path
dirname @files : Extract directory from path
readlink @files : Read symbolic link targets

cut @files : Extract columns or fields
tr : Translate or delete characters
diff @files @files : Compare files
tee @files : Write output to file and stdout
xargs @commands : Build and execute commands from input

env @commands : Display or modify environment and run commands