PRAGMA journal_mode = WAL;
            CREATE TABLE IF NOT EXISTS accounts (
                id TEXT PRIMARY KEY,
                public_key BLOB,
                balance_bubbles INTEGER,
                balance_points INTEGER,
                kyc_verified INTEGER,
                created_at INTEGER
            );
            CREATE TABLE IF NOT EXISTS transactions (
                id TEXT PRIMARY KEY,
                sender TEXT,
                recipient TEXT,
                amount_points INTEGER,
                fee_points INTEGER,
                timestamp INTEGER
            );
            CREATE TABLE IF NOT EXISTS publications (
                id TEXT PRIMARY KEY,
                json TEXT
            );
            CREATE TABLE IF NOT EXISTS offers (
                id TEXT PRIMARY KEY,
                seller TEXT,
                description TEXT,
                price_per_mb INTEGER,
                total_size_mb INTEGER,
                active INTEGER,
                created_at INTEGER
            );
            CREATE TABLE IF NOT EXISTS ubi_claims (
                account_id TEXT PRIMARY KEY,
                last_claim_at INTEGER,
                streak_days INTEGER,
                total_claimed INTEGER
            );
            CREATE TABLE IF NOT EXISTS sessions (
                id TEXT PRIMARY KEY,
                account_id TEXT,
                token TEXT,
                created_at INTEGER,
                expires_at INTEGER
            );

            CREATE TABLE IF NOT EXISTS journals (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                account_id TEXT NOT NULL,
                tx_type TEXT NOT NULL,
                amount_points INTEGER NOT NULL,
                fee_points INTEGER DEFAULT 0,
                counterparty TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
            CREATE INDEX IF NOT EXISTS idx_journals_account ON journals (account_id);

        CREATE TABLE IF NOT EXISTS shop_items (
            id TEXT PRIMARY KEY,
            shop_id TEXT NOT NULL,
            item_type TEXT NOT NULL,
            media_urls TEXT NOT NULL DEFAULT '[]',
            title TEXT NOT NULL,
            description TEXT DEFAULT '',
            price_fxb INTEGER NOT NULL DEFAULT 0,
            price_usd REAL NOT NULL DEFAULT 0.0,
            category TEXT DEFAULT 'general',
            commission_enabled INTEGER NOT NULL DEFAULT 0,
            commission_rate INTEGER NOT NULL DEFAULT 0,
            rating REAL NOT NULL DEFAULT 0.0,
            review_count INTEGER NOT NULL DEFAULT 0,
            comment_count INTEGER NOT NULL DEFAULT 0,
            share_count INTEGER NOT NULL DEFAULT 0,
            published INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now')),
            published_at TEXT,
        );

        CREATE INDEX IF NOT EXISTS idx_shop_items_shop ON shop_items(shop_id);
        CREATE INDEX IF NOT EXISTS idx_shop_items_published ON shop_items(published);

        CREATE TABLE IF NOT EXISTS item_agents (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            item_id TEXT NOT NULL,
            user_id TEXT NOT NULL,
            commission_rate INTEGER NOT NULL DEFAULT 0,
            sales_count INTEGER NOT NULL DEFAULT 0,
            total_earned INTEGER NOT NULL DEFAULT 0,
            joined_at TEXT NOT NULL DEFAULT (datetime('now')),
            UNIQUE(item_id, user_id),
        );

        CREATE INDEX IF NOT EXISTS idx_item_agents_item ON item_agents(item_id);
        CREATE INDEX IF NOT EXISTS idx_item_agents_user ON item_agents(user_id);

        CREATE TABLE IF NOT EXISTS item_interactions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            item_id TEXT NOT NULL,
            user_id TEXT NOT NULL,
            type TEXT NOT NULL,
            data TEXT DEFAULT '{}',
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
        );

        CREATE INDEX IF NOT EXISTS idx_item_interactions_item ON item_interactions(item_id);
        CREATE INDEX IF NOT EXISTS idx_item_interactions_user ON item_interactions(user_id);


        CREATE TABLE IF NOT EXISTS contact_requests (
            id TEXT PRIMARY KEY,
            requester_id TEXT NOT NULL,
            target_id TEXT NOT NULL,
            field TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'pending',
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            responded_at TEXT
        );

        CREATE INDEX IF NOT EXISTS idx_contact_requests_target ON contact_requests(target_id);
        CREATE INDEX IF NOT EXISTS idx_contact_requests_requester ON contact_requests(requester_id);

        CREATE TABLE IF NOT EXISTS shared_contacts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            owner_id TEXT NOT NULL,
            shared_with_id TEXT NOT NULL,
            field TEXT NOT NULL,
            shared_at TEXT NOT NULL DEFAULT (datetime('now')),
            UNIQUE(owner_id, shared_with_id, field)
        );

        CREATE INDEX IF NOT EXISTS idx_shared_contacts_owner ON shared_contacts(owner_id);
        CREATE INDEX IF NOT EXISTS idx_shared_contacts_target ON shared_contacts(shared_with_id);


        CREATE TABLE IF NOT EXISTS drafts (
            id TEXT PRIMARY KEY,
            user_id TEXT NOT NULL,
            draft_type TEXT NOT NULL,
            data TEXT NOT NULL DEFAULT '{}',
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        );

        CREATE TABLE IF NOT EXISTS custom_types (
            id TEXT PRIMARY KEY,
            owner_id TEXT NOT NULL,
            name TEXT NOT NULL,
            emoji TEXT DEFAULT '',
            color TEXT DEFAULT '#4A9EFF',
            description TEXT DEFAULT '',
            fields TEXT DEFAULT '[]',
            created_at INTEGER NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_custom_types_owner ON custom_types(owner_id);

        CREATE INDEX IF NOT EXISTS idx_drafts_user ON drafts(user_id);
            CREATE INDEX IF NOT EXISTS idx_accounts_id ON accounts (id);
            CREATE INDEX IF NOT EXISTS idx_transactions_sender ON transactions (sender);
            CREATE INDEX IF NOT EXISTS idx_transactions_recipient ON transactions (recipient);
            CREATE INDEX IF NOT EXISTS idx_offers_created_at ON offers (created_at);
        