use crate::{Context, Error};
use chrono::{DateTime, Utc};
use poise::serenity_prelude as serenity;
use sqlx::SqlitePool;

/// Get or create a user in the database
pub(crate) async fn get_or_create_user(
    db: &SqlitePool,
    discord_id: &str,
    username: &str,
) -> Result<i64, sqlx::Error> {
    if let Some(user) = sqlx::query!("SELECT id FROM users WHERE discord_id = ?", discord_id)
        .fetch_optional(db)
        .await?
    {
        return Ok(user.id.unwrap());
    }

    let result = sqlx::query!(
        r#"
        INSERT INTO users (discord_id, username)
        VALUES (?, ?)
        "#,
        discord_id,
        username
    )
    .execute(db)
    .await?;

    Ok(result.last_insert_rowid())
}

/// Generic reminder function for any unit (Sanity, Drone, etc.)
pub(crate) async fn create_reminder(
    ctx: Context<'_>,
    unit_name: &str,
    icon: &str,
    amount: i32,
    comment: Option<String>,
) -> Result<(), Error> {
    if amount <= 0 {
        ctx.say(format!("❌ {} amount must be greater than 0!", unit_name))
            .await?;
        return Ok(());
    }

    let discord_id = ctx.author().id.to_string();
    let username = ctx.author().name.clone();
    // Get the DM channel for the user
    let dm_channel = ctx
        .author()
        .create_dm_channel(&ctx.serenity_context())
        .await?;
    let channel_id = dm_channel.id.to_string();

    // Acknowledge
ctx.say(format!("{} reminder set! I'll DM you when it's time.", unit_name)).await?;



    let guild_id = ctx.guild_id().map(|id| id.to_string());

    let minutes_needed = amount * 6; // 1 unit per 6 minutes
    let expires_at = Utc::now() + chrono::Duration::minutes(minutes_needed as i64);

    let user_id = get_or_create_user(&ctx.data().db, &discord_id, &username).await?;

    let title = format!(
        "{} Reminder: {} {}",
        unit_name,
        amount,
        unit_name.to_lowercase()
    );
    let description = format!(
        "You will be reminded when you have gained {} {} (1 {} every 6 minutes)",
        amount,
        unit_name.to_lowercase(),
        unit_name.to_lowercase()
    );

    let expires_at_str = expires_at.to_rfc3339();

    sqlx::query!(
        r#"
        INSERT INTO timers (user_id, title, description, channel_id, guild_id, expires_at)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
        user_id,
        title,
        description,
        channel_id,
        guild_id,
        expires_at_str
    )
    .execute(&ctx.data().db)
    .await?;

    let hours = minutes_needed / 60;
    let remaining_minutes = minutes_needed % 60;
    let time_text = if hours > 0 {
        if remaining_minutes > 0 {
            format!("{}h {}m", hours, remaining_minutes)
        } else {
            format!("{}h", hours)
        }
    } else {
        format!("{}m", remaining_minutes)
    };

    ctx.say(format!(
        "**{} reminder set!**\n{} I'll remind you when you've gained **{} {}** (in **{}**)\n💬 Comment: {}\n⏰ Reminder time: <t:{}:F>",
        unit_name,
        icon,
        amount,
        unit_name.to_lowercase(),
        time_text,
        comment.unwrap_or_default(),
        expires_at.timestamp()
    ))
    .await?;

    Ok(())
}

/// Sanity command: supports .s / .san / .sanity
#[poise::command(slash_command, prefix_command, aliases("s", "san"))]
pub async fn sanity(
    ctx: Context<'_>,
    #[description = "Amount of sanity to wait for"] amount: i32,
    #[description = "Optional comment"] comment: Option<String>,
) -> Result<(), Error> {
    create_reminder(ctx, "Sanity", "", amount, comment).await
}

/// Drones command: supports .drone / .drones
#[poise::command(slash_command, prefix_command, aliases("drone", "drones"))]
pub async fn drones(
    ctx: Context<'_>,
    #[description = "Amount of drones to wait for"] amount: i32,
    #[description = "Optional comment"] comment: Option<String>,
) -> Result<(), Error> {
    create_reminder(ctx, "Drone", "", amount, comment).await
}

/// Optional simple backward-compatible remind command
#[poise::command(slash_command, prefix_command)]
pub async fn remind(
    ctx: Context<'_>,
    #[description = "Amount of sanity to wait for"] sanity_amount: i32,
) -> Result<(), Error> {
    create_reminder(ctx, "Sanity", "", sanity_amount, None).await
}
