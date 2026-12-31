@br = git for-each-ref --sort=-HEAD --format='%(refname:short)%09%(if:equals=*)%(HEAD)%(then)current%(else)%(refname)%(end)' refs/heads refs/remotes refs/tags
@remote = git remote
@changed = git status --porcelain | sed 's/^\(..\) \(.*\)$/\2\t\1/'
@stash = git stash list --format='%gd%x09%s'

git : Version control
 > Manage repositories, branches, commits, remotes, and stashes.
 = git <subcommand> [options]
 status : Show working tree state
  > Displays paths with differences between HEAD, the index, and your working tree.
  = git status [-s|--short]
  -s,--short : Short format
 add @changed : Stage changes
 !commit -m '|' : Git commit shortcut
 commit @files : Record changes
  -m,--message @none : Commit message
  --amend : Edit last commit
 checkout @br : Switch or restore
  > Switch branches or restore working tree files using live branch and tag refs.
  = git checkout [-b] <branch>
  -b @none : New branch
 switch @br : Switch branch
  > Move HEAD to an existing branch or pass -c to create a new branch.
  = git switch [-c] <branch>
  -c @none : New branch
 restore @changed : Discard changes
 branch @br : Manage branches
 merge @br : Merge a branch
 rebase @br : Reapply commits
 cherry-pick @br : Apply a commit
 reset @br : Move HEAD
 revert @br : Undo a commit
 diff @br : Show changes
  > Show changes between commits, commit and working tree, or branches.
  = git diff [<ref>]
 log @br : History
 show @br : Show an object
 push @remote @br : Upload commits
  > Updates remote refs along with associated objects. Suggests remotes and branches.
  = git push <remote> <branch> [--force-with-lease]
  --force-with-lease : Safer force push
 pull @remote @br : Fetch and merge
  > Incorporates changes from a remote repository into the current branch.
  = git pull <remote> <branch>
 fetch @remote : Download refs
 clone : Copy a repository
 init @dirs : New repository
 tag @br : Manage tags
 remote : Manage remotes
  add : Add a remote
  remove @remote : Remove a remote
 stash : Shelve changes
  > Temporarily save dirty working state and pop or apply entries by message.
  = git stash push|pop|apply|drop|list
  push : Stash now
  pop @stash : Apply and drop
  apply @stash : Apply
  drop @stash : Delete
  list : List stashes
 bisect : Find a bad commit
 blame @files : Who changed each line
 submodule : Submodules
 worktree : Multiple working trees
