path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# 1. Supprimer le bloc mal placé
content = content.replace("""                        // Journal de l expéditeur
                        let _ = conn.execute(
                            "INSERT INTO journals (account_id, tx_type, amount_points, fee_points, counterparty) VALUES (?1, transfer_sent, ?2, ?3, ?4)",
                            rusqlite::params![sender, amount_points as i64, fee_points as i64, recipient],
                        );
""", "")

# 2. Chercher le bon endroit : après le ; de INSERT transactions
old = "chrono::Utc::now().timestamp()],\n                        );"
new = "chrono::Utc::now().timestamp()],\n                        );\n\n                        // Journal de l expediteur\n                        let _ = conn.execute(\n                            \"INSERT INTO journals (account_id, tx_type, amount_points, fee_points, counterparty) VALUES (?1, 'transfer_sent', ?2, ?3, ?4)\",\n                            rusqlite::params![sender, amount_points as i64, fee_points as i64, recipient],\n                        );\n\n                        // Journal du destinataire\n                        let _ = conn.execute(\n                            \"INSERT INTO journals (account_id, tx_type, amount_points, fee_points, counterparty) VALUES (?1, 'transfer_received', ?2, ?3, ?4)\",\n                            rusqlite::params![recipient, amount_points as i64, 0i64, sender],\n                        );"

count = content.count(old)
content = content.replace(old, new)

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print(f'Corrigé : {count} INSERT réinséré(s)')
