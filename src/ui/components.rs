// This module re-exports the widget drawing functions for backward compatibility.
// All drawing is now handled by the individual widget modules.

pub use super::widgets::sidebar as draw_sidebar;
pub use super::widgets::message_list as draw_message_list;
pub use super::widgets::input_bar as draw_input_box;
pub use super::widgets::user_list as draw_user_list;
