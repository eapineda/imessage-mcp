use std::process::Command;

const MAX_ANCESTORS: usize = 8;

/// Names of this process's ancestors, nearest first, so a permission error can say which app needs the grant.
/// Empty when launchd started this process, which makes this binary the one macOS grants access to.
pub fn launcher_chain() -> Vec<String> {
    let mut names = Vec::new();
    let mut pid = std::os::unix::process::parent_id();
    while pid > 1 && names.len() < MAX_ANCESTORS {
        let Some((parent, name)) = parent_and_name(pid) else { break };
        names.push(name);
        pid = parent;
    }
    names
}

fn parent_and_name(pid: u32) -> Option<(u32, String)> {
    let output = Command::new("/bin/ps").args(["-o", "ppid=,comm=", "-p", &pid.to_string()]).output().ok()?;
    let line = String::from_utf8_lossy(&output.stdout);
    let (parent, command_path) = line.trim().split_once(char::is_whitespace)?;
    let name = command_path.trim().rsplit('/').next()?.to_string();
    Some((parent.parse().ok()?, name))
}
