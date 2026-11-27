path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\api_routes.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Ajouter après les routes drafts
old = '.route("/api/zando/drafts/{id}", web::delete().to(zando_draft_delete))'
new = old + '''

        // ─── CUSTOM TYPES (5 routes) ───
        .route("/api/zando/custom-type/create", web::post().to(custom_type_create))
        .route("/api/zando/custom-types", web::get().to(custom_types_list))
        .route("/api/zando/custom-types/owner/{owner_id}", web::get().to(custom_types_by_owner))
        .route("/api/zando/custom-type/{id}", web::get().to(custom_type_get))
        .route("/api/zando/custom-type/{id}", web::delete().to(custom_type_delete))'''

count = content.count(old)
content = content.replace(old, new)

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print(f'Routes custom_types ajoutees : {count} occurrence(s)')
