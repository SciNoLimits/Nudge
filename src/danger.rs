//! Spots command lines that delete or overwrite something.
use crate::engine::{strip_prefixes, tokenize};

/// (programs, subcommands in order, flags of which one is needed, what happens)
/// `|` separates alternatives; an empty field matches anything.
const RULES: &[(&str, &str, &str, &str)] = &[
    ("git", "push", "-f|--force|--mirror", "Overwrites history on the remote"),
    ("git", "push", "-d|--delete", "Deletes the branch on the remote"),
    ("git", "reset", "--hard", "Discards uncommitted changes"),
    ("git", "clean", "-f|--force", "Permanently deletes untracked files"),
    ("git", "branch", "-D", "Deletes the branch even if unmerged"),
    ("git", "checkout|switch", "-f|--force", "Discards uncommitted changes"),
    ("git", "stash drop|clear", "", "Deletes stashed work"),
    ("rm", "", "-r|-R|-f|--recursive|--force", "Deletes without asking, with no undo"),
    ("dd|shred|wipefs", "", "", "Can destroy the data on a file or disk"),
    ("shutdown|reboot|poweroff", "", "", "Takes this machine down"),
    ("systemctl", "reboot|poweroff|halt", "", "Takes this machine down"),
    ("terraform", "destroy", "", "Destroys the managed infrastructure"),
    ("terraform", "apply", "-destroy|-auto-approve", "Changes infrastructure without asking"),
    ("terraform", "state rm", "", "Makes Terraform forget a resource"),
    ("terraform", "workspace delete", "", "Deletes the workspace"),
    ("kubectl", "delete|drain", "", "Removes workloads from the cluster"),
    ("helm", "uninstall|delete", "", "Removes the release from the cluster"),
    ("docker", "prune", "", "Deletes unused Docker data"),
    ("docker", "volume rm", "", "Deletes the volume and its data"),
    ("docker", "compose down", "-v|--volumes", "Deletes the project's volumes"),
    ("docker", "rm|rmi", "-f|--force", "Force removes, even if in use"),
    ("aws", "s3 rm|rb", "", "Deletes data in S3"),
    ("aws", "s3 sync", "--delete", "Deletes files missing from the source"),
    ("aws", "ec2 terminate-instances", "", "Permanently terminates instances"),
    ("gcloud", "delete", "", "Deletes cloud resources"),
    ("gcloud", "storage rm", "", "Deletes data in Cloud Storage"),
    ("gh", "delete", "", "Deletes it on GitHub"),
    ("npm|pnpm", "unpublish", "", "Removes a published package"),
    ("apt|apt-get", "remove|purge|autoremove", "", "Uninstalls packages"),
    ("redis-cli", "flushall|flushdb", "", "Erases the database"),
    ("dropdb", "", "", "Deletes the whole database"),
];

/// `-f` also matches inside a cluster such as `-rf`.
fn has_flag(word: &str, flag: &str) -> bool {
    word == flag
        || (flag.len() == 2
            && word.starts_with('-')
            && !word.starts_with("--")
            && word.contains(&flag[1..]))
}

fn one_of(alternatives: &str, word: &str) -> bool {
    alternatives.split('|').any(|a| a.eq_ignore_ascii_case(word))
}

/// What running `line` would destroy, if anything.
pub fn check(line: &str) -> Option<&'static str> {
    let words = strip_prefixes(tokenize(line).0);
    let program = words.first()?.rsplit('/').next()?.to_string();
    let rest = &words[1..];
    if rest.iter().any(|w| w == "--dry-run") {
        return None;
    }
    if program.starts_with("mkfs") {
        return Some("Formats the disk, erasing its data");
    }
    RULES.iter().find_map(|(programs, path, flags, reason)| {
        let mut positional = rest.iter().filter(|w| !w.starts_with('-'));
        let matched = one_of(programs, &program)
            && path.split_whitespace().all(|p| positional.any(|w| one_of(p, w)))
            && (flags.is_empty()
                || rest.iter().any(|w| flags.split('|').any(|f| has_flag(w, f))));
        matched.then_some(*reason)
    })
}

#[cfg(test)]
mod tests {
    use super::check;

    #[test]
    fn warns_only_when_something_is_lost() {
        for line in [
            "terraform destroy", "git push --force", "git push origin -f", "sudo rm -rf /tmp/x",
            "docker compose down -v", "git stash clear", "ls | xargs rm -f", "kubectl delete pod a",
        ] {
            assert!(check(line).is_some(), "{line}");
        }
        for line in [
            "git push", "terraform plan", "rm notes.txt", "git clean -n", "docker run --rm x",
            "git commit -m 'reset --hard'", "git clean -fd --dry-run",
        ] {
            assert!(check(line).is_none(), "{line}");
        }
    }
}
