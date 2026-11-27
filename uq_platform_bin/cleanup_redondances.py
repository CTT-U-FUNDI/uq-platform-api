import re

path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Supprimer les 4 fonctions Zando lieux redondantes
for func_name in ['create_zando_lieu', 'get_zando_lieu', 'get_all_zando_lieux', 'publish_zando_lieu']:
    pattern = r'/// [^\n]*\n\s*pub fn ' + func_name + r'[\s\S]*?\n    \}\n'
    content = re.sub(pattern, '', content)

# Supprimer aussi les commentaires ZANDO LIEUX
content = content.replace('''
    // ═══════════════════════════════════════════════════════════════
    // 🏛️ ZANDO — LIEUX (mini-sites scrollables)
    // ═══════════════════════════════════════════════════════════════
''', '')

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print('Fonctions Zando lieux supprimees')

# Maintenant supprimer les handlers API
path2 = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\api_handlers.rs'
with open(path2, 'r', encoding='utf-8') as f:
    content2 = f.read()

# Supprimer les 5 handlers Zando lieux
for func_name in ['zando_lieu_create', 'zando_lieux_list', 'zando_lieux_by_type', 'zando_lieu_get', 'zando_lieu_publish']:
    pattern = r'/// [^\n]*\n\s*pub async fn ' + func_name + r'[\s\S]*?\n\}\n'
    content2 = re.sub(pattern, '', content2)

content2 = content2.replace('''
// ═══════════════════════════════════════════════════════════════
// 🏛️ ZANDO — LIEUX (mini-sites scrollables)
// ═══════════════════════════════════════════════════════════════
''', '')

with open(path2, 'w', encoding='utf-8') as f:
    f.write(content2)

print('Handlers Zando lieux supprimes')

# Supprimer les routes Zando lieux
path3 = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\api_routes.rs'
with open(path3, 'r', encoding='utf-8') as f:
    content3 = f.read()

old_routes = '''
        // ─── ZANDO LIEUX (5 routes) ───
        .route("/api/zando/lieu/create", web::post().to(zando_lieu_create))
        .route("/api/zando/lieux", web::get().to(zando_lieux_list))
        .route("/api/zando/lieux/type/{type}", web::get().to(zando_lieux_by_type))
        .route("/api/zando/lieu/{id}", web::get().to(zando_lieu_get))
        .route("/api/zando/lieu/{id}/publish", web::post().to(zando_lieu_publish))'''

content3 = content3.replace(old_routes, '')

with open(path3, 'w', encoding='utf-8') as f:
    f.write(content3)

print('Routes Zando lieux supprimees')
