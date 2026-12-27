use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::{Description, Outcome, PluginDescription, Request, Response, Target, ToolDescription};
use crate::host::Host;
use crate::{
    check_tools_with, check_workspace_with, inspect_servers_with, inspect_with,
    install_in_workspace_with, install_with,
    instructions::{place_instructions, remove_instructions},
    register_servers_with, uninstall_from_workspace_with, uninstall_with, unregister_servers_with,
    Action, Error, Options, Plugin, Result, SkillsFolder, Tool,
};

/// What requests act on, fixed by the application: which plugins may be
/// installed, for which user, and in which workspace.
#[derive(Clone)]
pub struct Setup {
    host: Arc<dyn Host>,
    plugins: Vec<PathBuf>,
    home: Option<PathBuf>,
    workspace: Option<PathBuf>,
}

impl fmt::Debug for Setup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Setup")
            .field("plugins", &self.plugins)
            .field("home", &self.home)
            .field("workspace", &self.workspace)
            .finish_non_exhaustive()
    }
}

#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
impl Default for Setup {
    fn default() -> Self {
        Self::new()
    }
}

impl Setup {
    /// Creates a setup backed by [`NativeHost`](crate::NativeHost).
    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    pub fn new() -> Self {
        Self::with_host(Arc::new(crate::NativeHost))
    }

    /// Creates a setup backed by an explicit [`Host`], for WASM or custom hosts.
    pub fn with_host(host: Arc<dyn Host>) -> Self {
        Self {
            host,
            plugins: Vec::new(),
            home: None,
            workspace: None,
        }
    }

    /// Offers the plugin, or the single skill, in the folder `path`. It is
    /// read at every request, so an update of the folder is seen.
    pub fn plugin(mut self, path: impl Into<PathBuf>) -> Self {
        self.plugins.push(path.into());
        self
    }

    /// Uses another home folder than the current user's, for tests.
    pub fn home(mut self, path: impl Into<PathBuf>) -> Self {
        self.home = Some(path.into());
        self
    }

    pub fn workspace(mut self, root: impl Into<PathBuf>) -> Self {
        self.workspace = Some(root.into());
        self
    }

    pub fn set_workspace(&mut self, root: Option<PathBuf>) {
        self.workspace = root;
    }

    pub fn perform(&self, request: &Request) -> Response {
        self.try_perform(request)
            .unwrap_or_else(|error| Response::Error(error.to_string()))
    }

    /// [`perform`](Self::perform) for a request that is still JSON text.
    pub fn perform_json(&self, request: &str) -> Response {
        match serde_json::from_str(request) {
            Ok(request) => self.perform(&request),
            Err(error) => Response::Error(format!("the request cannot be read: {error}")),
        }
    }

    fn try_perform(&self, request: &Request) -> Result<Response> {
        Ok(match request {
            Request::Describe {} => Response::Description(self.describe()?),
            Request::Inspect { plugins, targets } => {
                let plugins = match plugins {
                    Some(names) => self.chosen(names)?,
                    None => self.offered()?,
                };
                let targets = match targets {
                    Some(targets) => targets.clone(),
                    None => self.present_targets()?,
                };
                Response::Installed(each(&plugins, &targets, |plugin, target| {
                    self.inspect(plugin, target)
                }))
            }
            Request::Install {
                plugins,
                targets,
                method,
                overwrite_edited,
            } => {
                let options = Options {
                    method: *method,
                    overwrite_edited: *overwrite_edited,
                };
                Response::Changed(each(&self.chosen(plugins)?, targets, |plugin, target| {
                    self.install(plugin, target, options)
                }))
            }
            Request::Uninstall {
                plugins,
                targets,
                remove_edited,
            } => Response::Changed(each(&self.chosen(plugins)?, targets, |plugin, target| {
                self.uninstall(plugin, target, *remove_edited)
            })),
            Request::Check {} => {
                let mut findings = check_tools_with(self.host.as_ref(), &self.home_path()?);
                if let Some(root) = &self.workspace {
                    findings.extend(check_workspace_with(self.host.as_ref(), root));
                }
                Response::Findings(findings)
            }
        })
    }

    fn describe(&self) -> Result<Description> {
        let host = self.host.as_ref();
        let home = self.home_path()?;
        let plugins = self.offered()?;
        Ok(Description {
            plugins: plugins
                .into_iter()
                .map(|plugin| PluginDescription {
                    name: plugin.name,
                    version: plugin.version,
                    description: plugin.description,
                    skills: plugin.skills.into_iter().map(|skill| skill.name).collect(),
                    servers: plugin
                        .servers
                        .into_iter()
                        .map(|server| server.name)
                        .collect(),
                })
                .collect(),
            tools: Tool::ALL
                .into_iter()
                .map(|tool| ToolDescription::of(host, tool, &home))
                .collect(),
            workspace: self.workspace.clone(),
        })
    }

    fn inspect(
        &self,
        plugin: &Plugin,
        target: Target,
    ) -> Result<Parts<crate::InstalledSkill, crate::InstalledServer>> {
        let host = self.host.as_ref();
        Ok(match target {
            Target::Workspace => {
                let folder = SkillsFolder::of_workspace_with(host, self.workspace_path()?)?;
                (inspect_with(host, plugin, &folder)?, Ok(Vec::new()))
            }
            Target::Tool(tool) => {
                let home = self.home_path()?;
                (
                    inspect_with(
                        host,
                        plugin,
                        &SkillsFolder::of_tool_in_with(host, tool, &home),
                    )?,
                    inspect_servers_with(host, plugin, tool, &home),
                )
            }
        })
    }

    fn install(
        &self,
        plugin: &Plugin,
        target: Target,
        options: Options,
    ) -> Result<Parts<crate::Change, crate::Change>> {
        let host = self.host.as_ref();
        let overwrite = options.overwrite_edited;
        Ok(match target {
            Target::Workspace => {
                let root = self.workspace_path()?;
                (
                    install_in_workspace_with(host, plugin, root, overwrite)?,
                    Ok(Vec::new()),
                )
            }
            Target::Tool(tool) => {
                let home = self.home_path()?;
                (
                    install_with(
                        host,
                        plugin,
                        &SkillsFolder::of_tool_in_with(host, tool, &home),
                        options,
                    )?,
                    all(
                        register_servers_with(host, plugin, tool, &home, overwrite),
                        place_instructions(host, plugin, tool, &home),
                    ),
                )
            }
        })
    }

    fn uninstall(
        &self,
        plugin: &Plugin,
        target: Target,
        edited: bool,
    ) -> Result<Parts<crate::Change, crate::Change>> {
        let host = self.host.as_ref();
        Ok(match target {
            Target::Workspace => (
                uninstall_from_workspace_with(host, plugin, self.workspace_path()?, edited)?,
                Ok(Vec::new()),
            ),
            Target::Tool(tool) => {
                let home = self.home_path()?;
                (
                    uninstall_with(
                        host,
                        plugin,
                        &SkillsFolder::of_tool_in_with(host, tool, &home),
                        edited,
                    )?,
                    all(
                        unregister_servers_with(host, plugin, tool, &home, edited),
                        remove_instructions(host, plugin, tool, &home),
                    ),
                )
            }
        })
    }

    fn offered(&self) -> Result<Vec<Plugin>> {
        let host = self.host.as_ref();
        self.plugins
            .iter()
            .map(|path| Plugin::read_with(host, path))
            .collect()
    }

    fn chosen(&self, names: &[String]) -> Result<Vec<Plugin>> {
        let offered = self.offered()?;
        names
            .iter()
            .map(|name| {
                let found = offered.iter().find(|plugin| plugin.name == *name);
                found.cloned().ok_or_else(|| {
                    let known: Vec<_> = offered.iter().map(|plugin| &*plugin.name).collect();
                    Error::new(
                        Path::new(name),
                        format!("is no plugin offered here; there is: {}", known.join(", ")),
                    )
                })
            })
            .collect()
    }

    fn present_targets(&self) -> Result<Vec<Target>> {
        let host = self.host.as_ref();
        let home = self.home_path()?;
        let tools = Tool::ALL
            .into_iter()
            .filter(|tool| tool.is_present_with(host, &home));
        let workspace = self.workspace.as_ref().map(|_| Target::Workspace);
        Ok(tools.map(Target::Tool).chain(workspace).collect())
    }

    fn home_path(&self) -> Result<PathBuf> {
        self.home
            .clone()
            .or_else(|| self.host.home_dir().map(PathBuf::from))
            .ok_or_else(|| Error::new(Path::new("~"), "the home folder is unknown; set HOME"))
    }

    fn workspace_path(&self) -> Result<&Path> {
        self.workspace
            .as_deref()
            .ok_or_else(|| Error::new(Path::new("workspace"), "no workspace is open"))
    }
}

/// Skills, and what came of the servers and the instructions after them.
type Parts<Skill, Server> = (Vec<Skill>, Result<Vec<Server>>);

/// The servers, unless the instructions failed. Both were tried; the first
/// failure is told.
fn all<Server>(servers: Result<Vec<Server>>, instructions: Result<Action>) -> Result<Vec<Server>> {
    let servers = servers?;
    instructions.map(|_| servers)
}

fn each<Skill, Server>(
    plugins: &[Plugin],
    targets: &[Target],
    act: impl Fn(&Plugin, Target) -> Result<Parts<Skill, Server>>,
) -> Vec<Outcome<Skill, Server>> {
    let mut outcomes = Vec::new();
    for plugin in plugins {
        for &target in targets {
            let (skills, servers, error) = match act(plugin, target) {
                Ok((skills, Ok(servers))) => (skills, servers, None),
                Ok((skills, Err(error))) => (skills, Vec::new(), Some(error.to_string())),
                Err(error) => (Vec::new(), Vec::new(), Some(error.to_string())),
            };
            outcomes.push(Outcome {
                plugin: plugin.name.clone(),
                target,
                skills,
                servers,
                error,
            });
        }
    }
    outcomes
}
