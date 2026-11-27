path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\api_routes.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Trouver la dernière route zando
old = '.route("/api/zando/drafts/{id}", web::delete().to(zando_draft_delete))'
new = old + '''

        // ─── ZANDO LIEUX (5 routes) ───
        .route("/api/zando/lieu/create", web::post().to(zando_lieu_create))
        .route("/api/zando/lieux", web::get().to(zando_lieux_list))
        .route("/api/zando/lieux/type/{type}", web::get().to(zando_lieux_by_type))
        .route("/api/zando/lieu/{id}", web::get().to(zando_lieu_get))
        .route("/api/zando/lieu/{id}/publish", web::post().to(zando_lieu_publish))'''

count = content.count(old)
content = content.replace(old, new)

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print(f'Routes Zando lieux ajoutees : {count} occurrence(s)')
