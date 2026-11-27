path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

old_pattern = 'rusqlite::params![id, sender, recipient, amount_points as i64, fee_points as i64, chrono::Utc::now().timestamp()],'

new_pattern = old_pattern + '\n\n                        // Journal de l expéditeur\n                        let _ = conn.execute(\n                            \"INSERT INTO journals (account_id, tx_type, amount_points, fee_points, counterparty) VALUES (?1, ''transfer_sent'', ?2, ?3, ?4)\",\n                            rusqlite::params![sender, amount_points as i64, fee_points as i64, recipient],\n                        );\n\n                        // Journal du destinataire\n                        let _ = conn.execute(\n                            \"INSERT INTO journals (account_id, tx_type, amount_points, fee_points, counterparty) VALUES (?1, ''transfer_received'', ?2, ?3, ?4)\",\n                            rusqlite::params![recipient, amount_points as i64, 0i64, sender],\n                        );\n'

count = content.count(old_pattern)
content = content.replace(old_pattern, new_pattern)

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print(f'INSERT journal ajouté : {count} occurrence(s)')
