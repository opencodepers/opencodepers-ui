//! The first ten components. Each lives in its own module and depends only on Core.

pub mod button;
pub mod dropdown;
pub mod icon_button;
pub mod number_input;
pub mod section;
pub mod slider;
pub mod tabs;
pub mod text_input;
pub mod toggle;
pub mod tooltip;

pub use button::{Button, ButtonVariant};
pub use dropdown::Dropdown;
pub use icon_button::IconButton;
pub use number_input::NumberInput;
pub use section::SectionHeader;
pub use slider::Slider;
pub use tabs::{Tab, Tabs};
pub use text_input::{TextInput, TextInputKind};
pub use toggle::Toggle;
pub use tooltip::{Tooltip, TooltipExt};
