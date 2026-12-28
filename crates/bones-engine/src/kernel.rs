#[cfg(feature = "game-area-scripts")]
mod area_scripts;
mod builder;
mod built_kernel;
mod register_module;
mod shared_module;

pub use builder::Kernel;
pub use built_kernel::BuiltKernel;
