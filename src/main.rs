use std::env;
use std::env::VarError;

use commands::{help::help, ping::pong, sanity::sanity, drones::drones};
use dotenvy::dotenv;
use sqlx::{sqlite::SqlitePoolOptions, SqlitePool, Row};

use poise::{serenity_prelude as serenity, Prefix};
use serenity::GatewayIntents;
use tracing::{log::warn, metadata::LevelFilter};
use tracing_subscriber::EnvFilter;
use chrono::{Utc, DateTime};

mod commands;

// You might want to change this to include more privileged intents or to make it not be so broad
const INTENTS: GatewayIntents =
    GatewayIntents::non_privileged().union(serenity::GatewayIntents::all());

pub type Context<'a> = poise::Context<'a, Data, Error>;
pub type Error = Box<dyn std::error::Error + Send + Sync>;

// Data shared across commands and events
pub struct Data {
    pub db: SqlitePool,
}

#[tokio::main]
async fn main() {
    // Placed here so nobody forgets to add a new command to the command handler
    let commands = vec![help(), pong(), sanity(), drones()];

    // Logging with configuration from environment variables via the `env-filter` feature
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::builder()
                .with_default_directive(LevelFilter::WARN.into())
                .from_env_lossy(),
        )
        .init();

    match dotenv() {
        Ok(_) => (),
        Err(err) if err.not_found() => {
            if !not_using_dotenv() {
                warn!("You have not included a .env file! If this is intentional you can disable this warning with `DISABLE_NO_DOTENV_WARNING=1`")
            }
        }
        Err(err) => panic!("Dotenv error: {}", err),
    }

    // These are done at runtime so changes can be made when running the bot without the need of a recompilation
    let token = env::var("DISCORD_TOKEN").expect("No discord token found in environment variables");
    let database_url =
        env::var("DATABASE_URL").expect("No database url found in environment variables");
    let (primary_prefix, addition_prefixes) = parse_prefixes();

    // Setting up database connections
    let db = SqlitePoolOptions::new()
        .connect(&database_url)
        .await
        .expect("Failed to connect to database");

    // Makes sure the sql tables are updated to the latest definitions
    sqlx::migrate!()
        .run(&db)
        .await
        .expect("Unable to apply migrations!");

    let data = Data { db: db.clone() };

    let framework_builder = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            prefix_options: poise::PrefixFrameworkOptions {
                prefix: primary_prefix,
                additional_prefixes: addition_prefixes,
                edit_tracker: Some(poise::EditTracker::for_timespan(
                    std::time::Duration::from_secs(120),
                )),
                ..Default::default()
            },
            commands,
            ..Default::default()
        })
        .token(token)
        .intents(INTENTS)
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;

                Ok(data)
            })
        });

    // Build the framework
    let framework = framework_builder
        .build()
        .await
        .expect("Cannot build the bot framework!");

    // ctrl+c handler for graceful shutdowns
    let shard_handler = framework.shard_manager().clone();

    // Start the timer checker background task
    let timer_db = db.clone();
    let timer_ctx = framework.client().cache_and_http.clone();
    tokio::spawn(async move {
        timer_checker_task(timer_db, timer_ctx).await;
    });

    tokio::spawn(async move {
        tokio::signal::ctrl_c()
            .await
            .expect("Cannot register a ctrl+c handler!");

        tracing::info!("Shutting down the bot!");
        shard_handler.lock().await.shutdown_all().await;
        db.close().await;
    });

    tracing::info!("Starting the bot!");
    framework.start().await.unwrap();
}

fn not_using_dotenv() -> bool {
    match env::var("DISABLE_NO_DOTENV_WARNING")
        .map(|x| x.to_ascii_lowercase())
        .as_deref()
    {
        Ok("1" | "true") => true,
        Ok("0" | "false") => false,
        Ok(_) => {
            panic!("DISABLE_NO_DOTENV_WARNING environment variable is not a valid value (1/0/true/false)")
        }
        Err(VarError::NotPresent) => false,
        Err(VarError::NotUnicode(err)) => panic!(
            "DISABLE_NO_DOTENV_WARNING environment variable is not set to valid Unicode, found: {:?}",
            err
        ),
    }
}

fn parse_prefixes() -> (Option<String>, Vec<Prefix>) {
    let unparsed = match env::var("PREFIXES") {
        Ok(unparsed) => unparsed,
        // The defaults for prefix & additional_prefixes is these
        Err(VarError::NotPresent) => return (None, Vec::new()),
        _ => panic!("Could not handle the environment variable for prefixes"),
    };

    let mut split = unparsed.split(' ').map(|x| x.to_string());

    let first = split
        .next()
        .expect("Could not parse prefixes from environment variables");

    // We need to leak these strings since `Prefix::Literal` only accepts `&'static str` for some reason
    let split = split
        .map(|x| Box::leak(Box::new(x)))
        .map(|x| Prefix::Literal(x));

    (Some(first), split.collect())
}

// (Removed duplicate definition of timer_checker_task)

async fn check_and_notify_timers(
    db: &SqlitePool,
    cache_http: &std::sync::Arc<serenity::CacheAndHttp>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let now = Utc::now().to_rfc3339();

    // Get all expired timers
    let expired_timers = sqlx::query(
        r#"
        SELECT t.id, t.title, t.channel_id, t.expires_at, t.created_at, u.discord_id, u.username
        FROM timers t
        JOIN users u ON t.user_id = u.id
        WHERE t.expires_at <= ?
        AND t.is_active = 1
        AND t.is_notified = 0
        ORDER BY t.expires_at ASC
        "#
    )
    .bind(&now)
    .fetch_all(db)
    .await?;

    for timer in expired_timers {
        let id: i64 = timer.get("id");
        let title: String = timer.get("title");
        let channel_id_str: String = timer.get("channel_id");
        let expires_at_str: String = timer.get("expires_at");
        let created_at_str: String = timer.get("created_at");
        let discord_id: String = timer.get("discord_id");
        let username: String = timer.get("username");

        // Send notification
        if let Ok(channel_id) = channel_id_str.parse::<u64>() {
            let channel_id = serenity::ChannelId(channel_id);

            // Parse the created_at timestamp for Discord formatting
            let created_timestamp = match DateTime::parse_from_rfc3339(&created_at_str) {
                Ok(dt) => dt.timestamp(),
                Err(_) => Utc::now().timestamp(), // Fallback to now if parse fails
            };

            let message = format!(
                " **Sanity Reminder!** <@{}>\n {}\n Set at: <t:{}:R>",
                discord_id, title, created_timestamp
            );

            if let Err(e) = channel_id.say(&cache_http.http, message).await {
                tracing::error!("Failed to send timer notification: {}", e);
                continue;
            }
        }

        // Mark timer as notified
        if let Err(e) = sqlx::query("UPDATE timers SET is_notified = 1 WHERE id = ?")
            .bind(id)
            .execute(db)
            .await
        {
            tracing::error!("Failed to mark timer as notified: {}", e);
        }
    }

    Ok(())
}

// Background task to check for expired timers
async fn timer_checker_task(db: SqlitePool, cache_http: std::sync::Arc<serenity::CacheAndHttp>) {
    let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(30)); // Check every 30 seconds

    loop {
        interval.tick().await;

        if let Err(e) = check_and_notify_timers(&db, &cache_http).await {
            tracing::error!("Error checking timers: {}", e);
        }
    }
}

// (Removed duplicate definition of check_and_notify_timers)
