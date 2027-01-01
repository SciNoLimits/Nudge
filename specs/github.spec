@pr = gh pr list --limit 30 --json number,title -q '.[] | "\(.number)\t\(.title)"' 2>/dev/null
@issue = gh issue list --limit 30 --json number,title -q '.[] | "\(.number)\t\(.title)"' 2>/dev/null
@wf = gh workflow list --json name -q '.[].name' 2>/dev/null
@remote = git remote

gh : GitHub CLI
 > Work with pull requests, issues, Actions runs, repositories, and releases from the terminal.
 = gh <command> <subcommand> [options]

 pr : Manage pull requests
  > Create, checkout, view, diff, merge, or review pull requests.
  = gh pr <subcommand> [options]

  create : Create a pull request
   --fill : Use commit information for title and body
   --draft : Mark pull request as draft
   --web : Open browser to create PR
   --base @br : Target branch
   --head @br : Source branch
   -t,--title @none : Pull request title
   -b,--body @none : Pull request description
   -a,--assignee @none : Assign user
   -r,--reviewer @none : Request reviewer
   -l,--label @none : Add label
   -m,--milestone @none : Set milestone

  list : List pull requests
   -a,--assignee @none : Filter by assignee
   -A,--author @none : Filter by author
   -B,--base @br : Filter by base branch
   -H,--head @none : Filter by head branch
   -s,--state : Filter by state
   -L,--limit @none : Maximum results
   --draft : Show draft PRs
   --json @none : Output JSON

  status : Show relevant pull request status
  view @pr : View pull request
   --web : Open in browser
   --comments : Show comments
   --json @none : Output JSON

  checkout @pr : Check out pull request locally
   -b @none : Create local branch

  merge @pr : Merge pull request
   --squash : Squash commits
   --merge : Merge commits
   --rebase : Rebase commits
   --delete-branch : Delete branch after merge
   --auto : Enable auto-merge
   --admin : Bypass requirements

  diff @pr : View pull request changes
  checks @pr : Show CI status
  close @pr : Close pull request
  reopen @pr : Reopen pull request
  ready @pr : Mark pull request ready for review
  review @pr : Submit a review
   --approve : Approve pull request
   --request-changes : Request changes
   --comment : Leave a comment

 issue : Manage issues
  > Open, filter, comment on, edit, and close repository issues.
  = gh issue <subcommand> [options]

  create : Create an issue
   -t,--title @none : Issue title
   -b,--body @none : Issue description
   -a,--assignee @none : Assign user
   -l,--label @none : Add label
   -m,--milestone @none : Set milestone
   --web : Open browser

  list : List issues
   -a,--assignee @none : Filter by assignee
   -A,--author @none : Filter by author
   -l,--label @none : Filter by label
   -s,--state : Filter by state
   -L,--limit @none : Maximum results
   --json @none : Output JSON

  status : Show relevant issue status
  view @issue : View issue
   --web : Open in browser
   --comments : Show comments
   --json @none : Output JSON

  close @issue : Close issue
  reopen @issue : Reopen issue
  comment @issue : Comment on issue
   -b,--body @none : Comment text
   --edit-last : Edit last comment
  edit @issue : Edit issue
   -t,--title @none : Change title
   -b,--body @none : Change description
   -a,--add-assignee @none : Add assignee
   -l,--add-label @none : Add label
  delete @issue : Delete issue

 run : Manage workflow runs
  > Inspect, watch, and rerun GitHub Actions workflow runs.
  = gh run <subcommand> [options]

  list : List workflow runs
   -w,--workflow @wf : Filter by workflow
   -b,--branch @br : Filter by branch
   -s,--status : Filter by status
   -L,--limit @none : Maximum results
   --json @none : Output JSON

  view : View workflow run
   --log : Show full logs
   --log-failed : Show failed-step logs
   -v,--verbose : Show detailed information

  watch : Watch run until completion
   --exit-status : Exit with run status

  rerun : Rerun workflow
   --failed : Rerun failed jobs only
   --debug : Enable debug logging

  cancel : Cancel workflow run
  download : Download workflow artifacts

 workflow : Manage workflows
  > List, inspect, and manually trigger GitHub Actions workflows.
  = gh workflow <subcommand> [options]

  list : List workflows
   -a,--all : Include disabled workflows
   --json @none : Output JSON

  view @wf : View workflow details
  run @wf : Trigger workflow
   -b,--branch @br : Select branch
   -f,--field @none : Set input field
   -F,--raw-field @none : Set raw input field
   --ref @br : Select ref

  enable @wf : Enable workflow
  disable @wf : Disable workflow

 repo : Manage repositories
  > Clone, view, fork, create, sync, and edit repositories.
  = gh repo <subcommand> [options]

  clone : Clone repository
   --fork : Clone fork instead
   -- -- : Pass options to git clone

  create : Create repository
   --public : Public repository
   --private : Private repository
   --internal : Internal repository
   --clone : Clone after creation
   --add-readme : Initialize with README
   --gitignore @none : Select gitignore template
   --license @none : Select license

  view : View repository
   --web : Open in browser
   --branch @br : View branch
   --json @none : Output JSON

  fork : Fork repository
   --clone : Clone fork
   --remote : Add fork remote
   --org @none : Target organization

  sync : Sync fork with parent
   --force : Force sync
   --branch @br : Select branch

  edit : Edit repository settings
  archive : Archive repository
  unarchive : Unarchive repository

 release : Manage releases
  > List, view, download, and publish tagged releases.
  = gh release <subcommand> [options]

  create @br : Create release from tag or branch
   --draft : Create draft release
   --prerelease : Mark as prerelease
   --generate-notes : Generate release notes
   --notes @none : Release notes
   --title @none : Release title
   -t,--target @br : Target branch
   -n,--notes-file @files : Read notes from file
   -F,--notes-start-tag @tag : Start release notes from tag
   --latest : Mark as latest

  list : List releases
   -L,--limit @none : Maximum results
   --json @none : Output JSON

  view @tag : View release
   --web : Open in browser
   --json @none : Output JSON

  download @tag : Download release assets
   -D,--dir @dirs : Download directory
   -p,--pattern @none : Asset pattern

  delete @tag : Delete release
  edit @tag : Edit release
  upload @tag : Upload release assets

 auth : Authenticate GitHub CLI
  > Manage GitHub authentication and credentials.
  = gh auth <subcommand>

  login : Authenticate with GitHub
   --web : Authenticate through browser
   --with-token : Authenticate using token
   -h,--hostname @none : GitHub hostname
   -s,--scopes @none : Authentication scopes

  logout : Log out
  status : Show authentication status
  refresh : Refresh authentication
  setup-git : Configure Git authentication

 browse : Open repository in browser
  -b,--branch @br : Open branch
  -c,--commit : Open current commit
  -p,--projects : Open projects

 gist : Manage GitHub Gists
  create @files : Create gist
   -d,--desc @none : Gist description
   -p,--public : Public gist
   -c,--clone : Clone after creation
  list : List gists
  view : View gist
  edit : Edit gist
  delete : Delete gist

 api : Make authenticated GitHub API requests
  -X,--method @none : HTTP method
  -H,--header @none : HTTP header
  -f,--field @none : API field
  -F,--raw-field @none : Raw API field
  --paginate : Fetch all pages
  --jq @none : Filter JSON response
  --silent : Suppress response body

 search : Search GitHub
  repos : Search repositories
  code : Search code
  issues : Search issues and PRs
  commits : Search commits
  prs : Search pull requests
  -L,--limit @none : Maximum results
  --language @none : Filter language
  --sort @none : Sort results

 extension : Manage CLI extensions
  list : List extensions
  install @none : Install extension
  upgrade : Upgrade extensions
  remove @none : Remove extension

 alias : Manage command aliases
  list : List aliases
  set @none : Create alias
  delete @none : Delete alias

 config : Manage GitHub CLI configuration
  get @none : Get configuration
  set @none : Set configuration
  clear @none : Clear configuration
  list : List configuration