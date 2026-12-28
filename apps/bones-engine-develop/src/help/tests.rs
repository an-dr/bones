use super::*;

#[test]
fn an_unknown_command_has_none() {
    assert_eq!(of("plugin"), None);
}

#[test]
fn the_commands_page_shows_each_usage_line() {
    let page = include_str!("../../../../docs/user-guide/bones-develop/commands.md");
    for command in ["new", "watch", "build", "screenshot", "ai-plugin"] {
        assert!(OVERVIEW.contains(command), "{command} is not in the list");
        let text = of(command).unwrap();
        let usage = text.lines().next().unwrap().trim_start_matches("usage: ");
        assert!(page.contains(usage), "the page lacks: {usage}");
    }
}
