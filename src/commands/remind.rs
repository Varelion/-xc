use crate::{Context, Error};

/// remind!
#[poise::command(prefix_command, track_edits)]
pub async fn remind(ctx: Context<'_>) -> Result<(), Error> {
    println!("We are at the beginning of ping.");
    ctx.say("reminded!").await?;
    Ok(())
}
