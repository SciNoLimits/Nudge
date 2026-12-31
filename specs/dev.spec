@make = sed -n 's/^\([A-Za-z0-9_][A-Za-z0-9_./-]*\):\([^=].*\)\{0,1\}$/\1/p' Makefile
@npm = python3 -c "import json;print(*json.load(open('package.json'))['scripts'],sep='\n')"
@conda = conda env list | awk '!/^#/{print $1}'

pip,pip3 : Python packages
 install,uninstall,list,show,freeze : Command

npm : Node packages
 run @npm : Run script
 install,ci,test,start,init,publish : Command

conda : Environments
 activate @conda : Activate
 create,install,list,deactivate,env : Command

make @make : Build targets
cmake : Configure builds
gcc,g++ : Compiler
python,python3 : Python
code : Editor
vim,nano : Editor
