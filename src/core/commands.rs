use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Nick(String),        // change display name
    Join(String),        // join room by invite code
    Create { name: String, description: String, is_public: bool },
    Leave,               // leave current room
    Dm { user: String, message: String },
    DmView(String),      // open dm with someone
    Help,
    Clear,
    Invite(String),
    Color(String),       // hex color
    Theme(String),
    Status(String),
    Users,               // list people in channel
    Rooms,               // list all rooms
    Whois(String),       // look up a user
    Search(String),
    Pin,
    Unpin(String),
    Edit { id: String, content: String },
    Delete(String),
    Reply { id: String, content: String },
    React(String),
    Topic(String),
    Description(String),
    Category(String),
    Drafts,
    Compact,             // toggle compact mode
    ToggleOffline,       // show/hide offline users
    About,
    Export,
    Import,
    Reconnect,
    Favorite,
    Unfavorite,
    Settings,
    Rename(String),      // rename room (host only)
    DeleteRoom,
    DeleteDm,
}

#[derive(Error, Debug)]
pub enum CommandError {
    #[error("unknown command: {0}")]
    UnknownCommand(String),
    #[error("missing argument for {0}")]
    MissingArgument(&'static str),
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
}

// parses input like "/nick bob" into a Command
pub fn parse_command(input: &str) -> Result<Option<Command>, CommandError> {
    if !input.starts_with('/') {
        return Ok(None);
    }

    let parts: Vec<&str> = input[1..].splitn(2, ' ').collect();
    if parts.is_empty() {
        return Ok(None);
    }

    let cmd = parts[0].to_lowercase();
    let arg = parts.get(1).map(|s| s.trim());

    match cmd.as_str() {
        "nick" => {
            let name = arg.ok_or(CommandError::MissingArgument("nick"))?;
            if name.is_empty() {
                return Err(CommandError::MissingArgument("nick"));
            }
            Ok(Some(Command::Nick(name.to_string())))
        }
        "join" => {
            let room = arg.ok_or(CommandError::MissingArgument("join code"))?;
            if room.is_empty() {
                return Err(CommandError::MissingArgument("join code"));
            }
            Ok(Some(Command::Join(room.to_string())))
        }
        "create" => {
            let rest = arg.ok_or(CommandError::MissingArgument("room name"))?;
            let mut parts = rest.splitn(2, ' ');
            let name = parts.next().unwrap_or("").to_string();
            let description = parts.next().unwrap_or("").to_string();
            if name.is_empty() {
                return Err(CommandError::MissingArgument("room name"));
            }
            Ok(Some(Command::Create { name, description, is_public: true }))
        }
        "leave" => Ok(Some(Command::Leave)),
        "dm" => {
            let rest = arg.ok_or(CommandError::MissingArgument("dm"))?;
            let mut dm_parts = rest.splitn(2, ' ');
            let user = dm_parts.next().unwrap_or("").to_string();
            let message = dm_parts.next().unwrap_or("").to_string();
            if user.is_empty() {
                return Err(CommandError::MissingArgument("dm user"));
            }
            if message.is_empty() {
                Ok(Some(Command::DmView(user)))
            } else {
                Ok(Some(Command::Dm { user, message }))
            }
        }
        "msg" => {
            let rest = arg.ok_or(CommandError::MissingArgument("msg"))?;
            let mut parts = rest.splitn(2, ' ');
            let user = parts.next().unwrap_or("").to_string();
            let message = parts.next().unwrap_or("").to_string();
            if user.is_empty() || message.is_empty() {
                return Err(CommandError::MissingArgument("msg (needs user and message)"));
            }
            Ok(Some(Command::Dm { user, message }))
        }
        "help" => Ok(Some(Command::Help)),
        "clear" => Ok(Some(Command::Clear)),
        "invite" => {
            let user = arg.ok_or(CommandError::MissingArgument("invite user"))?;
            if user.is_empty() {
                return Err(CommandError::MissingArgument("invite user"));
            }
            Ok(Some(Command::Invite(user.to_string())))
        }
        "color" => {
            let color = arg.ok_or(CommandError::MissingArgument("color"))?;
            if !color.starts_with('#') || color.len() != 7 {
                return Err(CommandError::InvalidArgument(
                    "color must be hex like #FF5500".to_string(),
                ));
            }
            Ok(Some(Command::Color(color.to_string())))
        }
        "theme" => {
            let theme = arg.ok_or(CommandError::MissingArgument("theme"))?;
            Ok(Some(Command::Theme(theme.to_string())))
        }
        "status" => {
            let status = arg.unwrap_or("").to_string();
            Ok(Some(Command::Status(status)))
        }
        "users" => Ok(Some(Command::Users)),
        "rooms" => Ok(Some(Command::Rooms)),
        "whois" => {
            let user = arg.ok_or(CommandError::MissingArgument("whois user"))?;
            Ok(Some(Command::Whois(user.to_string())))
        }
        "search" => {
            let query = arg.ok_or(CommandError::MissingArgument("search query"))?;
            Ok(Some(Command::Search(query.to_string())))
        }
        "pin" => Ok(Some(Command::Pin)),
        "unpin" => {
            let id = arg.ok_or(CommandError::MissingArgument("unpin message id"))?;
            Ok(Some(Command::Unpin(id.to_string())))
        }
        "edit" => {
            let rest = arg.ok_or(CommandError::MissingArgument("edit"))?;
            let mut parts = rest.splitn(2, ' ');
            let id = parts.next().unwrap_or("").to_string();
            let content = parts.next().unwrap_or("").to_string();
            if id.is_empty() || content.is_empty() {
                return Err(CommandError::MissingArgument("edit (needs id and content)"));
            }
            Ok(Some(Command::Edit { id, content }))
        }
        "delete" => {
            let id = arg.ok_or(CommandError::MissingArgument("delete message id"))?;
            Ok(Some(Command::Delete(id.to_string())))
        }
        "reply" => {
            let rest = arg.ok_or(CommandError::MissingArgument("reply"))?;
            let mut parts = rest.splitn(2, ' ');
            let id = parts.next().unwrap_or("").to_string();
            let content = parts.next().unwrap_or("").to_string();
            if id.is_empty() || content.is_empty() {
                return Err(CommandError::MissingArgument("reply (needs id and content)"));
            }
            Ok(Some(Command::Reply { id, content }))
        }
        "react" => {
            let emoji = arg.ok_or(CommandError::MissingArgument("react emoji"))?;
            Ok(Some(Command::React(emoji.to_string())))
        }
        "topic" => {
            let topic = arg.unwrap_or("").to_string();
            Ok(Some(Command::Topic(topic)))
        }
        "description" => {
            let desc = arg.unwrap_or("").to_string();
            Ok(Some(Command::Description(desc)))
        }
        "category" => {
            let name = arg.ok_or(CommandError::MissingArgument("category name"))?;
            Ok(Some(Command::Category(name.to_string())))
        }
        "drafts" => Ok(Some(Command::Drafts)),
        "compact" => Ok(Some(Command::Compact)),
        "toggle-offline" => Ok(Some(Command::ToggleOffline)),
        "about" => Ok(Some(Command::About)),
        "export" => Ok(Some(Command::Export)),
        "import" => Ok(Some(Command::Import)),
        "reconnect" => Ok(Some(Command::Reconnect)),
        "favorite" | "fav" => Ok(Some(Command::Favorite)),
        "unfavorite" | "unfav" => Ok(Some(Command::Unfavorite)),
        "settings" => Ok(Some(Command::Settings)),
        "rename" => {
            let name = arg.ok_or(CommandError::MissingArgument("rename new_name"))?;
            Ok(Some(Command::Rename(name.to_string())))
        }
        "deleteroom" | "delroom" => Ok(Some(Command::DeleteRoom)),
        "deletedm" | "deldm" => Ok(Some(Command::DeleteDm)),
        _ => Err(CommandError::UnknownCommand(cmd)),
    }
}
