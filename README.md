# Akbot

A Discord bot to help track Arknights timers, namely sanity.
No DB? `sqlx database create` -> `sqlx migrate run`

docker run -d \
 --name akbot \
 -v $(pwd)/db:/app/db \
 -e DISCORD_TOKEN="your_discord_token_here" \
 akbot:latest
