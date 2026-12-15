use std::process::Command;

#[test]
fn rootless_mount_and_pid_namespaces() {
    let output = Command::new(env!("CARGO_BIN_EXE_capsule"))
        .output()
        .expect("run capsule");
    let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");

    if !output.status.success()
        && !stdout.contains("after_user_namespace:")
        && stderr.contains("EPERM")
    {
        eprintln!("skipping: unprivileged user namespaces are unavailable: {stderr}");
        return;
    }

    assert!(output.status.success(), "{stdout}\n{stderr}");
    let value = |prefix: &str| {
        stdout
            .lines()
            .find_map(|line| line.strip_prefix(prefix))
            .unwrap_or_else(|| panic!("missing {prefix} in {stdout}"))
    };
    assert_ne!(
        value("current_mount_namespace: "),
        value("after_mount_namespace: ")
    );
    assert_ne!(
        value("before entering new namespace: "),
        value("current pid namespace: ")
    );
    assert_eq!(value("child pid: "), "1");
    assert_eq!(value("child proc pid: "), "1");
    assert!(stdout.contains("exited with status 0"), "{stdout}");
    assert!(stderr.is_empty(), "{stderr}");
}
