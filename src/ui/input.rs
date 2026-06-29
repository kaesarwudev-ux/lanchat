use crate::core::state::InputState;
use fuzzy_matcher::FuzzyMatcher;
use fuzzy_matcher::skim::SkimMatcherV2;

pub const SLASH_COMMANDS: &[(&str, &str)] = &[
    ("/help", "Show available commands"),
    ("/settings", "Open profile settings"),
    ("/join <code>", "Join a room by invite code"),
    ("/create <name>", "Create a new room"),
    ("/invite <user>", "Invite a user to current room"),
    ("/dm <user>", "Open direct messages with a user"),
    ("/msg <user> <text>", "Send a direct message"),
    ("/nick <name>", "Change your display name"),
    ("/color <hex>", "Set your profile color"),
    ("/theme <name>", "Switch color theme"),
    ("/status <text>", "Set your status message"),
    ("/whois <user>", "Show user profile info"),
    ("/users", "List users in current channel"),
    ("/pin", "Pin the last message"),
    ("/unpin <id>", "Unpin a message"),
    ("/search <query>", "Search messages"),
    ("/reconnect", "Reconnect to peers"),
    ("/export", "Export chat history"),
    ("/import", "Import chat history"),
    ("/leave", "Leave current room"),
    ("/delete <id>", "Delete a message"),
    ("/reply <id>", "Reply to a message"),
    ("/edit <id> <text>", "Edit a message"),
    ("/react <emoji>", "React to last message"),
    ("/category <name>", "Create a room category"),
    ("/topic <text>", "Set room topic"),
    ("/description <text>", "Set room description"),
    ("/rooms", "List all rooms"),
    ("/drafts", "Show saved drafts"),
    ("/clear", "Clear the screen"),
    ("/compact", "Toggle compact mode"),
    ("/about", "Show app info"),
    ("/deleteroom", "Delete current room"),
    ("/deletedm", "Delete current DM conversation"),
    ("/rename <name>", "Rename current room"),
];

pub const EMOJI_SHORTCUTS: &[(&str, &str)] = &[
    (":thumbsup:", "👍"),
    (":thumbsdown:", "👎"),
    (":heart:", "❤️"),
    (":laugh:", "😂"),
    (":fire:", "🔥"),
    (":star:", "⭐"),
    (":clap:", "👏"),
    (":wave:", "👋"),
    (":rocket:", "🚀"),
    (":check:", "✅"),
    (":x:", "❌"),
    (":eyes:", "👀"),
    (":thinking:", "🤔"),
    (":party:", "🎉"),
    (":100:", "💯"),
];

pub fn get_autocomplete_items(input: &InputState) -> Vec<String> {
    let text = input.text();

    if text.starts_with('/') {
        let query = &text[1..];
        let matcher = SkimMatcherV2::default();

        let mut matches: Vec<(i64, String)> = SLASH_COMMANDS
            .iter()
            .filter_map(|(cmd, desc)| {
                matcher.fuzzy_match(cmd, query).map(|score| {
                    (score, format!("{} - {}", cmd, desc))
                })
            })
            .collect();

        matches.sort_by(|a, b| b.0.cmp(&a.0));
        matches.into_iter().map(|(_, s)| s).collect()
    } else if text.ends_with('@') || text.contains("@") {
        Vec::new() // Handled by mention autocomplete
    } else if text.starts_with(':') {
        let query = &text;
        let matcher = SkimMatcherV2::default();

        let mut matches: Vec<(i64, String)> = EMOJI_SHORTCUTS
            .iter()
            .filter_map(|(shortcut, emoji)| {
                matcher.fuzzy_match(shortcut, query).map(|score| {
                    (score, format!("{} {}", shortcut, emoji))
                })
            })
            .collect();

        matches.sort_by(|a, b| b.0.cmp(&a.0));
        matches.into_iter().map(|(_, s)| s).collect()
    } else {
        Vec::new()
    }
}

pub fn is_command(text: &str) -> bool {
    text.starts_with('/')
}

pub fn is_emoji_shortcut(text: &str) -> bool {
    EMOJI_SHORTCUTS.iter().any(|(s, _)| text.contains(s))
}

pub fn resolve_emoji_shortcuts(text: &str) -> String {
    let mut result = text.to_string();
    for (shortcut, emoji) in EMOJI_SHORTCUTS {
        result = result.replace(shortcut, emoji);
    }
    result
}
