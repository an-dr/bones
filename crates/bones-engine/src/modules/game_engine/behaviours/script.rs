//! Behaviours another endpoint implements, normally a Lua script: the module
//! calls the owner directly and applies what it replies.

mod behaviour;
mod reply;
mod spec;

pub(crate) use behaviour::ScriptBehaviour;
pub(crate) use spec::ScriptSpec;
