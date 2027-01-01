@make = sed -n 's/^\([A-Za-z0-9_][A-Za-z0-9_./-]*\):.*/\1/p' Makefile

make @make : GNU Make build system
 > Execute Makefile targets and manage project builds.
 = make [options] [target]
 -j : Run parallel jobs
 -j @none : Specify number of jobs
 -n : Dry run
 -B : Force rebuild
 -C @dirs : Change directory
 -f @files : Specify Makefile
 -k : Continue after errors
 -s : Silent mode
 -p : Print database
 -q : Check whether targets are up to date
 -t : Touch targets instead of rebuilding
 -e : Environment overrides Makefile variables

cmake : Cross-platform build configuration
 > Configure, build, test, and install projects.
 = cmake <command> [options]
 -S @dirs : Specify source directory
 -B @dirs : Specify build directory
 --build @dirs : Build project
 --install @dirs : Install project
 --preset @none : Configure preset
 --build-preset @none : Build preset
 --list-presets : List available presets
 --fresh : Start fresh configuration
 --find-package : Find package
 --graphviz @files : Generate dependency graph
 --version : Show version

gcc,g++ : C/C++ compiler
 > Compile and link C and C++ programs.
 = gcc [options] <source files>
 -o @files : Output file
 -I @dirs : Include directory
 -L @dirs : Library directory
 -c : Compile only
 -g : Debug information
 -O0,-O1,-O2,-O3,-Os : Optimization level
 -Wall : Enable common warnings
 -Wextra : Enable extra warnings
 -Werror : Treat warnings as errors
 -std @none : Language standard
 -shared : Build shared library
 -fPIC : Position-independent code
 -pthread : Enable threads
 -E : Preprocess only
 -S : Generate assembly
 -M : Generate dependencies
 -v : Verbose output
 -static : Static linking