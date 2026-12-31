@pr = gh pr list --limit 30 --json number,title -q '.[] | "\(.number)\t\(.title)"' 2>/dev/null
@issue = gh issue list --limit 30 --json number,title -q '.[] | "\(.number)\t\(.title)"' 2>/dev/null
@wf = gh workflow list --json name -q '.[].name' 2>/dev/null

gh : GitHub CLI
 pr : Manage pull requests
  create : Create a pull request
   --fill : Use commit info for title and body
   --draft : Mark pull request as a draft
   --web : Open browser to create PR
  list : List pull requests in a repository
  status : Show status of relevant pull requests
  view @pr : View a pull request
  checkout @pr : Check out a pull request in git
  merge @pr : Merge a pull request
   --squash : Squash commits into one
   --rebase : Rebase commits onto base branch
   --delete-branch : Delete local and remote branch after merge
  diff @pr : View changes in a pull request
  checks @pr : Show CI status for a pull request
 issue : Manage issues
  create : Create a new issue
  list : List issues in a repository
  status : Show status of relevant issues
  view @issue : View an issue
  close @issue : Close an issue
  reopen @issue : Reopen a closed issue
 repo : Manage repositories
  clone : Clone a repository locally
  create : Create a new repository
  view : View a repository
   --web : Open repository in the browser
  sync : Sync a fork with its parent
 run : View details about workflow runs
  list : List recent workflow runs
  view : View a summary of a workflow run
  watch : Watch a run until it completes
  rerun : Rerun a failed run
 workflow : View details about GitHub Actions workflows
  list : List workflows
  run @wf : Run a workflow by creating a workflow_dispatch event
 release : Manage releases
  create @br : Create a new release
  list : List releases in a repository
  view : View information about a release
  download : Download assets from a release
 auth : Authenticate gh and git with GitHub
  login,logout,status,refresh : Auth action
