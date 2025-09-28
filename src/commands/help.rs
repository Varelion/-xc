use crate::{Context, Error};

/// Show this menu and explain bot functionality
#[poise::command(slash_command, prefix_command, track_edits)]
pub async fn help(
    ctx: Context<'_>,
    #[description = "Specific command to show help about"] command: Option<String>,
) -> Result<(), Error> {
    // Custom help text describing the current features
    let config = poise::builtins::HelpConfiguration {
        extra_text_at_bottom: "\
This bot helps you track and remind yourself of in-game resources:

**Sanity Reminders**:
- Commands: `.s`, `.san`, `.sanity`
- Usage: `.s 10 check shop`
- Behavior: Tracks sanity gain at 1 unit per 6 minutes and DMs you when the amount is reached.
- Optional comments allowed.

**Drone Reminders**:
- Commands: `.drone`, `.drones`
- Usage: `.drone 5 collect resources`
- Behavior: Tracks drones gain at 1 unit per 6 minutes and DMs you when the amount is reached.
- Optional comments allowed.

**Other notes**:
- Commands sent in server channels will send a confirmation there, but reminders always go to your DMs.
- Use `/help <command>` for more detailed information about a specific command.
- Most command messages can be edited, and the bot will update its response.",
        ..Default::default()
    };

    poise::builtins::help(ctx, command.as_deref(), config).await?;
    Ok(())
}
