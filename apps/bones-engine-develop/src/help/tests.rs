use super::*;

#[test]
fn every_command_of_app_has_a_help_text_and_is_listed() {
    let list = of("app").unwrap();
    for command in crate::app::COMMANDS {
        let text = of(command).unwrap_or_else(|| panic!("{command} has no help text"));
        assert!(text.starts_with("usage: bones-develop app "), "{command}");
        assert!(list.contains(command), "{command} is not in the list");
    }
}

#[test]
fn an_unknown_command_has_none() {
    assert_eq!(of("plugin"), None);
    assert_eq!(of("watch"), None);
}

#[test]
fn the_commands_page_shows_each_usage_line() {
    let page = include_str!("../../../../docs/user-guide/bones-develop/commands.md");
    let project = ["new", "run", "build", "app", "ai-plugin"];
    for command in project.iter().chain(crate::app::COMMANDS) {
        let text = of(command).unwrap();
        let usage = text.lines().next().unwrap().trim_start_matches("usage: ");
        // The page explains the port once, for all commands of `app`.
        let usage = match *command {
            "app" => usage.to_string(),
            _ => usage.replace("app [<port>] ", "app "),
        };
        let usage = usage.replace("load|unload|reload", "reload");
        assert!(page.contains(&usage), "the page lacks: {usage}");
    }
}
