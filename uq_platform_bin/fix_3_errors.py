import re

# 1. Corriger le `n dans api_routes.rs
path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\api_routes.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

content = content.replace(')`n', ')')
with open(path, 'w', encoding='utf-8') as f:
    f.write(content)
print('api_routes.rs corrige')

# 2. Corriger l'appel update_shop_item dans api_handlers.rs
path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\api_handlers.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

old = 'match db.update_shop_item(&id, title, description, price_fxb) {'

new = '''let price_usd = body.get("price_usd").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let category = body.get("category").and_then(|v| v.as_str()).unwrap_or("");
    let commission_enabled = body.get("commission_enabled").and_then(|v| v.as_bool()).unwrap_or(false);
    let commission_rate = body.get("commission_rate").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    
    match db.update_shop_item(&id, title, description, price_fxb, price_usd, category, commission_enabled, commission_rate) {'''

count = content.count(old)
content = content.replace(old, new)

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print(f'api_handlers.rs corrige : {count} appel(s)')