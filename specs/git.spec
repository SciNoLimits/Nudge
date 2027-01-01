@br = git for-each-ref --sort=-HEAD --format='%(refname:short)%09%(if:equals=*)%(HEAD)%(then)current%(else)%(refname)%(end)' refs/heads refs/remotes refs/tags
@branch = git for-each-ref --format='%(refname:short)' refs/heads
@remote = git remote
@changed = git status --porcelain | sed 's/^\(..\) \(.*\)$/\2\t\1/'
@stash = git stash list --format='%gd%x09%s'
@tag = git tag --list

git : Version control
 > Manage repositories, branches, commits, remotes, and stashes.
 = git <subcommand> [options]

 !commit -m '|' : Commit shortcut

 status : Show working tree state
  > Display differences between HEAD, the index, and working tree.
  = git status [-s|--short]
  -s,--short : Short format
  -b,--branch : Show branch information
  --ignored : Show ignored files
  --porcelain : Machine-readable output

 add @changed : Stage changes
  > Add file contents to the staging area.
  = git add [options] <pathspec>
  -p,--patch : Stage changes interactively
  -A,--all : Stage all changes
  -u,--update : Stage tracked changes
  -f,--force : Add ignored files
  -n,--dry-run : Preview additions

 commit : Record changes
  > Create a commit from staged changes.
  = git commit [options]
  -m,--message @none : Commit message
  -a,--all : Automatically stage tracked changes
  --amend : Edit last commit
  --no-edit : Reuse commit message
  --allow-empty : Allow empty commit
  -S : Sign commit

 checkout @br : Switch or restore
  > Switch branches or check out files and commits.
  = git checkout [-b] <branch>
  -b @none : Create new branch
  -B @none : Create or reset branch
  -f,--force : Force checkout
  --detach : Detach HEAD

 switch @branch : Switch local branch
  > Switch between local branches.
  = git switch <branch>
  -c,--create @none : Create branch
  -C,--force-create @none : Create or reset branch
  -d,--detach : Detach HEAD
  -f,--force : Force switch

 restore @changed : Restore working tree files
  > Restore files from the index or another source.
  = git restore [options] <pathspec>
  --staged : Restore staging area
  --worktree : Restore working tree
  --source @br : Restore from ref
  -p,--patch : Restore interactively

 branch @branch : Manage local branches
  > List, create, rename, and delete branches.
  = git branch [options]
  -a,--all : List all branches
  -r,--remotes : List remote branches
  -d,--delete : Delete merged branch
  -D : Force delete branch
  -m,--move : Rename branch
  -M : Force rename branch
  -vv : Show tracking information
  --merged : Show merged branches
  --no-merged : Show unmerged branches

 merge @br : Merge branches
  > Join branch histories.
  = git merge <branch>
  --abort : Abort merge
  --continue : Continue merge
  --no-ff : Create merge commit
  --squash : Squash changes
  --ff-only : Fast-forward only

 rebase @br : Reapply commits
  > Reapply commits on top of another base.
  = git rebase <branch>
  --abort : Abort rebase
  --continue : Continue rebase
  --skip : Skip current commit
  -i,--interactive : Interactive rebase
  --onto @br : Rebase onto another ref

 cherry-pick @br : Apply commits
  > Apply changes introduced by existing commits.
  = git cherry-pick <commit>
  --abort : Abort operation
  --continue : Continue operation
  --no-commit : Apply without committing
  -e,--edit : Edit commit message

 reset @br : Reset repository state
  > Move HEAD and optionally update the index and working tree.
  = git reset [mode] [<ref>]
  --soft : Keep changes staged
  --mixed : Keep changes unstaged
  --hard : Reset working tree
  --merge : Reset while preserving local changes
  --keep : Preserve local changes

 revert @br : Revert commits
  > Create a commit that reverses an earlier commit.
  = git revert <commit>
  --abort : Abort revert
  --continue : Continue revert
  --no-commit : Revert without committing
  -e,--edit : Edit commit message

 diff @br : Show differences
  > Compare working tree, index, commits, and branches.
  = git diff [<ref>]
  --staged,--cached : Compare staged changes
  --stat : Show change statistics
  --name-only : Show changed filenames
  --name-status : Show file status
  --check : Check whitespace errors
  --word-diff : Show word-level differences

 log @br : Show commit history
  > Browse repository history.
  = git log [options]
  --oneline : Compact history
  --graph : Draw commit graph
  --all : Show all refs
  --decorate : Show ref names
  --stat : Show file statistics
  -p,--patch : Show patches
  -n @none : Limit number of commits
  --author @none : Filter by author
  --since @none : Show commits after date
  --until @none : Show commits before date
  --grep @none : Search commit messages

 show @br : Show object
  > Display commit, tag, or other Git object.
  = git show [<object>]
  --stat : Show statistics
  --format @none : Format output
  --name-only : Show changed filenames

 push @remote @branch : Upload commits
  > Update remote branches with local commits.
  = git push <remote> <branch>
  -u,--set-upstream : Set upstream
  -f,--force : Force push
  --force-with-lease : Safer force push
  --tags : Push all tags
  --delete : Delete remote branch
  --dry-run : Preview push

 pull @remote @branch : Fetch and integrate
  > Fetch remote changes and merge or rebase them.
  = git pull <remote> <branch>
  --rebase : Rebase instead of merge
  --ff-only : Fast-forward only
  --no-rebase : Merge instead of rebase
  --prune : Remove deleted remote refs

 fetch @remote : Download refs
  > Download objects and refs from a remote.
  = git fetch <remote>
  --all : Fetch all remotes
  --prune : Remove deleted remote refs
  --tags : Fetch tags
  --depth @none : Limit history depth

 clone : Copy repository
  > Clone a remote repository.
  = git clone [options] <repository>
  --depth @none : Shallow clone
  -b,--branch @none : Clone specific branch
  --single-branch : Clone one branch
  --recursive : Clone submodules
  --recurse-submodules : Clone with submodules
  --bare : Create bare repository

 init @dirs : Initialize repository
  > Create an empty Git repository.
  = git init [directory]
  --bare : Create bare repository
  -b,--initial-branch @none : Set initial branch

 tag @tag : Manage tags
  > Create, list, and delete tags.
  = git tag [options]
  -a,--annotate : Create annotated tag
  -d,--delete : Delete tag
  -f,--force : Replace existing tag
  -n : Show tag messages
  -v,--verify : Verify tag signature
  -m,--message @none : Tag message

 remote : Manage remotes
  > Manage remote repository connections.
  = git remote <command>
  -v,--verbose : Show remote URLs
  add : Add remote
  remove @remote : Remove remote
  rename @remote : Rename remote
  set-url @remote : Change remote URL
  get-url @remote : Show remote URL
  prune @remote : Remove stale refs
  show @remote : Show remote details

 stash : Shelve changes
  > Temporarily save and restore working tree changes.
  = git stash <command>
  push : Save changes
   -m,--message @none : Stash message
   -u,--include-untracked : Include untracked files
   -a,--all : Include ignored files
   -p,--patch : Select changes interactively
  pop @stash : Apply and remove stash
  apply @stash : Apply stash
  drop @stash : Delete stash
  list : List stashes
  show @stash : Show stash changes
  clear : Delete all stashes

 blame @files : Show line authorship
  > Show who last modified each line.
  = git blame <file>
  -L @none : Select line range
  -w : Ignore whitespace
  -M : Detect moved lines
  -C : Detect copied lines

 bisect : Find problematic commit
  > Use binary search to locate a commit that introduced a bug.
  = git bisect <command>
  start : Start bisect
  bad : Mark commit as bad
  good : Mark commit as good
  reset : End bisect
  skip : Skip commit
  log : Show bisect log

 submodule : Manage submodules
  > Manage nested repositories.
  = git submodule <command>
  add : Add submodule
  update : Update submodules
  init : Initialize submodules
  status : Show submodule status
  foreach : Run command in each submodule
  sync : Synchronize URLs

 worktree : Manage working trees
  > Manage multiple working directories attached to one repository.
  = git worktree <command>
  add : Add working tree
  list : List working trees
  remove : Remove working tree
  move : Move working tree
  prune : Remove stale working trees
  lock : Lock working tree
  unlock : Unlock working tree

 clean : Remove untracked files
  > Remove untracked files from the working tree.
  = git clean [options]
  -n,--dry-run : Preview removal
  -f,--force : Force removal
  -d : Include directories
  -x : Include ignored files
  -X : Remove only ignored files

 gc : Optimize repository
  > Clean up unnecessary files and optimize local storage.
  = git gc [options]
  --aggressive : Aggressive optimization
  --prune @none : Set pruning date

 config : Manage Git configuration
  > Read and write repository or global configuration.
  = git config [options]
  --global : Global configuration
  --local : Repository configuration
  --system : System configuration
  --list : List settings
  --get @none : Get setting
  --unset @none : Remove setting
  --edit : Open configuration editor

 grep @files : Search repository contents
  > Search tracked files for matching text.
  = git grep [options] <pattern>
  -n : Show line numbers
  -i : Ignore case
  -l : Show filenames only
  -w : Match whole words
  -e @none : Search pattern

 apply : Apply a patch to files and/or the index
  --stat : Show diffstat instead of applying
  --numstat : Show numeric diffstat
  --summary : Show condensed summary
  --check : Check if patch applies cleanly
  --index : Apply patch to both index and working tree
  --cached : Apply patch to index only
  --3way : Attempt three-way merge
  --reverse : Apply patch in reverse
  --reject : Leave rejected hunks in reject files
  --whitespace @none : Whitespace handling
  --directory @dirs : Apply patch relative to directory
  --exclude @none : Skip files matching pattern
  --include @none : Include files matching pattern
  --unsafe-paths : Allow paths outside working directory
