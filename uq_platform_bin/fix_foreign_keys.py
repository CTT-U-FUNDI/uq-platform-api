path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Supprimer le FOREIGN KEY vers shops(id) qui n'existe pas
old = 'FOREIGN KEY (shop_id) REFERENCES shops(id)'
new = '-- FOREIGN KEY desactivee (shops n existe pas)'

count1 = content.count(old)
content = content.replace(old, new)

# Supprimer aussi les FOREIGN KEY vers shop_items(id) qui posent probleme
old2 = 'FOREIGN KEY (item_id) REFERENCES shop_items(id)'
new2 = '-- FOREIGN KEY desactivee'

count2 = content.count(old2)
content = content.replace(old2, new2)

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print(f'FOREIGN KEY shops supprimes : {count1}')
print(f'FOREIGN KEY shop_items supprimes : {count2}')
