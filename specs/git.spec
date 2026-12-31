@br = git for-each-ref --sort=-HEAD --format='%(refname:short)%09%(if)%(HEAD)%(then)%(if:equals=*)%(HEAD)%(then)current%(end)%(end)' refs/heads refs/remotes refs/tags
@remote = git remote
@changed = git status --porcelain | cut -c4-
@stash = git stash list --format='%gd%x09%s'

git : Version control
 status : Show working tree state
  -s,--short : Short format
 add @changed : Stage changes
 !commit -m '|' : Git commit shortcut
 commit @files : Record changes
  -m,--message @none : Commit message
  --amend : Edit last commit
 checkout @br : Switch or restore
  -b @none : New branch
 switch @br : Switch branch
  -c @none : New branch
 restore @changed : Discard changes
 branch @br : Manage branches
 merge @br : Merge a branch
 rebase @br : Reapply commits
 cherry-pick @br : Apply a commit
 reset @br : Move HEAD
 revert @br : Undo a commit
 diff @br : Show changes
 log @br : History
 show @br : Show an object
 push @remote @br : Upload commits
  --force-with-lease : Safer force push
 pull @remote @br : Fetch and merge
 fetch @remote : Download refs
 clone : Copy a repository
 init @dirs : New repository
 tag @br : Manage tags
 remote : Manage remotes
  add : Add a remote
  remove @remote : Remove a remote
 stash : Shelve changes
  push : Stash now
  pop @stash : Apply and drop
  apply @stash : Apply
  drop @stash : Delete
  list : List stashes
 bisect : Find a bad commit
 blame @files : Who changed each line
 submodule : Submodules
 worktree : Multiple working trees
