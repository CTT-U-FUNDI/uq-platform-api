path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\uq_index.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Ajouter la fonction init_user_db AVANT le dernier }
new_function = '''
    /// Cree les 13 tables standards dans une base utilisateur
    pub fn init_user_db(db_path: &str) -> Result<(), String> {
        let conn = Connection::open(db_path).map_err(|e| e.to_string())?;

        conn.execute_batch(r#\"
            -- 1. SOLDE
            CREATE TABLE IF NOT EXISTS balance (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                bubbles INTEGER DEFAULT 0,
                points INTEGER DEFAULT 0,
                frozen_points INTEGER DEFAULT 0,
                updated_at INTEGER NOT NULL
            );
            INSERT OR IGNORE INTO balance (id, bubbles, points, frozen_points, updated_at)
            VALUES (1, 0, 0, 0, strftime('%s', 'now'));

            -- 2. TRANSACTIONS
            CREATE TABLE IF NOT EXISTS transactions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                tx_type TEXT NOT NULL,
                amount INTEGER NOT NULL,
                fee INTEGER DEFAULT 0,
                counterparty TEXT,
                memo TEXT,
                signature BLOB,
                created_at INTEGER NOT NULL
            );

            -- 3. ITEMS ZANDO
            CREATE TABLE IF NOT EXISTS my_items (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                description TEXT,
                price_fxb INTEGER DEFAULT 0,
                category TEXT,
                media_urls TEXT,
                published INTEGER DEFAULT 0,
                sold INTEGER DEFAULT 0,
                expires_at INTEGER,
                created_at INTEGER NOT NULL
            );

            -- 4. UBI CLAIMS
            CREATE TABLE IF NOT EXISTS ubi_claims (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                amount INTEGER NOT NULL,
                streak_days INTEGER DEFAULT 0,
                claimed_at INTEGER NOT NULL
            );

            -- 5. FREEZE CONTRACTS (Epargne 2%/an)
            CREATE TABLE IF NOT EXISTS freeze_contracts (
                id TEXT PRIMARY KEY,
                amount INTEGER NOT NULL,
                rate_percent REAL DEFAULT 2.0,
                locked_until INTEGER NOT NULL,
                status TEXT DEFAULT 'active',
                reward_earned INTEGER DEFAULT 0,
                created_at INTEGER NOT NULL
            );

            -- 6. LOANS (Prets)
            CREATE TABLE IF NOT EXISTS loans (
                id TEXT PRIMARY KEY,
                direction TEXT NOT NULL,
                amount INTEGER NOT NULL,
                counterparty TEXT,
                rate_bps INTEGER DEFAULT 0,
                due_at INTEGER,
                status TEXT DEFAULT 'pending',
                repaid INTEGER DEFAULT 0,
                created_at INTEGER NOT NULL
            );

            -- 7. INSURANCE
            CREATE TABLE IF NOT EXISTS insurance (
                id TEXT PRIMARY KEY,
                contribution INTEGER NOT NULL,
                claim_amount INTEGER DEFAULT 0,
                claim_reason TEXT,
                status TEXT DEFAULT 'contributed',
                created_at INTEGER NOT NULL
            );

            -- 8. MESSAGES (Chat)
            CREATE TABLE IF NOT EXISTS messages (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                conversation_id TEXT NOT NULL,
                sender TEXT NOT NULL,
                recipient TEXT NOT NULL,
                content TEXT NOT NULL,
                encrypted INTEGER DEFAULT 1,
                read INTEGER DEFAULT 0,
                created_at INTEGER NOT NULL
            );

            -- 9. NOTIFICATIONS
            CREATE TABLE IF NOT EXISTS notifications (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                content TEXT,
                notif_type TEXT,
                read INTEGER DEFAULT 0,
                created_at INTEGER NOT NULL
            );

            -- 10. SECURITY LOG
            CREATE TABLE IF NOT EXISTS security_log (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                event_type TEXT NOT NULL,
                ip TEXT,
                device TEXT,
                success INTEGER DEFAULT 1,
                details TEXT,
                created_at INTEGER NOT NULL
            );

            -- 11. REPUTATION HISTORY
            CREATE TABLE IF NOT EXISTS reputation_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                old_score INTEGER NOT NULL,
                new_score INTEGER NOT NULL,
                reason TEXT,
                created_at INTEGER NOT NULL
            );

            -- 12. REFERRALS
            CREATE TABLE IF NOT EXISTS referrals (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                referrer_id TEXT NOT NULL,
                referred_id TEXT NOT NULL,
                commission_earned INTEGER DEFAULT 0,
                created_at INTEGER NOT NULL
            );

            -- 13. SETTINGS
            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT,
                updated_at INTEGER NOT NULL
            );
            INSERT OR IGNORE INTO settings (key, value, updated_at)
            VALUES ('language', 'fr', strftime('%s', 'now'));
        \"#).map_err(|e| e.to_string())?;

        Ok(())
    }
'''

# Inserer avant la derniere accolade de la struct (dernier })
last = content.rfind('}')
content = content[:last] + new_function + content[last:]

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print('OK - init_user_db() ajoutee dans uq_index.rs')
