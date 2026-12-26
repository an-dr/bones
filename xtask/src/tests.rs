use super::USAGE;
use crate::process::repo_root;

#[test]
fn every_command_has_a_recipe_in_the_justfile() {
    let justfile = std::fs::read_to_string(repo_root().join("justfile")).unwrap();
    let called: Vec<&str> = justfile
        .lines()
        .filter_map(|line| line.trim().strip_prefix("cargo xtask "))
        .filter_map(|command| command.split_whitespace().next())
        .collect();
    let commands: Vec<&str> = USAGE
        .lines()
        .filter_map(|line| line.strip_prefix("  "))
        .filter(|line| !line.starts_with(' '))
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    assert!(commands.contains(&"test"), "no commands read from USAGE");
    for command in commands {
        assert!(
            called.contains(&command),
            "`cargo xtask {command}` has no recipe; add one to the justfile"
        );
    }
}
