path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\api_routes.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

old = '.route("/api/vault/guardian/replace", web::post().to(vault_guardian_replace))'

new = old + '''

        // Lecteur UQ (player)
        .route("/api/player/start", web::post().to(player_routes::player_start))
        .route("/api/player/tick", web::post().to(player_routes::player_tick))
        .route("/api/player/stop", web::post().to(player_routes::player_stop))
        .route("/api/player/stats", web::get().to(player_routes::player_stats))'''

count = content.count(old)
content = content.replace(old, new)

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print(f'Routes player ajoutees : {count} insertion(s)')
